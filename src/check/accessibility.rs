//! Accessibility checks on what a site authors: link text, heading levels,
//! tables and alternative text in content, alternative text in images.json,
//! and how social icons stand out on the navbar. All structural and cheap:
//! content is rendered as `generate` renders it, but no image is decoded.
//! Every finding is a warning, so existing sites keep building.

use super::{Finding, FindingKind};

use crate::bulma::{Color, NavbarTheme};
use crate::config_files::{MainConfig, MenuConfig};
use crate::content::MarkdownOptions;
use crate::content::{classify_content_reference, get_content, get_file_path, ContentKind};
use crate::icons::is_known_icon;
use crate::structure::SocialItem;
use crate::stylesheet::{hsl_to_rgb, parse_hex, Rgb, BULMA_COLORS};
use scraper::{ElementRef, Html, Selector};
use std::path::Path;

/// A content reference's HTML, rendered as `generate` renders it; `None` when
/// it can't be read, which other checks report.
pub(super) fn rendered_content(source: &str, path: &str, reference: &str) -> Option<String> {
    let readable = match classify_content_reference(reference) {
        ContentKind::Unrecognised => false,
        ContentKind::InlineHtml => true,
        ContentKind::MarkdownFile | ContentKind::HtmlFile => {
            Path::new(&get_file_path(source, path, reference)).exists()
        }
    };
    readable.then(|| get_content(source, path, reference, MarkdownOptions::default()))
}

/// What comes right before a piece of content in a page's heading outline.
#[derive(Debug, Clone, Copy)]
pub(super) enum HeadingContext {
    /// The page's own content, below its title, the page's one `h1`.
    PageContent,
    /// A notification's content below its title, an `h2`.
    TitledNotification,
    /// Content with no heading of its own right before it: a notification
    /// without a title, or the footer.
    Other,
}

impl HeadingContext {
    fn level_before(self) -> u8 {
        match self {
            HeadingContext::TitledNotification => 2,
            HeadingContext::PageContent | HeadingContext::Other => 1,
        }
    }

    fn describe_before(self) -> &'static str {
        match self {
            HeadingContext::PageContent => "the page title (h1)",
            HeadingContext::TitledNotification => "the notification title (h2)",
            HeadingContext::Other => "the start of the content",
        }
    }
}

/// Link text, heading levels, tables and alternative text in one content
/// reference.
pub(super) fn check_content_accessibility(
    source: &str,
    path: &str,
    location: &str,
    reference: &str,
    context: HeadingContext,
    findings: &mut Vec<Finding>,
) {
    let Some(html) = rendered_content(source, path, reference) else {
        return;
    };
    for (kind, detail) in content_findings(&html, context) {
        findings.push(Finding {
            kind,
            location: String::from(location),
            detail: Some(detail),
        });
    }
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("a valid selector")
}

/// What is wrong in a piece of rendered content, as `(kind, detail)` pairs in
/// document order per kind.
fn content_findings(html: &str, context: HeadingContext) -> Vec<(FindingKind, String)> {
    let fragment = Html::parse_fragment(html);
    let mut found = vec![];

    for link in fragment.select(&selector("a[href]")) {
        let href = link.value().attr("href").unwrap_or_default();
        match link_name(link) {
            None => found.push((FindingKind::LinkWithoutText, String::from(href))),
            Some(name) if is_vague_link_text(&name) => {
                found.push((FindingKind::VagueLinkText, format!("\"{name}\" -> {href}")))
            }
            Some(_) => {}
        }
    }

    let mut previous = context.level_before();
    let mut previous_text: Option<String> = None;
    for heading in fragment.select(&selector("h1, h2, h3, h4, h5, h6")) {
        let level = heading.value().name()[1..].parse::<u8>().unwrap_or(1);
        let text = shortened(&collapsed(heading.text()));
        if level > previous + 1 {
            let before = match &previous_text {
                Some(before) => format!("h{previous} \"{before}\""),
                None => String::from(context.describe_before()),
            };
            found.push((
                FindingKind::SkippedHeadingLevel,
                format!("h{level} \"{text}\" follows {before}"),
            ));
        }
        previous = level;
        previous_text = Some(text);
    }

    for table in fragment.select(&selector("table")) {
        if table.select(&selector("th")).next().is_none() {
            let first_cell = table
                .select(&selector("td"))
                .next()
                .map(|cell| shortened(&collapsed(cell.text())))
                .unwrap_or_default();
            found.push((
                FindingKind::TableWithoutHeaderCells,
                format!("first cell \"{first_cell}\""),
            ));
        }
    }

    for image in fragment.select(&selector("img[alt]")) {
        let alt = image.value().attr("alt").unwrap_or_default();
        if let Some(reason) = meaningless_alt_text(alt) {
            found.push((FindingKind::MeaninglessAltText, alt_detail(alt, reason)));
        }
    }

    found
}

