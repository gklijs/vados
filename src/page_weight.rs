//! How much a visit to each published page weighs: what a browser with an
//! empty cache downloads to show it, read from the files of a site already
//! published, without contacting any other site. See `vados.allium`'s
//! `PageWeightReport` and `PageWeightBudget`.
//!
//! What counts is what the page loads by itself: the HTML, its stylesheets and
//! what they point at (fonts, background images), its scripts, its favicon and
//! the images in it, lazy ones included, since a reader scrolling through the
//! page fetches them too. Of an image with several sizes, the one a browser
//! picks for [`VIEWPORT_WIDTH`] at [`DEVICE_PIXEL_RATIO`] counts, from the first
//! `<source>` of a `<picture>` (AVIF in vados's markup). Text files count at
//! the size gzip compresses them to, as static hosts send them; images and
//! fonts are compressed already and count as they are. Links, feeds, the
//! search index and anything a script fetches later don't count. Other sites'
//! files are counted as requests but not weighed.

use crate::check::{Finding, FindingKind};
use crate::link_check::{
    css_urls, file_site_path, has_scheme, internal_target, read_tag, resolve_file,
};
use flate2::write::GzEncoder;
use flate2::Compression;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// The width of the window images are picked for, in CSS pixels: Lighthouse's
/// mobile emulation, as used by the HTTP Archive.
pub const VIEWPORT_WIDTH: f64 = 412.0;
/// The device pixel ratio of that window, also Lighthouse's.
pub const DEVICE_PIXEL_RATIO: f64 = 1.75;
/// Energy per GB transferred, operational and embodied, of data centres,
/// networks and user devices together: 0.055 + 0.059 + 0.080 + 0.012 + 0.013
/// + 0.081 kWh, per the Sustainable Web Design model, version 4.
const KWH_PER_GB: f64 = 0.300;
/// The global average carbon intensity of electricity the same model uses
/// (Ember, 2022 data), in grams CO₂e per kWh.
const GRAMS_CO2_PER_KWH: f64 = 494.0;

/// What one kind of file adds to a page's weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Html,
    Css,
    Js,
    Images,
    Fonts,
    Other,
}

const PARTS: [Part; 6] = [
    Part::Html,
    Part::Css,
    Part::Js,
    Part::Images,
    Part::Fonts,
    Part::Other,
];

impl Part {
    fn label(self) -> &'static str {
        match self {
            Part::Html => "html",
            Part::Css => "css",
            Part::Js => "js",
            Part::Images => "images",
            Part::Fonts => "fonts",
            Part::Other => "other",
        }
    }

    fn of(path: &Path) -> Part {
        let extension = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        match extension.as_str() {
            "html" | "htm" => Part::Html,
            "css" => Part::Css,
            "js" | "mjs" => Part::Js,
            "avif" | "webp" | "jpg" | "jpeg" | "png" | "gif" | "svg" | "ico" | "bmp" => {
                Part::Images
            }
            "woff2" | "woff" | "ttf" | "otf" | "eot" => Part::Fonts,
            _ => Part::Other,
        }
    }
}

/// What a first visit to one published page downloads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageWeight {
    /// The address the page is served at, like `/blog/a-post`.
    pub path: String,
    /// Bytes transferred, per kind of file.
    pub bytes: BTreeMap<Part, u64>,
    /// The distinct files from other sites the page loads.
    pub third_party: BTreeSet<String>,
    /// What the page loads that isn't in the published site, so isn't weighed.
    pub missing: BTreeSet<String>,
}

impl PageWeight {
    pub fn total(&self) -> u64 {
        self.bytes.values().sum()
    }

    fn part(&self, part: Part) -> u64 {
        self.bytes.get(&part).copied().unwrap_or_default()
    }
}

/// Grams of CO₂e a transfer of `bytes` stands for, by the Sustainable Web
/// Design model (version 4) with every visitor a new one: an estimate.
pub fn estimated_grams_co2(bytes: u64) -> f64 {
    bytes as f64 / 1e9 * KWH_PER_GB * GRAMS_CO2_PER_KWH
}

