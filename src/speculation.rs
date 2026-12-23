//! The Speculation Rules every page carries unless `"speculationRules":
//! false`: browsers that support them fetch a same-site page in the
//! background once the reader hovers over (or presses) a link to it, so the
//! next page opens sooner. Browsers without support ignore the element.
//!
//! Prefetch, not prerender: prerendering would run the next page's scripts
//! (Mermaid from jsDelivr, a Luma checkout, embeds) on a mere hover, and a
//! hover that doesn't end in a click would cost the whole page's weight
//! rather than its HTML.
//!
//! See `vados.allium`'s `NavigationIsSpeculated`.

use serde_json::{json, Value};

/// When a hovered link is fetched: Chrome's `moderate` waits for about 200
/// ms of hovering, or a press on a touch screen.
const EAGERNESS: &str = "moderate";

/// Links that are never fetched ahead: a path ending in a file extension
/// (feeds, calendar files, Markdown alternates, images, downloads; pages
/// are published without one), and what the site author marks.
const EXCLUDED_PATHS: &str = "/*.:ext";
const EXCLUDED_LINKS: [&str; 3] = ["[download]", "[rel~=nofollow]", ".no-prefetch"];

/// The rules as the inline `<script type="speculationrules">` holds them,
/// the same on every page of a site, so one CSP hash covers them all.
/// `contact_action` is where the contact form posts, kept out when it's a
/// path on the site.
pub(crate) fn speculation_rules(contact_action: Option<&str>) -> String {
    let mut excluded_paths = vec![Value::from(EXCLUDED_PATHS)];
    if let Some(action) = contact_action.filter(|a| crate::contact::is_site_path(a)) {
        excluded_paths.push(Value::from(url_pattern_literal(action.trim())));
    }
    let rules = json!({
        "prefetch": [{
            "source": "document",
            "where": {"and": [
                {"href_matches": "/*"},
                {"not": {"href_matches": excluded_paths}},
                {"not": {"selector_matches": EXCLUDED_LINKS}},
            ]},
            "eagerness": EAGERNESS,
        }]
    });
    rules.to_string().replace("</", "<\\/")
}

/// `path` as a URL pattern that matches only itself: the characters with a
/// meaning in a pattern escaped.
fn url_pattern_literal(path: &str) -> String {
    let mut pattern = String::with_capacity(path.len());
    for c in path.chars() {
        if matches!(c, ':' | '*' | '(' | ')' | '{' | '}' | '?' | '+' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(contact_action: Option<&str>) -> Value {
        serde_json::from_str(&speculation_rules(contact_action)).unwrap()
    }

    #[test]
    fn same_site_links_are_prefetched_on_hover() {
        let rules = parsed(None);
        let rule = &rules["prefetch"][0];
        assert_eq!(rule["source"], "document");
        assert_eq!(rule["eagerness"], "moderate");
        assert_eq!(rule["where"]["and"][0]["href_matches"], "/*");
        assert!(rules.get("prerender").is_none());
    }

    #[test]
    fn files_and_marked_links_are_left_alone() {
        let rules = parsed(None);
        let and = &rules["prefetch"][0]["where"]["and"];
        assert_eq!(and[1]["not"]["href_matches"], json!(["/*.:ext"]));
        assert_eq!(
            and[2]["not"]["selector_matches"],
            json!(["[download]", "[rel~=nofollow]", ".no-prefetch"])
        );
    }

    #[test]
    fn a_contact_endpoint_on_the_site_is_left_alone() {
        let rules = parsed(Some(" /api/contact "));
        assert_eq!(
            rules["prefetch"][0]["where"]["and"][1]["not"]["href_matches"],
            json!(["/*.:ext", "/api/contact"])
        );
        let rules = parsed(Some("/send:it(now)"));
        assert_eq!(
            rules["prefetch"][0]["where"]["and"][1]["not"]["href_matches"][1],
            r"/send\:it\(now\)"
        );
    }

    #[test]
    fn an_endpoint_elsewhere_needs_no_rule() {
        let rules = parsed(Some("https://forms.example/f/1"));
        assert_eq!(
            rules["prefetch"][0]["where"]["and"][1]["not"]["href_matches"],
            json!(["/*.:ext"])
        );
    }

    #[test]
    fn the_rules_cannot_end_their_script() {
        assert!(!speculation_rules(Some("/a</script>")).contains("</"));
    }
}