/// A link's accessible name, roughly as a browser works it out: its
/// `aria-label`, else its text and the alternative text of images in it,
/// else its `title`. `None` when it has none. A link named by
/// `aria-labelledby` counts as named, since the label is elsewhere.
fn link_name(link: ElementRef<'_>) -> Option<String> {
    let element = link.value();
    if element
        .attr("aria-labelledby")
        .is_some_and(|l| !l.trim().is_empty())
    {
        return Some(String::from("(aria-labelledby)"));
    }
    if let Some(label) = element
        .attr("aria-label")
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        return Some(collapsed(std::iter::once(label)));
    }
    let alts: Vec<&str> = link
        .select(&selector("img[alt]"))
        .filter_map(|img| img.value().attr("alt"))
        .collect();
    let name = collapsed(link.text().chain(alts));
    if !name.is_empty() {
        return Some(name);
    }
    element
        .attr("title")
        .map(|t| collapsed(std::iter::once(t)))
        .filter(|t| !t.is_empty())
}

/// The pieces of text joined, with runs of white space made one space.
fn collapsed<'a>(pieces: impl Iterator<Item = &'a str>) -> String {
    pieces
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
}

/// At most 40 characters, for a finding's detail.
fn shortened(text: &str) -> String {
    if text.chars().count() <= 40 {
        String::from(text)
    } else {
        format!(
            "{}...",
            text.chars().take(40).collect::<String>().trim_end()
        )
    }
}

/// Link texts that say nothing about where the link goes, out of context, in
/// the five languages vados has interface text for. A screen reader's list of
/// links shows a page's links without what surrounds them.
const VAGUE_LINK_TEXTS: &[&str] = &[
    // English
    "click here",
    "click",
    "here",
    "link",
    "this link",
    "this",
    "read more",
    "more",
    "learn more",
    "more info",
    "more information",
    "continue reading",
    // Dutch
    "klik hier",
    "klik",
    "hier",
    "deze link",
    "lees meer",
    "lees verder",
    "verder lezen",
    "meer",
    "meer info",
    "meer informatie",
    // German
    "hier klicken",
    "klicken sie hier",
    "klick hier",
    "dieser link",
    "mehr",
    "weiterlesen",
    "mehr lesen",
    "mehr erfahren",
    "mehr infos",
    "mehr informationen",
    // French
    "cliquez ici",
    "cliquer ici",
    "ici",
    "lien",
    "ce lien",
    "lire la suite",
    "en savoir plus",
    "plus",
    "plus d'infos",
    "plus d'informations",
    // Spanish
    "haga clic aquí",
    "haz clic aquí",
    "clic aquí",
    "aquí",
    "aqui",
    "enlace",
    "este enlace",
    "leer más",
    "más",
    "saber más",
    "más información",
    "seguir leyendo",
];

/// Whether a link's text is one of `VAGUE_LINK_TEXTS`, ignoring case and the
/// punctuation and arrows around it ("Read more »").
fn is_vague_link_text(name: &str) -> bool {
    let normalized = name
        .to_lowercase()
        .replace('’', "'")
        .trim_matches(|c: char| {
            c.is_whitespace() || c.is_ascii_punctuation() || "…»«›‹→←".contains(c)
        })
        .to_string();
    VAGUE_LINK_TEXTS.contains(&normalized.as_str())
}

