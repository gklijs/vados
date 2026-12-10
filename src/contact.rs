//! The optional contact form: a real HTML form on one page, posting to
//! Netlify Forms, to a Cloudflare Worker next to the site, or to a form
//! service of the site's choosing. See `vados.allium`'s `ContactForm`.

use crate::config_files::{ContactBackend, ContactConfig, ContactField, PageConfig};
use crate::structure::Item;
use crate::templates::{ContactFieldView, ContactFormTemplate};
use crate::ui_text::UiText;
use askama::Template;

/// Cloudflare Turnstile's widget script, loaded only by the form's page.
pub(crate) const TURNSTILE_SCRIPT_URL: &str =
    "https://challenges.cloudflare.com/turnstile/v0/api.js";

/// The Cloudflare Worker that receives the form, as `init` and `contact
/// enable` write it.
pub const WORKER_SOURCE: &str = include_str!("../assets/cloudflare/contact-worker.js");

/// Where the Worker goes, relative to the project root.
pub const WORKER_PATH: &str = "worker/contact.js";

/// Whether `endpoint` can be a `custom` form's address: a full `https://`
/// URL with a host.
pub(crate) fn is_https_endpoint(endpoint: &str) -> bool {
    url::Url::parse(endpoint.trim())
        .is_ok_and(|url| url.scheme() == "https" && url.host_str().is_some_and(|h| !h.is_empty()))
}

/// Whether `path` is a site path vados can publish a page at.
pub(crate) fn is_site_path(path: &str) -> bool {
    let path = path.trim();
    path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains(['?', '#', ' ', '\\'])
        && !path
            .split('/')
            .any(|segment| segment == "." || segment == "..")
}

/// Where the form posts, when it can be published at all: a `custom` form
/// without a usable endpoint, or a Cloudflare endpoint that isn't a site
/// path, is left off the page.
pub(crate) fn publishable_action(config: &ContactConfig) -> Option<String> {
    let action = config.action()?;
    match config.backend {
        ContactBackend::Custom => is_https_endpoint(&action).then_some(action),
        ContactBackend::Cloudflare => is_site_path(&action).then_some(action),
        ContactBackend::Netlify => Some(action),
    }
}

fn page(path: &str, title: &str, text: &str, listed: bool, noindex: bool) -> Item {
    let mut config = PageConfig::new(path);
    config.title = String::from(title);
    config.content = format!("<p>{text}</p>");
    config.listed = Some(listed);
    config.noindex = noindex.then_some(true);
    Item::new(String::from(path), config)
}

/// The pages the form needs that vados makes when the site has none there:
/// the form's own page, the thank-you page and, for the Worker, the page it
/// sends visitors to when sending failed. The form's page stays out of
/// tiles and feeds but not out of search engines; the other two stay out of
/// both, like any confirmation page.
pub(crate) fn generated_pages(config: &ContactConfig, ui: &UiText) -> Vec<Item> {
    let mut pages = vec![page(
        &config.page_path(),
        ui.contact_title,
        ui.contact_intro,
        false,
        false,
    )];
    if let Some(success) = config.success_path() {
        pages.push(page(
            &success,
            ui.contact_thanks_title,
            ui.contact_thanks_text,
            false,
            true,
        ));
    }
    if let Some(error) = config.error_path() {
        pages.push(page(
            &error,
            ui.contact_error_title,
            ui.contact_error_text,
            false,
            true,
        ));
    }
    pages
}

fn field_view(field: ContactField, ui: &UiText) -> ContactFieldView {
    let (label, input_type, autocomplete) = match field {
        ContactField::Name => (ui.contact_name, "text", "name"),
        ContactField::FirstName => (ui.contact_first_name, "text", "given-name"),
        ContactField::LastName => (ui.contact_last_name, "text", "family-name"),
        ContactField::Email => (ui.contact_email, "email", "email"),
        ContactField::Phone => (ui.contact_phone, "tel", "tel"),
        ContactField::Subject => (ui.contact_subject, "text", "off"),
        ContactField::Message => (ui.contact_message, "text", "off"),
    };
    ContactFieldView {
        key: field.key(),
        label,
        required: field.required(),
        multiline: field == ContactField::Message,
        input_type,
        autocomplete,
    }
}