/// The weight of every page of the site published at `output`, heaviest
/// first. `site_url` makes absolute addresses on the site count as its own.
pub fn measure(output: &str, site_url: Option<&str>) -> Result<Vec<PageWeight>, Finding> {
    let root = Path::new(output);
    let mut files = HashSet::new();
    for entry in WalkDir::new(root) {
        let entry = entry.map_err(|e| Finding {
            kind: FindingKind::OutputUnreadable,
            location: String::from(output),
            detail: Some(e.to_string()),
        })?;
        if entry.file_type().is_file() {
            files.insert(entry.path().to_path_buf());
        }
    }
    let mut pages: Vec<&PathBuf> = files
        .iter()
        .filter(|f| f.extension().is_some_and(|e| e == "html"))
        .collect();
    pages.sort();
    let mut site = Site {
        root,
        files: &files,
        site_url,
        sizes: HashMap::new(),
        stylesheets: HashMap::new(),
    };
    let mut weights: Vec<PageWeight> = pages
        .into_iter()
        .filter_map(|page| site.weigh(page))
        .collect();
    weights.sort_by(|a, b| b.total().cmp(&a.total()).then(a.path.cmp(&b.path)));
    Ok(weights)
}

/// A `page_over_weight_budget` warning for each page heavier than `budget`.
pub fn budget_findings(weights: &[PageWeight], budget: u64) -> Vec<Finding> {
    weights
        .iter()
        .filter(|w| w.total() > budget)
        .map(|w| Finding {
            kind: FindingKind::PageOverWeightBudget,
            location: w.path.clone(),
            detail: Some(format!(
                "{} on a first visit, budget {}",
                kilobytes(w.total()),
                kilobytes(budget)
            )),
        })
        .collect()
}

/// The published site, with what has been read of it so far.
struct Site<'a> {
    root: &'a Path,
    files: &'a HashSet<PathBuf>,
    site_url: Option<&'a str>,
    /// Bytes transferred per file.
    sizes: HashMap<PathBuf, u64>,
    /// The `url()`s of each stylesheet read.
    stylesheets: HashMap<PathBuf, Vec<String>>,
}

/// Where one thing a page loads comes from.
enum Source {
    File(PathBuf),
    ThirdParty(String),
    Missing(String),
    /// Inline data, or nothing that's fetched.
    Nothing,
}

impl Site<'_> {
    fn weigh(&mut self, page: &Path) -> Option<PageWeight> {
        let html = fs::read_to_string(page).ok()?;
        let from = file_site_path(self.root, page);
        let mut weight = PageWeight {
            path: from.clone(),
            bytes: BTreeMap::new(),
            third_party: BTreeSet::new(),
            missing: BTreeSet::new(),
        };
        let mut loaded = BTreeSet::new();
        loaded.insert(page.to_path_buf());
        let mut stylesheets = vec![];
        for reference in loads_of(&html) {
            match self.source_of(&reference, &from) {
                Source::File(file) => {
                    if file.extension().is_some_and(|e| e == "css") {
                        stylesheets.push(file.clone());
                    }
                    loaded.insert(file);
                }
                Source::ThirdParty(url) => {
                    weight.third_party.insert(url);
                }
                Source::Missing(url) => {
                    weight.missing.insert(url);
                }
                Source::Nothing => {}
            }
        }
        // What the stylesheets point at, relative to each stylesheet; one
        // level deep, as vados's own stylesheets import nothing.
        for stylesheet in stylesheets {
            let css_from = format!(
                "/{}",
                stylesheet
                    .strip_prefix(self.root)
                    .unwrap_or(&stylesheet)
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            for url in self.css_urls_of(&stylesheet) {
                match self.source_of(&url, &css_from) {
                    Source::File(file) => {
                        loaded.insert(file);
                    }
                    Source::ThirdParty(url) => {
                        weight.third_party.insert(url);
                    }
                    Source::Missing(url) => {
                        weight.missing.insert(url);
                    }
                    Source::Nothing => {}
                }
            }
        }
        for file in loaded {
            let bytes = self.transferred(&file);
            *weight.bytes.entry(Part::of(&file)).or_default() += bytes;
        }
        Some(weight)
    }

    fn source_of(&self, reference: &str, from: &str) -> Source {
        let reference = reference.trim();
        if reference.is_empty() || reference.to_ascii_lowercase().starts_with("data:") {
            return Source::Nothing;
        }
        match internal_target(reference, from, self.site_url) {
            Some((path, _)) => match resolve_file(self.root, self.files, &path) {
                Some(file) => Source::File(file),
                None => Source::Missing(reference.to_string()),
            },
            None if reference.starts_with("//") || has_scheme(reference) => {
                let lower = reference.to_ascii_lowercase();
                if lower.starts_with("http:")
                    || lower.starts_with("https:")
                    || lower.starts_with("//")
                {
                    Source::ThirdParty(reference.to_string())
                } else {
                    Source::Nothing
                }
            }
            None => Source::Nothing,
        }
    }

    fn css_urls_of(&mut self, stylesheet: &Path) -> Vec<String> {
        self.stylesheets
            .entry(stylesheet.to_path_buf())
            .or_insert_with(|| {
                fs::read_to_string(stylesheet)
                    .map(|css| css_urls(&css))
                    .unwrap_or_default()
            })
            .clone()
    }

    fn transferred(&mut self, file: &Path) -> u64 {
        if let Some(bytes) = self.sizes.get(file) {
            return *bytes;
        }
        let bytes = transferred_size(file);
        self.sizes.insert(file.to_path_buf(), bytes);
        bytes
    }
}

