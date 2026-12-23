//! `main.json`: the site-wide settings.
use super::{ContactConfig, OneOrMany};
use crate::bulma::{default_js_links, vados_js, Color, NavbarTheme};
use crate::files::write_raw;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Site-wide settings: `main.json` in the root of the source tree.
#[derive(Debug, Deserialize, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields, title = "vados main.json"))]
#[serde(rename_all = "camelCase")]
pub(crate) struct MainConfig {
    /// The JSON Schema this file follows, so editors can complete and check
    /// it. vados itself ignores it.
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub(crate) schema: Option<String>,
    /// Publishes a Markdown version of every page next to its HTML, such as
    /// `/blog/post.md`. Off when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) markdown: Option<bool>,
    /// The site's name: the home page's title, and part of every other
    /// page's `<title>`.
    pub(crate) site_title: String,
    /// Extra scripts every page loads, as URLs or paths from the site root.
    #[serde(default)]
    pub(crate) js_files: Vec<String>,
    /// Whether pages also load vados's own script, which runs the navbar's
    /// dropdowns and burger menu. On when absent.
    pub(crate) include_default_js: Option<bool>,
    /// Extra stylesheets every page loads, as URLs or paths from the site
    /// root. They must use Bulma 1.0 or later.
    #[serde(default)]
    pub(crate) css_files: Vec<String>,
    /// Whether vados publishes the part of Bulma its pages use, compiled
    /// with `colors`, as `/css/bulma.min.css`, and pages load it. On when
    /// absent; turn it off when `cssFiles` holds a Bulma of your own.
    //
    // See `vados.allium`'s `PublishesItsOwnStylesheet`.
    pub(crate) include_default_css: Option<bool>,
    /// Bulma's named colours in the stylesheet vados compiles, as hex
    /// colours such as `#00796b`. Bulma's own for those left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) colors: Option<ColorsConfig>,
    /// The CSS class(es) on the page's background; `has-background-light-soft`
    /// when absent.
    pub(crate) background_class: Option<String>,
    /// The navbar's Bulma colour; `Warning` when absent.
    pub(crate) navbar_color: Option<Color>,
    /// The site's language as a BCP 47 tag, such as `en`, `nl` or `nl-BE`;
    /// `en` when absent. It sets each page's `lang` and the language of the
    /// text vados adds itself.
    pub(crate) language: Option<String>,
    /// A short description of the site for search engines and link previews,
    /// used on every page without a `summary` of its own.
    //
    // See `vados.allium`'s `SiteConfig.description` and `PagesAreDescribed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) description: Option<String>,
    /// A file in the source root, such as `favicon.svg`, `favicon.png` or
    /// `favicon.ico`, published at the site root as every page's icon.
    //
    // See `vados.allium`'s `SiteConfig.favicon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) favicon: Option<String>,
    /// Where the site is published, such as `https://example.com`. Feeds,
    /// the sitemap, calendar files and link-preview images need it.
    //
    // See `vados.allium`'s `SiteConfig.site_url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) site_url: Option<String>,
    /// What goes between a page's title and the site title in `<title>`;
    /// ` · ` when absent.
    //
    // See `vados.allium`'s `SiteConfig.title_separator`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) title_separator: Option<String>,
    /// An image reference, like a page's `image` (`/team/alice`), shown in
    /// link previews of pages without a hero image of their own.
    //
    // See `vados.allium`'s `SiteConfig.default_image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) default_image: Option<String>,
    /// Who writes the site, named in structured data and feeds. The site
    /// title when absent.
    //
    // See `vados.allium`'s `SiteConfig.author`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) author: Option<AuthorConfig>,
    /// A directory, relative to the source root, whose files are published
    /// as they are at the site root: `robots.txt`, `_headers`, downloads.
    //
    // See `vados.allium`'s `SiteConfig.static_dir`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) static_dir: Option<String>,
    /// Your fediverse handle, `@user@instance`, which Mastodon shows as the
    /// author of link previews. Taken from a Mastodon social link when absent.
    //
    // See `vados.allium`'s `SiteConfig.fediverse_creator`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) fediverse_creator: Option<String>,
    /// Whether fenced Markdown code blocks that name a language are
    /// highlighted. On when absent.
    //
    // See `vados.allium`'s `SiteConfig.code_highlight`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) code_highlight: Option<bool>,
    /// Whether fenced `mermaid` blocks become diagrams in the reader's
    /// browser. On when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) mermaid: Option<bool>,
    /// Where pages with a diagram load Mermaid from: an http(s) module URL,
    /// or a path from the site root to a file in `staticDir`. jsDelivr when
    /// absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) mermaid_script: Option<String>,
    /// Pins every page to Bulma's light or dark theme. Without it, pages
    /// follow the reader's colour-scheme preference.
    //
    // See `vados.allium`'s `SiteConfig.color_scheme` and
    // `FollowsTheReadersColourScheme`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) color_scheme: Option<ColorScheme>,
    /// Whether the last side notification grows to end where the page's
    /// content does. Off when absent.
    //
    // See `vados.allium`'s `SiteConfig.stretch_side_notification`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) stretch_side_notification: Option<bool>,
    /// Shows how long a dated page takes to read, next to its date on the
    /// page and on the tiles that link to it. Off when absent.
    //
    // See `vados.allium`'s `SiteConfig.reading_time`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) reading_time: Option<bool>,
    /// Typography that is easier on the eyes in a page's own content: lines
    /// of at most about 70 characters, and more space between lines and
    /// paragraphs. Off when absent.
    //
    // See `vados.allium`'s `SiteConfig.comfortable_typography`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) comfortable_typography: Option<bool>,
    /// Whether pages tell the browser to fetch a same-site page in the
    /// background once the reader hovers over a link to it (Speculation
    /// Rules). On when absent.
    //
    // See `vados.allium`'s `SiteConfig.speculation_rules`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) speculation_rules: Option<bool>,
    /// Whether moving between pages of the site cross-fades instead of
    /// flashing (cross-document view transitions), unless the reader asks
    /// for reduced motion. On when absent.
    //
    // See `vados.allium`'s `SiteConfig.view_transitions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) view_transitions: Option<bool>,
    /// Which Bulma theme sits on the navbar, for a stylesheet that recolours
    /// `navbarColor` to the opposite brightness. Without it, the colour's
    /// default brightness decides.
    //
    // See `vados.allium`'s `SiteConfig.navbar_theme`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) navbar_theme: Option<NavbarTheme>,
    /// How many children a main menu dropdown lists before ending in a link
    /// to the section; 12 when absent.
    //
    // See `vados.allium`'s `SiteConfig.menu_dropdown_limit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) menu_dropdown_limit: Option<u32>,
    /// The most a page may weigh on a first visit, in bytes: `check --output`
    /// warns about every published page that weighs more. No budget when
    /// absent.
    //
    // See `vados.allium`'s `SiteConfig.page_weight_budget`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, schemars(range(min = 1)))]
    pub(crate) page_weight_budget: Option<u64>,
    /// A block of links for the cells the shorter column of tiles leaves
    /// empty, such as an archive or a way to subscribe.
    //
    // See `vados.allium`'s `SiteConfig.spare_tile`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) spare_tile: Option<SpareTile>,
    /// Publishes a site search at `/search`: `true`, or which pages to
    /// search.
    //
    // See `vados.allium`'s `SiteSearch`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) search: Option<SearchSetting>,
    /// Where the pages for pages' `tags` are published.
    //
    // See `vados.allium`'s `SiteConfig.tags_path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) tags: Option<TagsConfig>,
    /// Publishes a contact form, at `/contact` unless `page` says otherwise.
    //
    // See `vados.allium`'s `ContactForm`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) contact: Option<ContactConfig>,
    /// The footer on every page: inline HTML, or the name of a `.md` or
    /// `.html` file in the source root.
    pub(crate) footer_content: String,
}

