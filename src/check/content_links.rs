use super::{Finding, FindingKind};

use super::accessibility::rendered_content;
use crate::link_check::page_links_in;
use std::collections::HashSet;

/// Links in a page's own content to pages that don't exist, without needing a
/// build. Only addresses that can only be a page: anything naming a file could
/// be a static file or something `generate` writes, which `--output` checks.
pub(super) fn check_content_links(
    source: &str,
    path: &str,
    location: &str,
    reference: &str,
    link_targets: &HashSet<&str>,
    findings: &mut Vec<Finding>,
) {
    let Some(html) = rendered_content(source, path, reference) else {
        return;
    };
    for target in page_links_in(&html) {
        let page = target.trim_end_matches('/');
        let page = if page.is_empty() { "/" } else { page };
        if !link_targets.contains(page) {
            findings.push(Finding {
                kind: FindingKind::BrokenContentLink,
                location: String::from(location),
                detail: Some(target),
            });
        }
    }
}
