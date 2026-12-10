//! The contact form's settings in main.json. See `vados.allium`'s
//! `ContactForm`.

use super::{Finding, FindingKind};
use crate::config_files::{ContactBackend, ContactConfig, ContactField, PageConfig};
use crate::contact::{is_https_endpoint, is_site_path, worker_problem};
use std::collections::{HashMap, HashSet};

pub(super) fn check_contact(
    source: &str,
    contact: &ContactConfig,
    pages: &HashMap<String, PageConfig>,
    findings: &mut Vec<Finding>,
) {
    let location = format!("{source}/main.json");
    let mut push = |kind, detail: String| {
        findings.push(Finding {
            kind,
            location: location.clone(),
            detail: Some(detail),
        })
    };
    for (key, value) in [
        ("page", contact.page.as_deref()),
        ("successPage", contact.success_page.as_deref()),
    ] {
        if let Some(value) = value.filter(|v| !is_site_path(v)) {
            push(
                FindingKind::ContactPathInvalid,
                format!("contact.{key}: {value}"),
            );
        }
    }
    match contact.backend {
        ContactBackend::Custom => match contact.endpoint.as_deref() {
            Some(endpoint) if is_https_endpoint(endpoint) => {}
            Some(endpoint) => push(
                FindingKind::ContactEndpointInvalid,
                format!("contact.endpoint must be a full https:// address: {endpoint}"),
            ),
            None => push(
                FindingKind::ContactEndpointInvalid,
                String::from("a custom contact form needs contact.endpoint"),
            ),
        },
        ContactBackend::Cloudflare => {
            if let Some(endpoint) = contact.endpoint.as_deref().filter(|e| !is_site_path(e)) {
                push(
                    FindingKind::ContactEndpointInvalid,
                    format!("contact.endpoint must be a path on the site, such as /api/contact: {endpoint}"),
                );
            }
        }
        ContactBackend::Netlify => {}
    }
    let backend = contact.backend;
    let misplaced = [
        (
            "name",
            contact.name.is_some(),
            backend == ContactBackend::Netlify,
        ),
        (
            "endpoint",
            contact.endpoint.is_some(),
            backend != ContactBackend::Netlify,
        ),
        (
            "honeypotField",
            contact.honeypot_field.is_some(),
            backend == ContactBackend::Custom,
        ),
        (
            "hiddenFields",
            contact.hidden_fields.is_some(),
            backend == ContactBackend::Custom,
        ),
        (
            "turnstileSiteKey",
            contact.turnstile_site_key.is_some(),
            backend == ContactBackend::Cloudflare,
        ),
    ];
    for (key, given, applies) in misplaced {
        if given && !applies {
            push(
                FindingKind::ContactSettingIgnored,
                format!("contact.{key} with backend {backend}"),
            );
        }
    }
    let fields = contact.fields.clone().unwrap_or_default();
    let mut seen = HashSet::new();
    for field in &fields {
        if !seen.insert(*field) {
            push(FindingKind::DuplicateContactField, field.key().to_string());
        }
    }
    if seen.contains(&ContactField::Name)
        && (seen.contains(&ContactField::FirstName) || seen.contains(&ContactField::LastName))
    {
        push(
            FindingKind::ContactNameTwice,
            String::from("name with firstName or lastName"),
        );
    }
    for (name, value) in contact.hidden_fields.iter().flatten() {
        if value.trim().starts_with('/') {
            push(
                FindingKind::ContactRedirectNotAbsolute,
                format!("contact.hiddenFields.{name}: {value}"),
            );
        }
    }
    if let Some(page) = pages.get(&contact.page_path()) {
        if page.noindex == Some(true) {
            push(FindingKind::ContactPageNoindexed, contact.page_path());
        }
    }
    if backend == ContactBackend::Cloudflare {
        if contact.turnstile_site_key().is_none() {
            push(
                FindingKind::ContactWithoutTurnstile,
                String::from("contact.turnstileSiteKey"),
            );
        }
        if let Some(problem) = worker_problem(source, &contact.cloudflare_endpoint()) {
            push(FindingKind::ContactWorkerNotSetUp, problem);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{TestSite, VALID_MENU_JSON, VALID_PAGE_JSON};
    use super::*;

    fn site(name: &str, contact: &str) -> TestSite {
        let site = TestSite::new(name);
        site.write_source(
            "main.json",
            &format!(
                r#"{{"siteTitle":"T","jsFiles":[],"cssFiles":[],"footerContent":"<p>f</p>","contact":{contact}}}"#
            ),
        );
        site.write_source("menu.json", VALID_MENU_JSON);
        site.write_source("page.json", VALID_PAGE_JSON);
        site
    }

    fn kinds(site: &TestSite) -> Vec<(FindingKind, String)> {
        site.check()
            .findings
            .into_iter()
            .map(|f| (f.kind, f.detail.unwrap_or_default()))
            .collect()
    }

    #[test]
    fn a_netlify_form_with_defaults_has_no_findings() {
        let site = site("contact_netlify", r#"{"backend":"netlify"}"#);
        assert_eq!(kinds(&site), vec![]);
    }

    #[test]
    fn a_custom_form_needs_an_https_endpoint() {
        for (name, contact) in [
            ("contact_no_endpoint", r#"{"backend":"custom"}"#),
            (
                "contact_http_endpoint",
                r#"{"backend":"custom","endpoint":"http://forms.example/f"}"#,
            ),
        ] {
            let site = site(name, contact);
            let found = kinds(&site);
            assert_eq!(found.len(), 1, "{found:?}");
            assert_eq!(found[0].0, FindingKind::ContactEndpointInvalid);
            assert_eq!(found[0].0.severity(), super::super::Severity::Error);
        }
    }

    #[test]
    fn settings_for_another_backend_are_reported_as_ignored() {
        let site = site(
            "contact_misplaced",
            r#"{"backend":"netlify","endpoint":"https://x.example","honeypotField":"_gotcha","turnstileSiteKey":"k"}"#,
        );
        let found = kinds(&site);
        let ignored: Vec<_> = found
            .iter()
            .filter(|(k, _)| *k == FindingKind::ContactSettingIgnored)
            .map(|(_, d)| d.as_str())
            .collect();
        assert_eq!(
            ignored,
            [
                "contact.endpoint with backend netlify",
                "contact.honeypotField with backend netlify",
                "contact.turnstileSiteKey with backend netlify"
            ]
        );
    }

    #[test]
    fn fields_paths_and_redirects_are_checked() {
        let site = site(
            "contact_fields",
            r#"{"backend":"custom","endpoint":"https://x.example/f","page":"contact","fields":["name","firstName","email","email","message"],"hiddenFields":{"_next":"/thanks"}}"#,
        );
        let found = kinds(&site);
        for expected in [
            (FindingKind::ContactPathInvalid, "contact.page: contact"),
            (FindingKind::DuplicateContactField, "email"),
            (
                FindingKind::ContactNameTwice,
                "name with firstName or lastName",
            ),
            (
                FindingKind::ContactRedirectNotAbsolute,
                "contact.hiddenFields._next: /thanks",
            ),
        ] {
            assert!(
                found
                    .iter()
                    .any(|(k, d)| *k == expected.0 && d == expected.1),
                "{expected:?} in {found:?}"
            );
        }
    }

    #[test]
    fn a_noindexed_form_page_is_a_warning() {
        let site = site("contact_noindex", r#"{"backend":"netlify"}"#);
        site.write_source(
            "contact/page.json",
            r#"{"title":"Contact","content":"<p>x</p>","noindex":true}"#,
        );
        assert!(kinds(&site)
            .iter()
            .any(|(k, _)| *k == FindingKind::ContactPageNoindexed));
    }

    #[test]
    fn a_cloudflare_form_wants_turnstile_and_a_worker() {
        let site = site("contact_cloudflare", r#"{"backend":"cloudflare"}"#);
        let found = kinds(&site);
        assert!(found
            .iter()
            .any(|(k, _)| *k == FindingKind::ContactWithoutTurnstile));
        assert!(found
            .iter()
            .any(|(k, d)| *k == FindingKind::ContactWorkerNotSetUp
                && d.starts_with("no wrangler.jsonc")));

        site.write_project("wrangler.jsonc", r#"{"assets":{"directory":"./public"}}"#);
        assert!(kinds(&site)
            .iter()
            .any(|(k, d)| *k == FindingKind::ContactWorkerNotSetUp
                && d == "wrangler.jsonc names no Worker (`main`)"));

        site.write_project(
            "wrangler.jsonc",
            r#"{"main":"worker/contact.ts","assets":{"directory":"./public"}}"#,
        );
        assert!(kinds(&site)
            .iter()
            .any(|(k, d)| *k == FindingKind::ContactWorkerNotSetUp
                && d.contains("doesn't send /api/contact")));

        site.write_project(
            "wrangler.jsonc",
            r#"{"main":"worker/contact.ts","assets":{"directory":"./public","run_worker_first":["/api/contact"]}}"#,
        );
        assert!(!kinds(&site)
            .iter()
            .any(|(k, _)| *k == FindingKind::ContactWorkerNotSetUp));
    }

    #[test]
    fn generated_contact_pages_count_as_link_targets() {
        let site = site("contact_links", r#"{"backend":"netlify"}"#);
        site.write_source(
            "page.json",
            r#"{"title":"Home","content":"<p><a href=\"/contact\">Contact</a> <a href=\"/contact/thanks\">t</a></p>"}"#,
        );
        assert_eq!(kinds(&site), vec![]);
    }
}
