//! `contact enable` and `contact disable`: main.json's contact form, and for
//! Cloudflare the Worker that receives it. Like the other authoring commands
//! they check what they can before writing anything. See `vados.allium`'s
//! `ContactForm`.

use crate::config_files::{ContactBackend, ContactConfig, ContactField, MainConfig};
use crate::contact::{is_https_endpoint, is_site_path, worker_problem, WORKER_PATH, WORKER_SOURCE};
use crate::json_files::{read_json_for_edit as read_json, write_json_pretty};
use std::collections::BTreeMap;
use std::path::Path;

/// What `contact enable` was given. A setting not given stays as it is,
/// unless the backend changes: then the old backend's settings go.
#[derive(Debug, Default, Clone)]
pub struct GivenContact {
    /// `netlify`, `cloudflare` or `custom`; the current one when not given.
    pub backend: Option<String>,
    pub page: Option<String>,
    pub fields: Vec<String>,
    pub success_page: Option<String>,
    pub no_menu: bool,
    pub name: Option<String>,
    pub endpoint: Option<String>,
    pub honeypot_field: Option<String>,
    /// Each `name=value`, split at the first `=`.
    pub hidden_fields: Vec<String>,
    pub turnstile_site_key: Option<String>,
}

/// What `contact enable` did.
#[derive(Debug)]
pub struct ContactEnabled {
    pub page: String,
    pub backend: String,
    /// For Cloudflare: where the Worker is, and whether this run wrote it.
    pub worker: Option<(String, bool)>,
    /// For Cloudflare, when the Wrangler configuration doesn't look ready:
    /// what's missing, and the settings to add.
    pub wrangler_hint: Option<(String, String)>,
}

fn parse_backend(value: &str) -> Result<ContactBackend, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "netlify" => Ok(ContactBackend::Netlify),
        "cloudflare" => Ok(ContactBackend::Cloudflare),
        "custom" => Ok(ContactBackend::Custom),
        other => Err(format!(
            "`{other}` is not a contact form backend; use netlify, cloudflare or custom"
        )),
    }
}