/// The form as its page shows it, or `None` when it can't be published.
/// Fields named twice are shown once.
pub(crate) fn render_form(config: &ContactConfig, ui: &UiText, language: &str) -> Option<String> {
    let action = publishable_action(config)?;
    let mut seen = std::collections::HashSet::new();
    let fields = config
        .fields()
        .into_iter()
        .filter(|f| seen.insert(*f))
        .map(|f| field_view(f, ui))
        .collect();
    let mut form_attributes = vec![];
    let mut hidden_fields = vec![];
    match config.backend {
        ContactBackend::Netlify => {
            let name = config.netlify_name().to_string();
            form_attributes.push(("name", name.clone()));
            form_attributes.push(("data-netlify", String::from("true")));
            form_attributes.push((
                "netlify-honeypot",
                String::from(crate::config_files::HONEYPOT_FIELD),
            ));
            hidden_fields.push((String::from("form-name"), name));
        }
        ContactBackend::Custom => {
            for (name, value) in config.hidden_fields.iter().flatten() {
                hidden_fields.push((name.clone(), value.clone()));
            }
        }
        ContactBackend::Cloudflare => {}
    }
    let template = ContactFormTemplate {
        ui,
        action,
        form_attributes,
        hidden_fields,
        honeypot: config.honeypot(),
        fields,
        turnstile_site_key: config.turnstile_site_key(),
        language: language
            .split('-')
            .next()
            .unwrap_or("en")
            .to_ascii_lowercase(),
    };
    Some(template.render().unwrap())
}

/// The rate limit the scaffolded Worker gets: messages per minute from one
/// IP address, per Cloudflare location.
const RATE_LIMIT_PER_MINUTE: u32 = 5;

/// The top-level `wrangler.jsonc` settings the Worker needs, as lines to put
/// inside its outer braces. `to` is where messages go and `from` the
/// address on the site's own domain they are sent from; `directory` is
/// where `generate` publishes.
pub(crate) fn wrangler_settings(
    config: &ContactConfig,
    directory: &str,
    to: &str,
    from: &str,
) -> String {
    let json = |value: &str| serde_json::to_string(value).expect("a string is JSON");
    let endpoint = config.cloudflare_endpoint();
    let mut vars = vec![
        ("CONTACT_FROM", from.to_string()),
        ("CONTACT_TO", to.to_string()),
    ];
    if endpoint != ContactConfig::DEFAULT_CLOUDFLARE_ENDPOINT {
        vars.push(("CONTACT_ENDPOINT", endpoint.clone()));
    }
    if let Some(success) = config.success_path().filter(|p| p != "/contact/thanks") {
        vars.push(("CONTACT_SUCCESS", success));
    }
    if let Some(error) = config.error_path().filter(|p| p != "/contact/error") {
        vars.push(("CONTACT_ERROR", error));
    }
    let vars = vars
        .iter()
        .map(|(name, value)| format!("    \"{name}\": {}", json(value)))
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        r#"  // The contact form's Worker runs only for {endpoint}; everything else
  // is served from the generated site.
  "main": "{WORKER_PATH}",
  "assets": {{
    "directory": {directory},
    "binding": "ASSETS",
    "run_worker_first": [{endpoint_json}]
  }},
  // Sends to a verified destination address in Email Routing, which is free
  // on every Workers plan.
  "send_email": [{{ "name": "EMAIL", "destination_address": {to_json} }}],
  // At most {RATE_LIMIT_PER_MINUTE} messages a minute from one IP address, per Cloudflare location.
  // The namespace_id must be unique within your Cloudflare account.
  "ratelimits": [
    {{ "name": "CONTACT_RATE_LIMITER", "namespace_id": "1001", "simple": {{ "limit": {RATE_LIMIT_PER_MINUTE}, "period": 60 }} }}
  ],
  "vars": {{
{vars}
  }}"#,
        directory = json(directory),
        endpoint_json = json(&endpoint),
        to_json = json(to),
    )
}

/// The Wrangler configuration files Cloudflare reads, in its own order.
pub(crate) const WRANGLER_FILES: [&str; 3] = ["wrangler.jsonc", "wrangler.json", "wrangler.toml"];

