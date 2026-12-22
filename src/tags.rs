//! Tags: the topics pages say they are about (`tags` in page.json), and the
//! pages vados publishes for them -- one listing every topic, and one per
//! topic listing its pages. See `vados.allium`'s `TagsGroupPages`.

use crate::config_files::{ChildOrder, PageConfig};
use crate::structure::{display_order, Item, Structure};
use crate::ui_text::UiText;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Where tag pages go unless `main.json`'s `tags.path` says otherwise.
pub(crate) const DEFAULT_TAGS_PATH: &str = "/topics";

/// Whether `path` can hold the tag pages: a page path below the home page,
/// of plain segments.
pub(crate) fn is_usable_tags_path(path: &str) -> bool {
    let path = path.trim().trim_end_matches('/');
    path.starts_with('/')
        && path.len() > 1
        && path[1..].split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && segment
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        })
}

/// The last part of a tag's page address: lowercase, accents taken off Latin
/// letters, and anything that isn't a letter or digit turned into single
/// hyphens. `"Café & Culture"` becomes `cafe-culture`. Two tags with the same
/// slug are the same tag. Empty for a tag with no letters or digits.
pub(crate) fn tag_slug(tag: &str) -> String {
    let mut slug = String::new();
    for c in tag.trim().chars().flat_map(char::to_lowercase) {
        match fold_accent(c) {
            Some(plain) => slug.push_str(plain),
            None if c.is_alphanumeric() => slug.push(c),
            None => {
                if !slug.is_empty() && !slug.ends_with('-') {
                    slug.push('-');
                }
            }
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

/// A lowercase Latin letter with an accent, without it.
fn fold_accent(c: char) -> Option<&'static str> {
    Some(match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'æ' => "ae",
        'ç' | 'ć' | 'č' => "c",
        'ď' | 'đ' => "d",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => "e",
        'ğ' => "g",
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => "i",
        'ł' | 'ľ' | 'ĺ' => "l",
        'ñ' | 'ń' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => "o",
        'œ' => "oe",
        'ř' | 'ŕ' => "r",
        'ś' | 'š' | 'ş' | 'ș' => "s",
        'ß' => "ss",
        'ť' | 'ţ' | 'ț' => "t",
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'ų' => "u",
        'ý' | 'ÿ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        'þ' => "th",
        'ð' => "d",
        _ => return None,
    })
}

/// A page's tags as it should show them: trimmed, without ones that have no
/// letters or digits, and each tag once, as first written.
pub(crate) fn page_tags(declared: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    declared
        .iter()
        .map(|t| t.trim())
        .filter(|t| {
            let slug = tag_slug(t);
            !slug.is_empty() && seen.insert(slug)
        })
        .map(String::from)
        .collect()
}

/// One tag and the listed pages carrying it, in the order its page lists
/// them: dated pages newest first, then the rest by order and title.
pub(crate) struct Tag {
    pub(crate) slug: String,
    /// As the first page carrying it, by path, writes it.
    pub(crate) name: String,
    pub(crate) pages: Vec<Arc<Item>>,
}

/// Every tag of a listed page, by slug. Unlisted pages are listed nowhere,
/// so they don't count, and their tags only get a page through a listed one.
pub(crate) fn collect_tags(structure: &Structure) -> BTreeMap<String, Tag> {
    let mut items = structure.get_all_items();
    items.retain(|i| i.listed);
    items.sort_by(|a, b| a.path.cmp(&b.path));
    let mut tags: BTreeMap<String, Tag> = BTreeMap::new();
    for item in items {
        for name in &item.tags {
            let slug = tag_slug(name);
            tags.entry(slug.clone())
                .or_insert_with(|| Tag {
                    slug,
                    name: name.clone(),
                    pages: vec![],
                })
                .pages
                .push(item.clone());
        }
    }
    for tag in tags.values_mut() {
        tag.pages
            .sort_by(|a, b| display_order(ChildOrder::DateDesc, a, b).then(a.path.cmp(&b.path)));
    }
    tags
}

/// The address of a tag's page.
pub(crate) fn tag_href(tags_path: &str, slug: &str) -> String {
    format!("{tags_path}/{slug}")
}

/// The pages to publish for the tags, where the site has none of its own:
/// the overview at `tags_path` and one per tag below it. They are unlisted,
/// like the search page, so no menu or tile names them unless the maintainer
/// links them.
pub(crate) fn generated_pages(
    tags_path: &str,
    tags: &BTreeMap<String, Tag>,
    ui: &UiText,
) -> Vec<Item> {
    if tags.is_empty() {
        return vec![];
    }
    let mut overview = PageConfig::new(tags_path);
    overview.title = String::from(ui.tags_title);
    overview.content = String::new();
    overview.listed = Some(false);
    let mut pages = vec![Item::new(String::from(tags_path), overview)];
    for tag in tags.values() {
        let path = tag_href(tags_path, &tag.slug);
        let mut config = PageConfig::new(&path);
        config.title = tag.name.clone();
        config.content = String::new();
        config.listed = Some(false);
        pages.push(Item::new(path, config));
    }
    pages
}

/// Pairs of tags that are probably meant to be one: written differently
/// for the same slug (`Accessibility`, `accessibility`), or one the other
/// plus an `s` (`event`, `events`). Each pair once, in a stable order.
pub(crate) fn similar_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Vec<(String, String)> {
    let mut spellings: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for tag in tags {
        let slug = tag_slug(tag);
        if slug.is_empty() {
            continue;
        }
        let names = spellings.entry(slug).or_default();
        let tag = tag.trim().to_string();
        if !names.contains(&tag) {
            names.push(tag);
        }
    }
    let mut pairs = vec![];
    for names in spellings.values() {
        for other in &names[1..] {
            pairs.push((names[0].clone(), other.clone()));
        }
    }
    for (slug, names) in &spellings {
        if let Some(plural) = spellings.get(&format!("{slug}s")) {
            pairs.push((names[0].clone(), plural[0].clone()));
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_lowercase_plain_and_hyphenated() {
        assert_eq!(tag_slug("Accessibility"), "accessibility");
        assert_eq!(tag_slug("  Café & Culture "), "cafe-culture");
        assert_eq!(tag_slug("Straße"), "strasse");
        assert_eq!(tag_slug("C++ / Rust"), "c-rust");
        assert_eq!(tag_slug("Новости"), "новости");
        assert_eq!(tag_slug("2026"), "2026");
        assert_eq!(tag_slug("!!"), "");
    }

    #[test]
    fn a_page_shows_each_tag_once_as_first_written() {
        let declared = ["Rust", " rust", "", "?", "Events"].map(String::from);
        assert_eq!(page_tags(&declared), ["Rust", "Events"]);
    }

    #[test]
    fn spelling_differences_and_plurals_are_similar() {
        let pairs = similar_tags(["Accessibility", "accessibility", "event", "events", "rust"]);
        assert_eq!(
            pairs,
            [
                (String::from("Accessibility"), String::from("accessibility")),
                (String::from("event"), String::from("events")),
            ]
        );
    }

    #[test]
    fn tags_paths_are_plain_page_paths() {
        assert!(is_usable_tags_path("/topics"));
        assert!(is_usable_tags_path("/blog/onderwerpen/"));
        assert!(!is_usable_tags_path("/"));
        assert!(!is_usable_tags_path("topics"));
        assert!(!is_usable_tags_path("/a//b"));
        assert!(!is_usable_tags_path("/a/../b"));
        assert!(!is_usable_tags_path("/a b"));
    }
}