fn changed(current: Option<ContactConfig>, given: GivenContact) -> Result<ContactConfig, String> {
    let backend = match (&given.backend, &current) {
        (Some(b), _) => parse_backend(b)?,
        (None, Some(c)) => c.backend,
        (None, None) => {
            return Err(String::from(
                "a new contact form needs --backend netlify, cloudflare or custom",
            ))
        }
    };
    let mut config = match current {
        Some(c) if c.backend == backend => c,
        // A different backend keeps only what applies to every backend.
        Some(c) => ContactConfig {
            page: c.page,
            fields: c.fields,
            menu: c.menu,
            success_page: c.success_page,
            ..ContactConfig::new(backend)
        },
        None => ContactConfig::new(backend),
    };
    for (flag, value) in [
        ("--page", &given.page),
        ("--success-page", &given.success_page),
    ] {
        if let Some(path) = value.as_deref().filter(|p| !is_site_path(p)) {
            return Err(format!(
                "{flag} must be a path on the site, such as /contact: {path}"
            ));
        }
    }
    if given.page.is_some() {
        config.page = given.page;
    }
    if given.success_page.is_some() {
        config.success_page = given.success_page;
    }
    if !given.fields.is_empty() {
        let fields = given
            .fields
            .iter()
            .map(|f| {
                ContactField::parse(f.trim()).ok_or_else(|| {
                    format!(
                        "`{f}` is not a contact form field; use {}",
                        ContactField::all().map(ContactField::key).join(", ")
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        config.fields = Some(fields);
    }
    if given.no_menu {
        config.menu = Some(false);
    }
    let only = |flag: &str, applies: bool, what: &str| {
        if applies {
            Ok(())
        } else {
            Err(format!("{flag} is only for {what}"))
        }
    };
    if given.name.is_some() {
        only("--name", backend == ContactBackend::Netlify, "netlify")?;
        config.name = given.name;
    }
    if let Some(endpoint) = given.endpoint {
        match backend {
            ContactBackend::Netlify => only("--endpoint", false, "custom and cloudflare")?,
            ContactBackend::Custom if !is_https_endpoint(&endpoint) => {
                return Err(format!(
                    "--endpoint must be a full https:// address: {endpoint}"
                ))
            }
            ContactBackend::Cloudflare if !is_site_path(&endpoint) => {
                return Err(format!(
                    "--endpoint must be a path on the site, such as /api/contact: {endpoint}"
                ))
            }
            _ => {}
        }
        config.endpoint = Some(endpoint);
    }
    if given.honeypot_field.is_some() {
        only(
            "--honeypot-field",
            backend == ContactBackend::Custom,
            "custom",
        )?;
        config.honeypot_field = given.honeypot_field;
    }
    if !given.hidden_fields.is_empty() {
        only(
            "--hidden-field",
            backend == ContactBackend::Custom,
            "custom",
        )?;
        let mut hidden = config.hidden_fields.take().unwrap_or_default();
        for field in &given.hidden_fields {
            match field.split_once('=') {
                Some((name, value)) if !name.trim().is_empty() => {
                    hidden.insert(name.trim().to_string(), value.to_string());
                }
                _ => return Err(format!("`{field}` is not of the form name=value")),
            }
        }
        config.hidden_fields = Some(hidden).filter(|h: &BTreeMap<_, _>| !h.is_empty());
    }
    if given.turnstile_site_key.is_some() {
        only(
            "--turnstile-site-key",
            backend == ContactBackend::Cloudflare,
            "cloudflare",
        )?;
        config.turnstile_site_key = given.turnstile_site_key;
    }
    if backend == ContactBackend::Custom && config.endpoint.is_none() {
        return Err(String::from(
            "a custom contact form needs --endpoint, the form service's https:// address",
        ));
    }
    Ok(config)
}

/// Writes the Worker next to the source tree unless one is there already.
/// Returns its path and whether it was written.
pub fn write_worker(source: &str) -> Result<(String, bool), String> {
    let path = crate::files::project_dir(source).join(WORKER_PATH);
    let shown = WORKER_PATH.to_string();
    if path.exists() {
        return Ok((shown, false));
    }
    std::fs::create_dir_all(path.parent().expect("the Worker path has a directory"))
        .and_then(|_| std::fs::write(&path, WORKER_SOURCE))
        .map_err(|e| format!("could not write {}: {e}", path.display()))?;
    Ok((shown, true))
}

/// `contact enable`.
pub fn enable_contact(source: &str, given: GivenContact) -> Result<ContactEnabled, String> {
    let main_json = Path::new(source).join("main.json");
    let mut main: MainConfig = read_json(&main_json).map_err(|e| e.to_string())?;
    let config = changed(main.contact.take(), given)?;
    let page = config.page_path();
    let backend = config.backend;
    main.contact = Some(config.clone());
    write_json_pretty(main_json.clone(), &main).map_err(|e| e.to_string())?;
    let (worker, wrangler_hint) = if backend == ContactBackend::Cloudflare {
        let worker = write_worker(source)?;
        let hint = worker_problem(source, &config.cloudflare_endpoint()).map(|problem| {
            (
                problem,
                crate::contact::wrangler_settings(
                    &config,
                    "./public",
                    "you@example.org",
                    "contact@your-domain.example",
                ),
            )
        });
        (Some(worker), hint)
    } else {
        (None, None)
    };
    Ok(ContactEnabled {
        page,
        backend: backend.to_string(),
        worker,
        wrangler_hint,
    })
}

/// `contact disable`: whether there was a contact form to remove. A
/// Cloudflare Worker is left where it is.
pub fn disable_contact(source: &str) -> Result<bool, String> {
    let main_json = Path::new(source).join("main.json");
    let mut main: MainConfig = read_json(&main_json).map_err(|e| e.to_string())?;
    if main.contact.take().is_none() {
        return Ok(false);
    }
    write_json_pretty(main_json.clone(), &main).map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    struct Project(PathBuf);

    impl Project {
        fn new() -> Project {
            let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
            let root = std::env::temp_dir().join(format!("vados_contact_authoring_{id}"));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("root")).unwrap();
            fs::write(
                root.join("root/main.json"),
                r#"{"$schema":"s","siteTitle":"T","jsFiles":[],"cssFiles":[],"footerContent":"<p>f</p>"}"#,
            )
            .unwrap();
            Project(root)
        }
        fn source(&self) -> String {
            self.0.join("root").to_str().unwrap().to_string()
        }
        fn main_json(&self) -> String {
            fs::read_to_string(self.0.join("root/main.json")).unwrap()
        }
        fn contact(&self) -> Option<ContactConfig> {
            serde_json::from_str::<MainConfig>(&self.main_json())
                .unwrap()
                .contact
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn given(backend: &str) -> GivenContact {
        GivenContact {
            backend: Some(backend.into()),
            ..GivenContact::default()
        }
    }

    #[test]
    fn netlify_with_fields_reaches_main_json_and_keeps_schema() {
        let p = Project::new();
        let outcome = enable_contact(
            &p.source(),
            GivenContact {
                fields: vec![
                    "firstName".into(),
                    "lastName".into(),
                    "email".into(),
                    "phone".into(),
                    "message".into(),
                ],
                ..given("netlify")
            },
        )
        .unwrap();
        assert_eq!(outcome.page, "/contact");
        assert!(outcome.worker.is_none());
        let contact = p.contact().unwrap();
        assert_eq!(contact.backend, ContactBackend::Netlify);
        assert_eq!(contact.fields().len(), 5);
        assert!(p.main_json().contains(r#""$schema": "s""#));
    }

    #[test]
    fn invalid_input_is_refused_and_nothing_is_written() {
        let p = Project::new();
        let before = p.main_json();
        for g in [
            GivenContact::default(),
            given("smtp"),
            given("custom"),
            GivenContact {
                endpoint: Some("http://x.example".into()),
                ..given("custom")
            },
            GivenContact {
                fields: vec!["website".into()],
                ..given("netlify")
            },
            GivenContact {
                page: Some("contact".into()),
                ..given("netlify")
            },
            GivenContact {
                turnstile_site_key: Some("k".into()),
                ..given("netlify")
            },
            GivenContact {
                hidden_fields: vec!["novalue".into()],
                endpoint: Some("https://x.example".into()),
                ..given("custom")
            },
        ] {
            assert!(enable_contact(&p.source(), g.clone()).is_err(), "{g:?}");
            assert_eq!(p.main_json(), before);
        }
    }

    #[test]
    fn rerunning_keeps_settings_and_a_new_backend_drops_the_old_ones() {
        let p = Project::new();
        enable_contact(
            &p.source(),
            GivenContact {
                endpoint: Some("https://formsubmit.co/x".into()),
                honeypot_field: Some("_honey".into()),
                hidden_fields: vec!["_next=https://example.com/t?a=b".into()],
                page: Some("/over".into()),
                ..given("custom")
            },
        )
        .unwrap();
        enable_contact(
            &p.source(),
            GivenContact {
                no_menu: true,
                ..GivenContact::default()
            },
        )
        .unwrap();
        let contact = p.contact().unwrap();
        assert_eq!(contact.honeypot_field.as_deref(), Some("_honey"));
        assert_eq!(
            contact.hidden_fields.unwrap()["_next"],
            "https://example.com/t?a=b"
        );
        assert_eq!(contact.menu, Some(false));
        enable_contact(&p.source(), given("netlify")).unwrap();
        let contact = p.contact().unwrap();
        assert_eq!(contact.backend, ContactBackend::Netlify);
        assert_eq!(contact.endpoint, None);
        assert_eq!(contact.honeypot_field, None);
        assert_eq!(contact.page.as_deref(), Some("/over"));
    }

    #[test]
    fn cloudflare_writes_the_worker_once_and_says_what_wrangler_needs() {
        let p = Project::new();
        let outcome = enable_contact(&p.source(), given("cloudflare")).unwrap();
        assert_eq!(outcome.worker, Some((WORKER_PATH.to_string(), true)));
        let worker = p.0.join(WORKER_PATH);
        assert_eq!(fs::read_to_string(&worker).unwrap(), WORKER_SOURCE);
        let (problem, settings) = outcome.wrangler_hint.unwrap();
        assert!(problem.starts_with("no wrangler.jsonc"));
        assert!(settings.contains("run_worker_first"));
        fs::write(&worker, "// mine").unwrap();
        fs::write(p.0.join("wrangler.jsonc"), format!("{{\n{settings}\n}}\n")).unwrap();
        let again = enable_contact(&p.source(), GivenContact::default()).unwrap();
        assert_eq!(again.worker, Some((WORKER_PATH.to_string(), false)));
        assert!(again.wrangler_hint.is_none());
        assert_eq!(fs::read_to_string(&worker).unwrap(), "// mine");
    }

    #[test]
    fn disable_removes_the_form_and_says_whether_there_was_one() {
        let p = Project::new();
        assert!(!disable_contact(&p.source()).unwrap());
        enable_contact(&p.source(), given("netlify")).unwrap();
        assert!(disable_contact(&p.source()).unwrap());
        assert!(p.contact().is_none());
        assert!(!p.main_json().contains("contact"));
    }

    #[test]
    fn unknown_keys_block_the_rewrite() {
        let p = Project::new();
        fs::write(
            p.0.join("root/main.json"),
            r#"{"siteTitle":"T","jsFiles":[],"cssFiles":[],"footerContent":"<p>f</p>","contact":{"backend":"netlify","colour":"red"}}"#,
        )
        .unwrap();
        assert!(enable_contact(&p.source(), GivenContact::default()).is_err());
        assert!(disable_contact(&p.source()).is_err());
    }
}