/// Why an alternative text says nothing about its image, or `None` when it
/// may well. Empty alternative text is left alone: in content it marks a
/// decorative image, and images.json reports it on its own.
pub(super) fn meaningless_alt_text(alt: &str) -> Option<&'static str> {
    const EXTENSIONS: &[&str] = &[
        "jpg", "jpeg", "png", "gif", "webp", "avif", "svg", "bmp", "tif", "tiff", "heic",
    ];
    const CAMERA_PREFIXES: &[&str] = &[
        "img",
        "dsc",
        "dscn",
        "dscf",
        "pxl",
        "mvimg",
        "gopr",
        "dji",
        "screenshot",
    ];
    const IMAGE_WORDS: &[&str] = &[
        "image",
        "picture",
        "photo",
        "photograph",
        "img",
        "afbeelding",
        "foto",
        "plaatje",
        "bild",
        "imagen",
    ];
    const REDUNDANT_STARTS: &[&str] = &[
        "image of ",
        "an image of ",
        "picture of ",
        "a picture of ",
        "photo of ",
        "a photo of ",
        "photograph of ",
        "afbeelding van ",
        "een afbeelding van ",
        "foto van ",
        "een foto van ",
        "plaatje van ",
        "bild von ",
        "ein bild von ",
        "foto von ",
        "ein foto von ",
        "image de ",
        "une image de ",
        "photo de ",
        "une photo de ",
        "imagen de ",
        "una imagen de ",
        "foto de ",
        "una foto de ",
    ];

    let alt = alt.trim().to_lowercase();
    if alt.is_empty() {
        return None;
    }
    let is_file_name = alt.rsplit_once('.').is_some_and(|(stem, extension)| {
        EXTENSIONS.contains(&extension) && !stem.is_empty() && !stem.ends_with(' ')
    });
    if is_file_name {
        return Some("a file name");
    }
    let is_camera_name = CAMERA_PREFIXES.iter().any(|prefix| {
        alt.strip_prefix(prefix).is_some_and(|rest| {
            let rest = rest.trim_start_matches(['_', '-', ' ']);
            rest.starts_with(|c: char| c.is_ascii_digit())
                && rest
                    .chars()
                    .all(|c| c.is_ascii_digit() || "_- ".contains(c))
        })
    });
    if is_camera_name {
        return Some("a camera's file name");
    }
    if IMAGE_WORDS.contains(&alt.as_str()) {
        return Some("only says it is an image");
    }
    if REDUNDANT_STARTS.iter().any(|start| alt.starts_with(start)) {
        return Some("screen readers already say it is an image; describe what it shows");
    }
    None
}

pub(super) fn alt_detail(alt: &str, reason: &str) -> String {
    format!("\"{}\": {reason}", alt.trim())
}

/// The least contrast WCAG 2 asks of graphics needed to understand a page
/// (success criterion 1.4.11), which an icon-only link is.
const MIN_ICON_CONTRAST: f64 = 3.0;