/// A block of links for the cells child tiles leave empty.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpareTile {
    /// The block's heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) title: Option<String>,
    pub(crate) links: Vec<SpareTileLink>,
}

#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpareTileLink {
    /// A page's path, such as `/topics`, or a full URL.
    pub(crate) url: String,
    /// The link's text.
    pub(crate) title: String,
}

/// `true` or `false`, or which pages to search.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub(crate) enum SearchSetting {
    Enabled(bool),
    Configured(SearchConfig),
}

/// Where the pages for pages' `tags` are published.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Default)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct TagsConfig {
    /// The path of the page listing every topic, such as `/onderwerpen`;
    /// each topic's page goes below it. `/topics` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) path: Option<String>,
}

/// Which pages the site search covers.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Default)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct SearchConfig {
    /// Only pages below this path, or these paths. Every page when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<OneOrMany>,
    /// How many levels below `from` to look; any depth when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) depth: Option<u32>,
    /// Also search pages with `"listed": false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) include_unlisted: Option<bool>,
    /// Whether the main menu gets an entry for the search. On when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) menu: Option<bool>,
}

impl SearchConfig {
    pub(crate) fn shows_in_menu(&self) -> bool {
        self.menu.unwrap_or(true)
    }
}

/// Bulma's `light` or `dark` theme.
// Bulma's `data-theme` values.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Copy)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub(crate) enum ColorScheme {
    Light,
    Dark,
}