/// What a host sends for `file`: text compressed with gzip, anything else as
/// it is. A file that can't be read weighs nothing.
fn transferred_size(file: &Path) -> u64 {
    let Ok(content) = fs::read(file) else {
        return 0;
    };
    let compressible = matches!(
        file.extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .as_deref(),
        Some("html" | "htm" | "css" | "js" | "mjs" | "svg" | "json" | "xml" | "txt" | "md" | "ico")
    );
    if !compressible {
        return content.len() as u64;
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    match encoder.write_all(&content).and_then(|_| encoder.finish()) {
        Ok(compressed) => (compressed.len() as u64).min(content.len() as u64),
        Err(_) => content.len() as u64,
    }
}

/// Everything a page loads by itself, in document order: stylesheets,
/// scripts, the first favicon, the picked candidate of each image, iframes,
/// media and what an inline `<style>` points at.
fn loads_of(html: &str) -> Vec<String> {
    let mut loads = vec![];
    let mut rest = html;
    let mut has_icon = false;
    // Inside a `<picture>`: whether one of its sources was picked already.
    let mut picture: Option<bool> = None;
    while let Some(start) = rest.find('<') {
        rest = &rest[start..];
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.find("-->").map_or("", |end| &after[end + 3..]);
            continue;
        }
        // `get`, as the 10th byte can be inside a character of the text.
        if rest
            .get(..10)
            .is_some_and(|tag| tag.eq_ignore_ascii_case("</picture>"))
        {
            picture = None;
            rest = &rest[10..];
            continue;
        }
        let Some((name, attributes, after)) = read_tag(rest) else {
            rest = &rest[1..];
            continue;
        };
        rest = after;
        let attribute = |wanted: &str| {
            attributes
                .iter()
                .find(|(key, _)| key == wanted)
                .map(|(_, value)| value.as_str())
        };
        match name.as_str() {
            "link" => {
                let rel = attribute("rel").unwrap_or_default().to_ascii_lowercase();
                let rels: Vec<&str> = rel.split_whitespace().collect();
                let wanted = rels.contains(&"stylesheet")
                    || rels.contains(&"preload")
                    || rels.contains(&"modulepreload")
                    || (rels.contains(&"icon") && !has_icon);
                if rels.contains(&"icon") {
                    has_icon = true;
                }
                if wanted {
                    loads.extend(attribute("href").map(String::from));
                }
            }
            "script" => {
                loads.extend(attribute("src").map(String::from));
                // vados's Mermaid loader fetches the library it names.
                loads.extend(attribute("data-mermaid-script").map(String::from));
            }
            "picture" => picture = Some(false),
            "source" if picture == Some(false) => {
                if is_supported_image(attribute("type")) && media_matches(attribute("media")) {
                    if let Some(url) = picked_image(&attribute) {
                        loads.push(url);
                        picture = Some(true);
                    }
                }
            }
            "source" if picture.is_none() => {
                loads.extend(attribute("src").map(String::from));
            }
            "img" if picture != Some(true) => {
                loads.extend(picked_image(&attribute));
            }
            "iframe" | "embed" | "video" | "audio" | "track" => {
                loads.extend(attribute("src").map(String::from));
                loads.extend(attribute("poster").map(String::from));
            }
            _ => {}
        }
        if name == "script" || name == "style" {
            let close = format!("</{name}");
            let lower = rest.to_ascii_lowercase();
            let end = lower.find(&close).unwrap_or(rest.len());
            if name == "style" {
                loads.extend(css_urls(&rest[..end]));
            }
            rest = &rest[end..];
        }
    }
    loads
}