/// What's missing for Cloudflare to run the Worker at `endpoint`, judged
/// from the Wrangler configuration next to the source tree.
pub(crate) fn worker_problem(source: &str, endpoint: &str) -> Option<String> {
    let dir = crate::files::project_dir(source);
    let Some((name, text)) = WRANGLER_FILES
        .iter()
        .find_map(|name| Some((*name, std::fs::read_to_string(dir.join(name)).ok()?)))
    else {
        return Some(String::from(
            "no wrangler.jsonc, wrangler.json or wrangler.toml next to the source",
        ));
    };
    let mentions_main =
        text.contains("\"main\"") || text.lines().any(|l| l.trim_start().starts_with("main"));
    if !mentions_main {
        return Some(format!("{name} names no Worker (`main`)"));
    }
    if !text.contains(endpoint) {
        return Some(format!(
            "{name} doesn't send {endpoint} to the Worker (`run_worker_first`)"
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_text::ui_text;

    fn config(json: &str) -> ContactConfig {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn paths_follow_the_page_and_the_backend() {
        let netlify = config(r#"{"backend":"netlify"}"#);
        assert_eq!(netlify.page_path(), "/contact");
        assert_eq!(netlify.success_path().as_deref(), Some("/contact/thanks"));
        assert_eq!(netlify.error_path(), None);
        assert_eq!(netlify.action().as_deref(), Some("/contact/thanks"));

        let cloudflare = config(r#"{"backend":"cloudflare","page":"over/contact/"}"#);
        assert_eq!(cloudflare.page_path(), "/over/contact");
        assert_eq!(
            cloudflare.error_path().as_deref(),
            Some("/over/contact/error")
        );
        assert_eq!(cloudflare.action().as_deref(), Some("/api/contact"));

        let custom = config(r#"{"backend":"custom","endpoint":"https://forms.example/f/1"}"#);
        assert_eq!(custom.success_path(), None);
        assert_eq!(custom.honeypot(), None);
        assert_eq!(
            publishable_action(&custom).as_deref(),
            Some("https://forms.example/f/1")
        );
    }

    #[test]
    fn a_custom_form_without_an_https_endpoint_is_not_published() {
        for endpoint in [
            None,
            Some("http://forms.example/f"),
            Some("/local"),
            Some(""),
        ] {
            let mut c = ContactConfig::new(ContactBackend::Custom);
            c.endpoint = endpoint.map(String::from);
            assert_eq!(render_form(&c, ui_text("en"), "en"), None, "{endpoint:?}");
        }
    }

    #[test]
    fn netlify_form_carries_what_netlify_detects() {
        let html = render_form(
            &config(r#"{"backend":"netlify","name":"vragen"}"#),
            ui_text("nl"),
            "nl",
        )
        .unwrap();
        assert!(html.contains(r#"action="/contact/thanks" method="post""#));
        assert!(html.contains(r#"name="vragen""#));
        assert!(html.contains(r#"data-netlify="true""#));
        assert!(html.contains(r#"netlify-honeypot="bot-field""#));
        assert!(html.contains(r#"<input type="hidden" name="form-name" value="vragen">"#));
        assert!(html.contains(r#"<input name="bot-field" tabindex="-1" autocomplete="off">"#));
        assert!(html.contains("Versturen"));
    }

    #[test]
    fn fields_have_labels_types_and_autocomplete() {
        let html = render_form(
            &config(
                r#"{"backend":"cloudflare","fields":["firstName","lastName","email","phone","message","email"]}"#,
            ),
            ui_text("nl"),
            "nl-BE",
        )
        .unwrap();
        for (key, label) in [
            ("firstName", "Voornaam"),
            ("lastName", "Achternaam"),
            ("email", "E-mailadres"),
            ("phone", "Telefoon"),
            ("message", "Vraag of opmerking"),
        ] {
            assert!(
                html.contains(&format!(
                    r#"<label class="label" for="contact-{key}">{label}"#
                )),
                "{key}"
            );
        }
        assert_eq!(html.matches(r#"name="email""#).count(), 1);
        assert!(html.contains(r#"type="email" autocomplete="email" required"#));
        assert!(html.contains(r#"type="tel" autocomplete="tel">"#));
        assert!(html.contains(r#"autocomplete="given-name">"#));
        assert!(html.contains(
            r#"<textarea class="textarea" id="contact-message" name="message" rows="6" required>"#
        ));
        assert!(html.contains("(niet verplicht)"));
        assert!(!html.contains("cf-turnstile"));
        assert!(html.contains(r#"<input name="bot-field""#));
    }

    #[test]
    fn custom_form_has_its_own_hidden_fields_and_honeypot() {
        let html = render_form(
            &config(
                r#"{"backend":"custom","endpoint":"https://formsubmit.co/x","honeypotField":"_honey","hiddenFields":{"_next":"https://example.com/contact/thanks","_subject":"A & B"}}"#,
            ),
            ui_text("en"),
            "en",
        )
        .unwrap();
        assert!(html.contains(r#"action="https://formsubmit.co/x" method="post">"#));
        assert!(html.contains(
            r#"<input type="hidden" name="_next" value="https://example.com/contact/thanks">"#
        ));
        assert!(html.contains(r#"value="A &#38; B""#) || html.contains(r#"value="A &amp; B""#));
        assert!(html.contains(r#"<input name="_honey""#));
        assert!(!html.contains("data-netlify"));
    }

    #[test]
    fn turnstile_widget_only_for_cloudflare_with_a_site_key() {
        let cloudflare = config(r#"{"backend":"cloudflare","turnstileSiteKey":"0x4AAA"}"#);
        let html = render_form(&cloudflare, ui_text("de"), "de").unwrap();
        assert!(html.contains(
            r#"<div class="cf-turnstile mb-4" data-sitekey="0x4AAA" data-language="de"></div>"#
        ));
        assert!(html.contains("<noscript>"));
        let netlify = config(r#"{"backend":"netlify","turnstileSiteKey":"0x4AAA"}"#);
        assert!(!render_form(&netlify, ui_text("de"), "de")
            .unwrap()
            .contains("cf-turnstile"));
    }

    #[test]
    fn generated_pages_are_unlisted_and_confirmations_are_noindexed() {
        let pages = generated_pages(&config(r#"{"backend":"cloudflare"}"#), ui_text("en"));
        let paths: Vec<_> = pages.iter().map(|p| p.path.as_str()).collect();
        assert_eq!(paths, ["/contact", "/contact/thanks", "/contact/error"]);
        assert!(pages.iter().all(|p| !p.listed));
        assert!(!pages[0].noindex);
        assert!(pages[1].noindex && pages[2].noindex);
        let custom = config(r#"{"backend":"custom","endpoint":"https://x.example/f"}"#);
        assert_eq!(generated_pages(&custom, ui_text("en")).len(), 1);
    }

    #[test]
    fn wrangler_settings_name_the_worker_bindings_and_non_default_pages() {
        let plain = wrangler_settings(
            &config(r#"{"backend":"cloudflare"}"#),
            "./public",
            "me@example.org",
            "contact@example.com",
        );
        assert!(plain.contains(r#""main": "worker/contact.js""#));
        assert!(plain.contains(r#""run_worker_first": ["/api/contact"]"#));
        assert!(plain.contains(r#""destination_address": "me@example.org""#));
        assert!(plain.contains(r#""CONTACT_FROM": "contact@example.com""#));
        assert!(!plain.contains("CONTACT_SUCCESS"));
        let moved = wrangler_settings(
            &config(r#"{"backend":"cloudflare","page":"/over","endpoint":"/api/vraag"}"#),
            "./public",
            "me@example.org",
            "contact@example.com",
        );
        assert!(moved.contains(r#""CONTACT_ENDPOINT": "/api/vraag""#));
        assert!(moved.contains(r#""CONTACT_SUCCESS": "/over/thanks""#));
        assert!(moved.contains(r#""CONTACT_ERROR": "/over/error""#));
        // What vados writes, it also accepts.
        let dir = std::env::temp_dir().join(format!("vados_wrangler_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("root")).unwrap();
        std::fs::write(dir.join("wrangler.jsonc"), format!("{{\n{moved}\n}}\n")).unwrap();
        assert_eq!(
            worker_problem(dir.join("root").to_str().unwrap(), "/api/vraag"),
            None
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn site_paths() {
        assert!(is_site_path("/api/contact"));
        assert!(!is_site_path("api/contact"));
        assert!(!is_site_path("//evil.example"));
        assert!(!is_site_path("/a/../b"));
        assert!(!is_site_path("/a?b"));
    }
}