impl ColorScheme {
    pub(crate) fn to_data_theme(self) -> &'static str {
        match self {
            ColorScheme::Light => "light",
            ColorScheme::Dark => "dark",
        }
    }
}

/// Bulma's named colours, for the stylesheet vados compiles.
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
pub(crate) struct ColorsConfig {
    /// The site's main colour, of `primary` notifications and the like.
    /// Bulma's turquoise, `#00d1b2`, when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) primary: Option<String>,
    /// The colour of links. Bulma's blue when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) link: Option<String>,
    /// The colour of `info` notifications. Bulma's cyan when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) info: Option<String>,
    /// The colour of `success` notifications. Bulma's green when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) success: Option<String>,
    /// The colour of `warning` notifications and the navbar's default.
    /// Bulma's yellow when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) warning: Option<String>,
    /// The colour of `danger` notifications. Bulma's red when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) danger: Option<String>,
}

impl ColorsConfig {
    /// The colours given, as `(name, value)` pairs in Bulma's order.
    pub(crate) fn named(&self) -> Vec<(&'static str, &str)> {
        [
            ("primary", &self.primary),
            ("link", &self.link),
            ("info", &self.info),
            ("success", &self.success),
            ("warning", &self.warning),
            ("danger", &self.danger),
        ]
        .into_iter()
        .filter_map(|(name, value)| value.as_deref().map(|v| (name, v.trim())))
        .collect()
    }
}

/// Who writes the site.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct AuthorConfig {
    /// The author's name.
    pub(crate) name: String,
    /// The author's own page, when it isn't the site's home page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) url: Option<String>,
    /// `person`, or `organization` for a site run by a club, network,
    /// association or company. `person` when absent.
    //
    // See `vados.allium`'s `SiteConfig.author_type`.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub(crate) author_type: Option<AuthorType>,
    /// An organization's logo, as an image reference such as `/logo`, at
    /// least 112×112 pixels. Search engines may show it with the site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) logo: Option<String>,
    /// The larger organization this one is part of, such as a party for
    /// one of its networks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) parent_organization: Option<ParentOrganizationConfig>,
}

/// Whether the site's author is a person or an organization.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Copy, Default)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub(crate) enum AuthorType {
    #[default]
    Person,
    Organization,
}

/// The organization a site's organization is part of.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ParentOrganizationConfig {
    /// Its name.
    pub(crate) name: String,
    /// Its website.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) url: Option<String>,
}

impl MainConfig {
    /// See `vados.allium`'s `config.default_menu_dropdown_limit`.
    pub(crate) const DEFAULT_MENU_DROPDOWN_LIMIT: u32 = 12;

    /// Where tag pages are published: `tags.path` when it's a usable page
    /// path, `/topics` otherwise. See `vados.allium`'s `SiteConfig.tags_path`.
    pub(crate) fn get_tags_path(&self) -> String {
        self.tags
            .as_ref()
            .and_then(|t| t.path.as_deref())
            .filter(|p| crate::tags::is_usable_tags_path(p))
            .map(|p| p.trim().trim_end_matches('/').to_string())
            .unwrap_or_else(|| String::from(crate::tags::DEFAULT_TAGS_PATH))
    }

    /// The contact form, when the site publishes one.
    pub(crate) fn get_contact(&self) -> Option<&ContactConfig> {
        self.contact.as_ref()
    }