/// WCAG 2's relative luminance of an sRGB colour.
fn relative_luminance(rgb: Rgb) -> f64 {
    let [r, g, b] = rgb.map(|channel| {
        let value = channel / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG 2's contrast ratio between two colours, from 1 to 21.
fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (relative_luminance(a), relative_luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The navbar's colour with the stylesheet vados compiles: its name, as hex,
/// and its value. `None` when vados doesn't compile the stylesheet, so it
/// can't know the colour, or when the site's colour isn't valid hex, which is
/// an error of its own.
fn navbar_background(main: &MainConfig) -> Option<(String, Rgb)> {
    if !main.publishes_default_css() {
        return None;
    }
    let color = main.navbar_color.clone().unwrap_or(Color::Warning);
    let dark_theme = match main.navbar_theme {
        Some(theme) => theme == NavbarTheme::Dark,
        None => color.to_css_class().ends_with("theme-dark"),
    };
    // Bulma's greys, by theme: `light` and `dark` shift a little in its dark
    // theme, which sits on the navbar when the colour is dark.
    let grey =
        |light: f64, dark: f64| hsl_to_rgb(221.0, 14.0, if dark_theme { dark } else { light });
    let (name, rgb) = match color {
        Color::White => ("White", grey(100.0, 100.0)),
        Color::Black => ("Black", grey(4.0, 4.0)),
        Color::Light => ("Light", grey(96.0, 90.0)),
        Color::Dark => ("Dark", grey(21.0, 20.0)),
        named => {
            let name = match named {
                Color::Primary => "primary",
                Color::Link => "link",
                Color::Info => "info",
                Color::Success => "success",
                Color::Danger => "danger",
                _ => "warning",
            };
            let chosen = main
                .get_colors()
                .into_iter()
                .find(|(n, _)| *n == name)
                .map(|(_, value)| parse_hex(value));
            let rgb = match chosen {
                Some(parsed) => parsed?,
                None => {
                    let (_, [h, s, l]) = BULMA_COLORS.iter().find(|(n, _)| *n == name)?;
                    hsl_to_rgb(*h, *s, *l)
                }
            };
            let mut capitalized = name.to_string();
            capitalized[..1].make_ascii_uppercase();
            return Some((format!("{capitalized} ({})", hex(rgb)), rgb));
        }
    };
    Some((format!("{name} ({})", hex(rgb)), rgb))
}

fn hex(rgb: Rgb) -> String {
    let [r, g, b] = rgb.map(|c| c.round().clamp(0.0, 255.0) as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Social icons whose colour hardly stands out from the navbar they sit on,
/// in the stylesheet vados compiles. A link vados shows as text, for an
/// icon it doesn't know, takes the navbar's own text colour and is fine.
pub(super) fn check_social_contrast(
    main: &MainConfig,
    menu: &MenuConfig,
    findings: &mut Vec<Finding>,
) {
    let Some((navbar, background)) = navbar_background(main) else {
        return;
    };
    for raw in &menu.socials {
        let Ok(social) = SocialItem::new(raw) else {
            continue;
        };
        if !is_known_icon(social.get_icon()) {
            continue;
        }
        let Some(icon) = parse_hex(&format!("#{}", social.get_color())) else {
            continue;
        };
        let ratio = contrast_ratio(icon, background);
        if ratio >= MIN_ICON_CONTRAST {
            continue;
        }
        let black = [0.0, 0.0, 0.0];
        let white = [255.0, 255.0, 255.0];
        let better = if contrast_ratio(black, background) >= contrast_ratio(white, background) {
            "000000"
        } else {
            "ffffff"
        };
        findings.push(Finding {
            kind: FindingKind::LowContrastSocialIcon,
            location: raw.url.clone(),
            detail: Some(format!(
                "{} on the {navbar} navbar is {:.1}:1, below 3:1; try \"color\": \"{better}\"",
                hex(icon),
                // Rounded down, so 2.96 doesn't read as 3.0.
                (ratio * 10.0).floor() / 10.0
            )),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(html: &str, context: HeadingContext) -> Vec<(FindingKind, String)> {
        content_findings(html, context)
    }

    #[test]
    fn vague_link_texts_are_found_in_every_interface_language() {
        for text in [
            "Click here",
            "read more »",
            "Lees meer...",
            "Hier klicken",
            "En savoir plus",
            "Leer más →",
            "  here ",
        ] {
            let found = kinds(
                &format!("<p><a href=\"/x\">{text}</a></p>"),
                HeadingContext::Other,
            );
            assert_eq!(found.len(), 1, "{text}");
            assert_eq!(found[0].0, FindingKind::VagueLinkText, "{text}");
        }
    }

    #[test]
    fn descriptive_or_labelled_links_pass() {
        for html in [
            "<a href=\"/x\">Read more about the spring concert</a>",
            "<a href=\"/x\" aria-label=\"Read more about the concert\">Read more</a>",
            "<a href=\"/x\" aria-labelledby=\"t\"></a>",
            "<a href=\"/x\"><img src=\"a.webp\" alt=\"The band on stage\"></a>",
            "<a id=\"anchor\"></a>",
            "<a href=\"/x\">There is more here</a>",
        ] {
            assert!(kinds(html, HeadingContext::Other).is_empty(), "{html}");
        }
    }

    #[test]
    fn a_link_without_any_text_is_found() {
        for html in [
            "<a href=\"/x\"></a>",
            "<a href=\"/x\"> <img src=\"a.webp\" alt=\"\"> </a>",
            "<a href=\"/x\" aria-label=\"  \"><span></span></a>",
        ] {
            let found = kinds(html, HeadingContext::Other);
            assert_eq!(
                found,
                vec![(FindingKind::LinkWithoutText, String::from("/x"))],
                "{html}"
            );
        }
        // A title is the last resort for a name, but it counts.
        assert!(kinds("<a href=\"/x\" title=\"Home\"></a>", HeadingContext::Other).is_empty());
    }

    #[test]
    fn skipped_heading_levels_are_found() {
        let found = kinds(
            "<h2>Intro</h2><h4>Details</h4><h3>Back</h3><h2>Next</h2><h3>Fine</h3>",
            HeadingContext::PageContent,
        );
        assert_eq!(
            found,
            vec![(
                FindingKind::SkippedHeadingLevel,
                String::from("h4 \"Details\" follows h2 \"Intro\"")
            )]
        );
    }

    #[test]
    fn the_first_heading_counts_from_what_comes_before_the_content() {
        let found = kinds("<h3>Details</h3>", HeadingContext::PageContent);
        assert_eq!(
            found,
            vec![(
                FindingKind::SkippedHeadingLevel,
                String::from("h3 \"Details\" follows the page title (h1)")
            )]
        );
        assert!(kinds("<h3>Details</h3>", HeadingContext::TitledNotification).is_empty());
        assert!(kinds("<h2>Details</h2>", HeadingContext::Other).is_empty());
    }

    #[test]
    fn a_table_without_header_cells_is_found() {
        let found = kinds(
            "<table><tr><td>Day</td><td>Time</td></tr></table>\
             <table><tr><th>Day</th></tr><tr><td>Monday</td></tr></table>",
            HeadingContext::Other,
        );
        assert_eq!(
            found,
            vec![(
                FindingKind::TableWithoutHeaderCells,
                String::from("first cell \"Day\"")
            )]
        );
    }

    #[test]
    fn meaningless_alternative_text_is_recognised() {
        for alt in [
            "IMG_1234.jpg",
            "photo.png",
            "my holiday.webp",
            "IMG_1234",
            "DSC-0042",
            "PXL_20240101_123456",
            "Image",
            "foto",
            "Image of a dog on a beach",
            "Foto van het bestuur",
            "Bild von einem Hund",
            "Une photo de la plage",
            "Imagen de un perro",
        ] {
            assert!(meaningless_alt_text(alt).is_some(), "{alt}");
        }
        for alt in [
            "",
            "A dog on a beach",
            "Apollo 11 on the launch pad",
            "Version 2.0 of the logo",
            "The image rights holder, J. Doe",
            "Photographer at work",
        ] {
            assert!(meaningless_alt_text(alt).is_none(), "{alt}");
        }
    }

    #[test]
    fn content_images_with_meaningless_alt_text_are_found() {
        let found = kinds(
            "<img src=\"a.webp\" alt=\"IMG_1234.jpg\"><img src=\"b.webp\" alt=\"\">",
            HeadingContext::Other,
        );
        assert_eq!(
            found,
            vec![(
                FindingKind::MeaninglessAltText,
                String::from("\"IMG_1234.jpg\": a file name")
            )]
        );
    }

    use crate::check::test_support::*;
    use crate::check::Severity;

    fn site_with_menu(name: &str, main_json: &str, menu_json: &str) -> TestSite {
        let site = TestSite::new(name);
        site.write_source("main.json", main_json);
        site.write_source("menu.json", menu_json);
        site.write_source("page.json", VALID_PAGE_JSON);
        site
    }

    /// The valid main.json with `key` (one it sets to null) given `value`.
    fn with_main_setting(key: &str, value: &str) -> String {
        let null = format!(r#""{key}": null"#);
        assert!(VALID_MAIN_JSON.contains(&null));
        VALID_MAIN_JSON.replacen(&null, &format!(r#""{key}": {value}"#), 1)
    }

    const INSTAGRAM_AND_GITHUB: &str = r#"{"mainMenu": [], "socials": [
        {"url": "https://www.instagram.com/someone"},
        {"url": "https://github.com/someone"}
    ]}"#;

    #[test]
    fn a_brand_colour_lost_on_the_default_navbar_is_a_warning() {
        // Instagram's pink on Bulma's yellow; GitHub's near-black stands out.
        let site = site_with_menu("contrast_default", VALID_MAIN_JSON, INSTAGRAM_AND_GITHUB);
        let report = site.check();
        let found: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.kind == FindingKind::LowContrastSocialIcon)
            .collect();
        assert_eq!(found.len(), 1, "{:?}", report.findings);
        assert_eq!(found[0].location, "https://www.instagram.com/someone");
        assert_eq!(
            found[0].detail.as_deref(),
            Some("#ff0069 on the Warning (#ffb70f) navbar is 2.2:1, below 3:1; try \"color\": \"000000\"")
        );
        assert_eq!(found[0].severity(), Severity::Warning);
        assert!(report.passed());
    }

    #[test]
    fn the_navbar_takes_the_sites_own_colour() {
        let main = with_main_setting("navbarColor", r#""Primary""#).replacen(
            r#""footerContent""#,
            r##""colors": {"primary": "#ff3377"}, "footerContent""##,
            1,
        );
        let site = site_with_menu("contrast_site_colour", &main, INSTAGRAM_AND_GITHUB);
        let report = site.check();
        assert!(has_kind_at(
            &report,
            FindingKind::LowContrastSocialIcon,
            "https://www.instagram.com/someone"
        ));
        assert!(!has_kind_at(
            &report,
            FindingKind::LowContrastSocialIcon,
            "https://github.com/someone"
        ));
    }

    #[test]
    fn a_black_logo_on_a_black_navbar_is_found_and_white_suggested() {
        let main = with_main_setting("navbarColor", r#""Black""#);
        let menu = r#"{"mainMenu": [], "socials": [{"url": "https://github.com/someone"}]}"#;
        let site = site_with_menu("contrast_black", &main, menu);
        let report = site.check();
        let finding = report
            .findings
            .iter()
            .find(|f| f.kind == FindingKind::LowContrastSocialIcon)
            .expect("a finding");
        assert!(
            finding
                .detail
                .as_deref()
                .unwrap()
                .ends_with(r#"try "color": "ffffff""#),
            "{finding}"
        );
    }

    #[test]
    fn an_explicit_colour_fixes_it_and_text_links_are_left_alone() {
        let menu = r#"{"mainMenu": [], "socials": [
            {"url": "https://www.instagram.com/someone", "color": "000000"},
            {"url": "https://example.org/me", "icon": "not-an-icon", "color": "ffff00", "label": "Me"}
        ]}"#;
        let site = site_with_menu("contrast_fixed", VALID_MAIN_JSON, menu);
        let report = site.check();
        assert_eq!(count_kind(&report, FindingKind::LowContrastSocialIcon), 0);
    }

    #[test]
    fn without_the_compiled_stylesheet_the_navbar_colour_is_unknown() {
        let main = with_main_setting("includeDefaultCss", "false");
        let site = site_with_menu("contrast_own_css", &main, INSTAGRAM_AND_GITHUB);
        let report = site.check();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn notifications_footer_and_image_manifests_are_checked_too() {
        let main = VALID_MAIN_JSON.replace(
            r#""footerContent": "<p>footer</p>""#,
            r#""footerContent": "<p><a href=\"/\">click here</a></p>""#,
        );
        let site = TestSite::new("a11y_everywhere");
        site.write_source("main.json", &main);
        site.write_source("menu.json", VALID_MENU_JSON);
        site.write_source(
            "page.json",
            r#"{"title": "Home", "content": "post.md",
                "leftNotifications": [
                    {"content": "<h3>Fine under a title</h3>", "title": "News"},
                    {"content": "<h4>Too deep</h4>"}
                ]}"#,
        );
        site.write_source(
            "post.md",
            "## Hours\n\n| Day | Time |\n| --- | --- |\n| Mon | 9 |\n\n#### Skipped\n",
        );
        site.write_image(
            "images.json",
            r#"{"title":null,"list":[{"title":null,"fileName":"photo.jpg","altText":"photo.jpg"}]}"#,
        );
        site.write_image("photo.jpg", "not really a jpg");

        let report = site.check();
        let footer = format!("{}/main.json", site.source.to_str().unwrap());
        assert!(has_kind_at(&report, FindingKind::VagueLinkText, &footer));
        assert_eq!(
            count_kind(&report, FindingKind::SkippedHeadingLevel),
            2,
            "{:?}",
            report.findings
        );
        // Markdown tables have a header row.
        assert_eq!(count_kind(&report, FindingKind::TableWithoutHeaderCells), 0);
        assert_eq!(count_kind(&report, FindingKind::MeaninglessAltText), 1);
        assert!(report.passed());
    }

    #[test]
    fn contrast_ratios_are_wcags() {
        let black = [0.0, 0.0, 0.0];
        let white = [255.0, 255.0, 255.0];
        assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(white, white) - 1.0).abs() < 1e-9);
        // #767676 on white is the well-known 4.54:1.
        let grey = parse_hex("#767676").unwrap();
        assert!((contrast_ratio(grey, white) - 4.54).abs() < 0.01);
    }
}