/// Whether a browser shows images of this MIME type; all current ones show
/// AVIF and WebP.
fn is_supported_image(mime: Option<&str>) -> bool {
    match mime.map(|m| m.trim().to_ascii_lowercase()) {
        None => true,
        Some(mime) => matches!(
            mime.as_str(),
            "" | "image/avif"
                | "image/webp"
                | "image/jpeg"
                | "image/png"
                | "image/gif"
                | "image/svg+xml"
        ),
    }
}

/// The address a browser fetches for an `<img>` or `<source>`, from its
/// `srcset` and `sizes` for the window this report assumes, else its `src`.
fn picked_image<'a>(attribute: &impl Fn(&str) -> Option<&'a str>) -> Option<String> {
    let candidates = srcset_candidates(attribute("srcset").unwrap_or_default());
    if candidates.is_empty() {
        return attribute("src").map(String::from);
    }
    let slot = slot_width(attribute("sizes").unwrap_or_default());
    // Each candidate's density on this screen: a `w` descriptor's width over
    // the slot's, an `x` descriptor as it is.
    let densities: Vec<(f64, &str)> = candidates
        .iter()
        .map(|(url, descriptor)| {
            let density = match descriptor {
                Descriptor::Width(w) => w / slot,
                Descriptor::Density(x) => *x,
            };
            (density, url.as_str())
        })
        .collect();
    let enough = densities
        .iter()
        .filter(|(d, _)| *d >= DEVICE_PIXEL_RATIO)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let largest = densities.iter().max_by(|a, b| a.0.total_cmp(&b.0));
    enough.or(largest).map(|(_, url)| url.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Descriptor {
    Width(f64),
    Density(f64),
}

/// The candidates of a `srcset`, each with its descriptor; one without counts
/// as `1x`.
fn srcset_candidates(srcset: &str) -> Vec<(String, Descriptor)> {
    let mut candidates = vec![];
    let mut rest = srcset;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        if rest.is_empty() {
            return candidates;
        }
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let url = &rest[..end];
        rest = &rest[end..];
        let (url, descriptor_text) = match url.strip_suffix(',') {
            Some(without_comma) => (without_comma, ""),
            None => {
                let end = rest.find(',').unwrap_or(rest.len());
                let descriptor = &rest[..end];
                rest = &rest[end..];
                (url, descriptor.trim())
            }
        };
        let descriptor = descriptor_text
            .strip_suffix('w')
            .and_then(|w| w.parse::<f64>().ok())
            .filter(|w| *w > 0.0)
            .map(Descriptor::Width)
            .or_else(|| {
                descriptor_text
                    .strip_suffix('x')
                    .and_then(|x| x.parse::<f64>().ok())
                    .filter(|x| *x > 0.0)
                    .map(Descriptor::Density)
            })
            .unwrap_or(Descriptor::Density(1.0));
        candidates.push((url.to_string(), descriptor));
    }
}

/// How wide, in CSS pixels, a `sizes` attribute says the image is shown in
/// the window this report assumes: the length after the first media
/// condition that matches, the full window width when none can be read.
fn slot_width(sizes: &str) -> f64 {
    for entry in sizes.split(',') {
        let entry = entry.trim();
        let (condition, length) = match entry.strip_prefix('(') {
            Some(_) => match entry.rfind(')') {
                Some(close) => (Some(&entry[..=close]), entry[close + 1..].trim()),
                None => continue,
            },
            None => (None, entry),
        };
        if condition.is_some_and(|c| !media_matches(Some(c))) {
            continue;
        }
        if let Some(width) = css_length(length).filter(|w| *w > 0.0) {
            return width;
        }
    }
    VIEWPORT_WIDTH
}

/// Whether a media condition of `min-width` and `max-width` parts joined by
/// `and` holds in the window this report assumes. Anything else doesn't.
fn media_matches(media: Option<&str>) -> bool {
    let Some(media) = media.map(str::trim).filter(|m| !m.is_empty()) else {
        return true;
    };
    let lower = media.to_ascii_lowercase();
    lower.split(" and ").all(|part| {
        let part = part.trim();
        if part == "screen" || part == "all" {
            return true;
        }
        let Some(inner) = part.strip_prefix('(').and_then(|p| p.strip_suffix(')')) else {
            return false;
        };
        let Some((feature, value)) = inner.split_once(':') else {
            return false;
        };
        let Some(value) = css_length(value.trim()) else {
            return false;
        };
        match feature.trim() {
            "min-width" => VIEWPORT_WIDTH >= value,
            "max-width" => VIEWPORT_WIDTH <= value,
            _ => false,
        }
    })
}

/// A CSS length in pixels for the window this report assumes: `px`, `vw`,
/// `em` and `rem` (16 px), or a `calc()` adding and subtracting those.
fn css_length(text: &str) -> Option<f64> {
    let text = text.trim();
    if let Some(inner) = text.strip_prefix("calc(").and_then(|t| t.strip_suffix(')')) {
        let mut total = 0.0;
        let mut sign = 1.0;
        let mut expect_term = true;
        for token in inner.split_whitespace() {
            if expect_term {
                total += sign * single_length(token)?;
                expect_term = false;
            } else {
                sign = match token {
                    "+" => 1.0,
                    "-" => -1.0,
                    _ => return None,
                };
                expect_term = true;
            }
        }
        return (!expect_term).then_some(total);
    }
    single_length(text)
}

fn single_length(text: &str) -> Option<f64> {
    let number = |suffix: &str| text.strip_suffix(suffix)?.parse::<f64>().ok();
    if let Some(px) = number("px") {
        return Some(px);
    }
    if let Some(vw) = number("vw") {
        return Some(vw * VIEWPORT_WIDTH / 100.0);
    }
    if let Some(rem) = number("rem") {
        return Some(rem * 16.0);
    }
    if let Some(em) = number("em") {
        return Some(em * 16.0);
    }
    (text == "0").then_some(0.0)
}

/// `123.4 kB`, in decimal kilobytes, as browsers' developer tools show them.
pub fn kilobytes(bytes: u64) -> String {
    if bytes >= 1_000_000 {
        format!("{:.2} MB", bytes as f64 / 1e6)
    } else {
        format!("{:.1} kB", bytes as f64 / 1e3)
    }
}

/// The middle weight, or the mean of the two middle ones.
fn median(weights: &[PageWeight]) -> u64 {
    let mut totals: Vec<u64> = weights.iter().map(PageWeight::total).collect();
    totals.sort_unstable();
    match totals.len() {
        0 => 0,
        n if n % 2 == 1 => totals[n / 2],
        n => (totals[n / 2 - 1] + totals[n / 2]) / 2,
    }
}

fn grams(bytes: u64) -> String {
    let grams = estimated_grams_co2(bytes);
    if grams < 0.01 {
        format!("{grams:.3} g")
    } else {
        format!("{grams:.2} g")
    }
}

/// The report `check --weight` prints: a line per page, heaviest first, and
/// a summary.
pub fn report(weights: &[PageWeight]) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "page weight: what a first visit downloads, with an empty cache. Text counts gzip-compressed; images as picked for a {VIEWPORT_WIDTH} px wide screen at {DEVICE_PIXEL_RATIO}x. Other sites' files are counted, not weighed."
    );
    let _ = writeln!(out);
    let mut header = format!("{:>10}", "total");
    for part in PARTS {
        let _ = write!(header, " {:>10}", part.label());
    }
    let _ = write!(header, " {:>11}  page", "third-party");
    let _ = writeln!(out, "{header}");
    for weight in weights {
        let mut line = format!("{:>10}", kilobytes(weight.total()));
        for part in PARTS {
            let bytes = match weight.part(part) {
                0 => String::from("-"),
                bytes => kilobytes(bytes),
            };
            let _ = write!(line, " {bytes:>10}");
        }
        let _ = write!(line, " {:>11}  {}", weight.third_party.len(), weight.path);
        let _ = writeln!(out, "{line}");
    }
    let _ = writeln!(out);
    let Some(heaviest) = weights.first() else {
        let _ = writeln!(out, "no pages found");
        return out;
    };
    let median = median(weights);
    let _ = writeln!(
        out,
        "{} page(s): median {}, heaviest {} ({})",
        weights.len(),
        kilobytes(median),
        kilobytes(heaviest.total()),
        heaviest.path
    );
    let _ = writeln!(
        out,
        "estimated CO2e per visit: median {}, heaviest {} (Sustainable Web Design model v4, global average grid, every visitor new; an estimate, not a measurement)",
        grams(median),
        grams(heaviest.total())
    );
    let mut third_party: BTreeMap<&str, usize> = BTreeMap::new();
    let mut missing: BTreeMap<&str, usize> = BTreeMap::new();
    for weight in weights {
        for url in &weight.third_party {
            *third_party.entry(url).or_default() += 1;
        }
        for url in &weight.missing {
            *missing.entry(url).or_default() += 1;
        }
    }
    for (url, pages) in third_party {
        let _ = writeln!(
            out,
            "not weighed, from another site: {url} ({pages} page(s))"
        );
    }
    for (url, pages) in missing {
        let _ = writeln!(
            out,
            "not weighed, not in the published site: {url} ({pages} page(s))"
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(files: &[(&str, &[u8])]) -> tempdir::Dir {
        let dir = tempdir::Dir::new();
        for (path, content) in files {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        dir
    }

    /// A temporary directory removed when dropped, so the tests need no crate.
    mod tempdir {
        use std::path::{Path, PathBuf};
        use std::sync::atomic::{AtomicUsize, Ordering};

        pub struct Dir(PathBuf);

        impl Dir {
            pub fn new() -> Dir {
                static NEXT: AtomicUsize = AtomicUsize::new(0);
                let path = std::env::temp_dir().join(format!(
                    "vados-page-weight-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                std::fs::create_dir_all(&path).unwrap();
                Dir(path)
            }
            pub fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    const MAIN_SIZES: &str =
        "(min-width: 1408px) 986px, (min-width: 769px) calc(75vw - 94px), calc(100vw - 64px)";

    #[test]
    fn sizes_are_read_for_the_assumed_window() {
        assert_eq!(slot_width(MAIN_SIZES), VIEWPORT_WIDTH - 64.0);
        assert_eq!(slot_width("(max-width: 500px) 200px, 50vw"), 200.0);
        assert_eq!(slot_width(""), VIEWPORT_WIDTH);
        assert_eq!(slot_width("auto"), VIEWPORT_WIDTH);
        assert_eq!(slot_width("(orientation: portrait) 10px, 20rem"), 320.0);
    }

    #[test]
    fn the_smallest_candidate_dense_enough_is_picked() {
        let attributes = [
            (
                "srcset",
                "a-w1972.avif 1972w, a-w986.avif 986w, a-w632.avif 632w, a-w316.avif 316w",
            ),
            ("sizes", MAIN_SIZES),
        ];
        let attribute = |wanted: &str| {
            attributes
                .iter()
                .find(|(k, _)| *k == wanted)
                .map(|(_, v)| *v)
        };
        // 348 px at 1.75x needs 609 pixels.
        assert_eq!(picked_image(&attribute), Some(String::from("a-w632.avif")));
    }

    #[test]
    fn without_a_dense_enough_candidate_the_largest_is_picked() {
        assert_eq!(
            srcset_candidates("small.png, big.png 2x"),
            vec![
                (String::from("small.png"), Descriptor::Density(1.0)),
                (String::from("big.png"), Descriptor::Density(2.0)),
            ]
        );
        let attribute = |wanted: &str| (wanted == "srcset").then_some("a.png 100w, b.png 200w");
        assert_eq!(picked_image(&attribute), Some(String::from("b.png")));
    }

    #[test]
    fn a_page_counts_what_it_loads_once_and_not_what_it_links_to() {
        let image = vec![0u8; 5000];
        let dir = site(&[
            (
                "index.html",
                br#"<html><head><link rel="icon" href="/favicon.svg"><link rel="apple-touch-icon" href="/apple.png"><link href="/css/site.css" rel="stylesheet"><link rel="alternate" href="/feed.xml"></head><body><a href="/other">x</a><picture><source type="image/avif" srcset="/img/a-w632.avif 632w"><img src="/img/a-w632.webp" srcset="/img/a-w632.webp 632w"></picture><img src="/img/a-w632.avif"><img src="https://example.com/x.png"><script src="/js/vados.js"></script><script src="/js/vados-mermaid.js" data-mermaid-script="https://cdn.example/mermaid.mjs"></script><img src="/img/gone.png"></body></html>"#,
            ),
            ("favicon.svg", b"<svg></svg>"),
            ("apple.png", &image),
            ("css/site.css", b"@font-face{src:url(../fonts/a.woff2)}body{background:url(data:image/png;base64,AAAA)}"),
            ("fonts/a.woff2", &image[..1000]),
            ("img/a-w632.avif", &image),
            ("img/a-w632.webp", &image),
            ("js/vados.js", b"console.log(1)"),
            ("js/vados-mermaid.js", b"console.log(2)"),
            ("other.html", b"<html></html>"),
            ("feed.xml", b"<feed/>"),
        ]);
        let weights = measure(dir.path().to_str().unwrap(), None).unwrap();
        let index = weights.iter().find(|w| w.path == "/").unwrap();
        assert_eq!(
            index.part(Part::Images),
            5000 + transferred_size(&dir.path().join("favicon.svg"))
        );
        assert_eq!(index.part(Part::Fonts), 1000);
        assert!(index.part(Part::Css) > 0);
        assert!(index.part(Part::Js) > 0);
        assert_eq!(
            index.third_party,
            BTreeSet::from([
                String::from("https://cdn.example/mermaid.mjs"),
                String::from("https://example.com/x.png"),
            ])
        );
        assert_eq!(
            index.missing,
            BTreeSet::from([String::from("/img/gone.png")])
        );
        assert_eq!(weights[0].path, "/", "heaviest first");
        assert_eq!(weights.len(), 2);
    }

    #[test]
    fn text_with_characters_of_several_bytes_after_a_less_than_sign_is_read() {
        // The 10th byte after the first `<` is inside the `é`.
        let html = "<p>3 < 1234567é</p><img src=\"/a.png\"></picture>é";
        assert_eq!(loads_of(html), vec![String::from("/a.png")]);
    }

    #[test]
    fn absolute_addresses_on_the_site_are_its_own() {
        let dir = site(&[
            ("index.html", br#"<img src="https://example.org/a.png">"#),
            ("a.png", &[0u8; 300]),
        ]);
        let weights = measure(dir.path().to_str().unwrap(), Some("https://example.org")).unwrap();
        assert_eq!(weights[0].part(Part::Images), 300);
        assert!(weights[0].third_party.is_empty());
    }

    #[test]
    fn text_counts_compressed_and_images_as_they_are() {
        let dir = site(&[
            ("a.html", " ".repeat(10_000).as_bytes()),
            ("b.png", &[7u8; 10_000]),
        ]);
        assert!(transferred_size(&dir.path().join("a.html")) < 200);
        assert_eq!(transferred_size(&dir.path().join("b.png")), 10_000);
    }

    #[test]
    fn pages_over_budget_are_warned_about() {
        let page = |path: &str, bytes: u64| PageWeight {
            path: path.to_string(),
            bytes: BTreeMap::from([(Part::Html, bytes)]),
            third_party: BTreeSet::new(),
            missing: BTreeSet::new(),
        };
        let findings =
            budget_findings(&[page("/heavy", 600_000), page("/light", 500_000)], 500_000);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].kind, FindingKind::PageOverWeightBudget);
        assert_eq!(findings[0].location, "/heavy");
        assert_eq!(
            findings[0].detail.as_deref(),
            Some("600.0 kB on a first visit, budget 500.0 kB")
        );
    }

    #[test]
    fn the_co2_estimate_follows_the_model() {
        // 1 GB: 0.3 kWh at 494 g/kWh.
        assert!((estimated_grams_co2(1_000_000_000) - 148.2).abs() < 1e-9);
    }

    #[test]
    fn the_report_summarises_median_and_heaviest() {
        let page = |path: &str, bytes: u64| PageWeight {
            path: path.to_string(),
            bytes: BTreeMap::from([(Part::Images, bytes)]),
            third_party: BTreeSet::new(),
            missing: BTreeSet::from([String::from("/css/main.min.css")]),
        };
        let text = report(&[page("/a", 3000), page("/b", 2000), page("/c", 1000)]);
        assert!(
            text.contains("3 page(s): median 2.0 kB, heaviest 3.0 kB (/a)"),
            "{text}"
        );
        assert!(
            text.contains("not weighed, not in the published site: /css/main.min.css (3 page(s))")
        );
        assert!(text.contains("estimated CO2e per visit"));
    }
}