    /// The search settings, when the site publishes a search.
    pub(crate) fn get_search(&self) -> Option<SearchConfig> {
        match &self.search {
            None | Some(SearchSetting::Enabled(false)) => None,
            Some(SearchSetting::Enabled(true)) => Some(SearchConfig::default()),
            Some(SearchSetting::Configured(c)) => Some(c.clone()),
        }
    }
    pub(crate) fn get_background_class(&self) -> String {
        match self.background_class.as_ref() {
            None => String::from("has-background-light-soft"),
            Some(s) => s.clone(),
        }
    }
    pub(crate) fn get_navbar_color(&self) -> String {
        self.navbar_color
            .as_ref()
            .unwrap_or(&Color::Warning)
            .to_navbar_class(self.navbar_theme)
    }
    /// How many children a main menu dropdown lists; at least one, since a
    /// dropdown of nothing but its "more" link would say nothing.
    pub(crate) fn get_menu_dropdown_limit(&self) -> usize {
        self.menu_dropdown_limit
            .unwrap_or(Self::DEFAULT_MENU_DROPDOWN_LIMIT)
            .max(1) as usize
    }
    /// The site's content language, as an IETF BCP 47 tag, driving every
    /// published page's `<html lang>`. See `vados.allium`'s
    /// `SiteConfig.effective_language` and `SiteLanguageIsDeclared`.
    pub(crate) fn get_language(&self) -> &str {
        match self.language.as_deref() {
            None => "en",
            Some(l) => l,
        }
    }
    /// The site description, if it has one worth publishing: a blank one
    /// describes nothing, so it counts as missing.
    pub(crate) fn get_description(&self) -> Option<&str> {
        self.description
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
    }
    /// The site URL without a trailing slash, if it's an absolute http(s)
    /// URL -- the only kind a feed can build its links from.
    pub(crate) fn get_site_url(&self) -> Option<&str> {
        self.site_url
            .as_deref()
            .map(str::trim)
            .filter(|u| is_site_url(u))
            .map(|u| u.trim_end_matches('/'))
    }
    /// Who the site names as its author: main.json's `author`, or else the
    /// site title.
    pub(crate) fn get_author_name(&self) -> &str {
        self.author
            .as_ref()
            .map(|a| a.name.trim())
            .filter(|n| !n.is_empty())
            .unwrap_or(&self.site_title)
    }
    pub(crate) fn shows_reading_time(&self) -> bool {
        self.reading_time == Some(true)
    }

    pub(crate) fn has_comfortable_typography(&self) -> bool {
        self.comfortable_typography == Some(true)
    }

    pub(crate) fn has_speculation_rules(&self) -> bool {
        self.speculation_rules != Some(false)
    }

    pub(crate) fn has_view_transitions(&self) -> bool {
        self.view_transitions != Some(false)
    }

    pub(crate) fn get_page_weight_budget(&self) -> Option<u64> {
        self.page_weight_budget
    }

    pub(crate) fn renders_mermaid(&self) -> bool {
        self.mermaid.unwrap_or(true)
    }

    pub(crate) fn get_mermaid_script(&self) -> &str {
        self.mermaid_script
            .as_deref()
            .unwrap_or(crate::mermaid::DEFAULT_SCRIPT)
    }

    pub(crate) fn highlights_code(&self) -> bool {
        self.code_highlight.unwrap_or(true)
    }
    pub(crate) fn get_title_separator(&self) -> &str {
        self.title_separator.as_deref().unwrap_or(" · ")
    }
    /// Whether vados compiles and publishes its own Bulma stylesheet.
    pub(crate) fn publishes_default_css(&self) -> bool {
        self.include_default_css != Some(false)
    }
    /// `colors` as `(name, value)` pairs, in Bulma's order.
    pub(crate) fn get_colors(&self) -> Vec<(&'static str, &str)> {
        self.colors
            .as_ref()
            .map(ColorsConfig::named)
            .unwrap_or_default()
    }
    pub(crate) fn get_css_links(&self) -> Vec<String> {
        let mut result = self.css_files.clone();
        if self.publishes_default_css() {
            result.push(String::from(crate::stylesheet::STYLESHEET_PATH));
        }
        result
    }
    pub(crate) fn get_js_links(
        &self,
        destination: &crate::files::Output,
    ) -> Result<Vec<String>, crate::generator::GenerateError> {
        Ok(match self.include_default_js {
            Some(b) if !b => self.js_files.clone(),
            _ => {
                write_raw(destination, default_js_links().first().unwrap(), vados_js())?;
                let mut result = self.js_files.clone();
                result.append(&mut default_js_links());
                result
            }
        })
    }
}

/// Whether `url` can serve as the site URL: absolute, http or https, with a
/// host and nothing after the path (no query or fragment). See
/// `vados.allium`'s `is_site_url`.
pub fn is_site_url(url: &str) -> bool {
    let rest = match url.trim().split_once("://") {
        Some(("http" | "https", rest)) => rest,
        _ => return false,
    };
    let host = rest.split('/').next().unwrap_or_default();
    !host.is_empty() && !rest.contains(['?', '#']) && !rest.contains(char::is_whitespace)
}

/// The media type of a favicon, by file extension, for the kinds browsers
/// reliably show as a tab icon (SVG, PNG, ICO); `None` for anything else.
pub(crate) fn favicon_media_type(file_name: &str) -> Option<&'static str> {
    let extension = Path::new(file_name).extension()?.to_str()?;
    match extension.to_ascii_lowercase().as_str() {
        "svg" => Some("image/svg+xml"),
        "png" => Some("image/png"),
        "ico" => Some("image/x-icon"),
        _ => None,
    }
}
