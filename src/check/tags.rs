//! Tags in page.json and where their pages go. See `vados.allium`'s
//! `TagsGroupPages`.

use super::{Finding, FindingKind};
use crate::config_files::{MainConfig, PageConfig};
use crate::tags::{is_usable_tags_path, similar_tags, tag_href, tag_slug, DEFAULT_TAGS_PATH};
use std::collections::{BTreeSet, HashMap};

fn tags_path(main_config: Option<&MainConfig>) -> String {
    main_config
        .map(MainConfig::get_tags_path)
        .unwrap_or_else(|| String::from(DEFAULT_TAGS_PATH))
}

fn listed(page: &PageConfig) -> bool {
    page.listed.unwrap_or(true)
}

/// The pages `generate` publishes for tags -- the overview and one per tag
/// a listed page carries -- so links to them count as links to pages.
pub(super) fn published_tag_paths(
    main_config: Option<&MainConfig>,
    pages: &HashMap<String, PageConfig>,
) -> Vec<String> {
    let slugs: BTreeSet<String> = pages
        .values()
        .filter(|p| listed(p))
        .flat_map(|p| p.tags.iter().map(|t| tag_slug(t)))
        .filter(|s| !s.is_empty())
        .collect();
    if slugs.is_empty() {
        return vec![];
    }
    let base = tags_path(main_config);
    std::iter::once(base.clone())
        .chain(slugs.iter().map(|s| tag_href(&base, s)))
        .collect()
}

pub(super) fn check_tags(
    source: &str,
    main_config: Option<&MainConfig>,
    pages: &HashMap<String, PageConfig>,
    findings: &mut Vec<Finding>,
) {
    if let Some(path) = main_config
        .and_then(|c| c.tags.as_ref())
        .and_then(|t| t.path.as_deref())
        .filter(|p| !is_usable_tags_path(p))
    {
        findings.push(Finding {
            kind: FindingKind::UnusableTagsPath,
            location: format!("{source}/main.json"),
            detail: Some(path.to_string()),
        });
    }
    let mut paths: Vec<&String> = pages.keys().collect();
    paths.sort();
    // Where each way of writing a tag first turns up, to point at.
    let mut first_seen: HashMap<String, &str> = HashMap::new();
    let mut written = vec![];
    for path in paths {
        for tag in &pages[path].tags {
            if tag_slug(tag).is_empty() {
                findings.push(Finding {
                    kind: FindingKind::TagWithoutLetters,
                    location: path.clone(),
                    detail: Some(tag.clone()),
                });
                continue;
            }
            let tag = tag.trim().to_string();
            if !first_seen.contains_key(&tag) {
                first_seen.insert(tag.clone(), path);
                written.push(tag);
            }
        }
    }
    for (one, other) in similar_tags(written.iter().map(String::as_str)) {
        findings.push(Finding {
            kind: FindingKind::SimilarTags,
            location: first_seen[&other].to_string(),
            detail: Some(format!("{one} / {other}")),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::*;
    use super::*;

    fn tagged_site(name: &str, main_json: &str) -> TestSite {
        let site = TestSite::new(name);
        site.write_source("main.json", main_json);
        site.write_source("menu.json", VALID_MENU_JSON);
        site.write_source("page.json", VALID_PAGE_JSON);
        site.write_source(
            "a/page.json",
            r#"{"title":"A","content":"<p><a href=\"/topics/rust\">Rust</a></p>","tags":["Rust","events"]}"#,
        );
        site.write_source(
            "b/page.json",
            r#"{"title":"B","content":"<p>b</p>","tags":["rust","event","??"]}"#,
        );
        site
    }

    #[test]
    fn similar_and_empty_tags_are_warnings_and_tag_pages_are_link_targets() {
        let site = tagged_site("tags", VALID_MAIN_JSON);
        let report = site.check();
        assert_eq!(count_kind(&report, FindingKind::SimilarTags), 2);
        assert!(has_kind_at(&report, FindingKind::SimilarTags, "/b"));
        assert_eq!(count_kind(&report, FindingKind::TagWithoutLetters), 1);
        // The link to /topics/rust in /a's content resolves.
        assert_eq!(count_kind(&report, FindingKind::BrokenContentLink), 0);
        assert!(report.passed());
    }

    #[test]
    fn an_unusable_tags_path_is_a_warning() {
        let main = VALID_MAIN_JSON.replacen(
            r#""footerContent""#,
            r#""tags": {"path": "topics"}, "footerContent""#,
            1,
        );
        let report = tagged_site("tags_path", &main).check();
        assert_eq!(count_kind(&report, FindingKind::UnusableTagsPath), 1);
    }
}
