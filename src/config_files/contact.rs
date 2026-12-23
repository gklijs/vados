//! The `contact` setting in `main.json`: the contact form.
use serde::{Deserialize, Serialize};

/// Where a contact form sends what visitors fill in.
// See `vados.allium`'s `ContactBackend`.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Copy)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub(crate) enum ContactBackend {
    /// Netlify Forms: Netlify collects submissions and can email them.
    Netlify,
    /// A Cloudflare Worker next to the site's static files, which emails
    /// each submission; `vados init` and `vados contact enable` write it.
    Cloudflare,
    /// A form service or endpoint of your own, given as `endpoint`.
    Custom,
}

impl std::fmt::Display for ContactBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ContactBackend::Netlify => "netlify",
            ContactBackend::Cloudflare => "cloudflare",
            ContactBackend::Custom => "custom",
        })
    }
}

/// One field of a contact form. Its label comes in the site's language.
// See `vados.allium`'s `ContactField`. The serialised names are also the
// names the form posts, which the Cloudflare Worker accepts.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, Copy, Hash)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) enum ContactField {
    Name,
    FirstName,
    LastName,
    Email,
    Phone,
    Subject,
    Message,
}

impl ContactField {
    pub(crate) const DEFAULT: [ContactField; 3] = [
        ContactField::Name,
        ContactField::Email,
        ContactField::Message,
    ];

    pub(crate) fn all() -> [ContactField; 7] {
        use ContactField::*;
        [Name, FirstName, LastName, Email, Phone, Subject, Message]
    }

    /// The name the field is posted under.
    pub(crate) fn key(self) -> &'static str {
        match self {
            ContactField::Name => "name",
            ContactField::FirstName => "firstName",
            ContactField::LastName => "lastName",
            ContactField::Email => "email",
            ContactField::Phone => "phone",
            ContactField::Subject => "subject",
            ContactField::Message => "message",
        }
    }

    /// Whether the form can't be sent without it.
    pub(crate) fn required(self) -> bool {
        matches!(self, ContactField::Email | ContactField::Message)
    }

    pub(crate) fn parse(value: &str) -> Option<ContactField> {
        ContactField::all().into_iter().find(|f| f.key() == value)
    }
}

/// A contact form: where it is published and where it sends.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(deny_unknown_fields))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ContactConfig {
    /// Where submissions go: `netlify`, `cloudflare` or `custom`.
    pub(crate) backend: ContactBackend,
    /// The page that shows the form; `/contact` when absent. A page of your
    /// own there gives the title and text above the form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) page: Option<String>,
    /// The fields, in this order: `name`, `firstName`, `lastName`, `email`,
    /// `phone`, `subject`, `message`. `["name", "email", "message"]` when
    /// absent. `email` and `message` are required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) fields: Option<Vec<ContactField>>,
    /// The page visitors see after sending; vados makes it when the site has
    /// none there. `page` + `/thanks` when absent, except for `custom`,
    /// where the form service decides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) success_page: Option<String>,
    /// Whether the main menu gets an entry for the form's page. On when
    /// absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) menu: Option<bool>,
    /// `netlify` only: the form's name in Netlify's dashboard; `contact`
    /// when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    /// `custom`: the form service's full `https://` address (required).
    /// `cloudflare`: the path the Worker answers; `/api/contact` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) endpoint: Option<String>,
    /// `custom` only: the name of a hidden field that people leave empty and
    /// spam bots fill in, as your form service expects it (`_gotcha`,
    /// `_honey`, `botcheck`). No such field when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) honeypot_field: Option<String>,
    /// `custom` only: hidden fields sent with every submission, such as a
    /// redirect address or a public access key. They end up in the page's
    /// HTML, so nothing secret belongs here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) hidden_fields: Option<std::collections::BTreeMap<String, String>>,
    /// `cloudflare` only: the site key of a Cloudflare Turnstile widget,
    /// which the Worker checks with its secret key. No widget when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) turnstile_site_key: Option<String>,
}

impl ContactConfig {
    pub(crate) const DEFAULT_PAGE: &'static str = "/contact";
    pub(crate) const DEFAULT_NETLIFY_NAME: &'static str = "contact";
    pub(crate) const DEFAULT_CLOUDFLARE_ENDPOINT: &'static str = "/api/contact";

    pub(crate) fn new(backend: ContactBackend) -> ContactConfig {
        ContactConfig {
            backend,
            page: None,
            fields: None,
            success_page: None,
            menu: None,
            name: None,
            endpoint: None,
            honeypot_field: None,
            hidden_fields: None,
            turnstile_site_key: None,
        }
    }

    /// The path of the page showing the form, without a trailing slash.
    pub(crate) fn page_path(&self) -> String {
        normalize_page_path(self.page.as_deref().unwrap_or(Self::DEFAULT_PAGE))
    }

    pub(crate) fn fields(&self) -> Vec<ContactField> {
        match &self.fields {
            Some(fields) if !fields.is_empty() => fields.clone(),
            _ => ContactField::DEFAULT.to_vec(),
        }
    }

    /// Where visitors land after sending, when vados knows: `None` for
    /// `custom` without a `successPage`.
    pub(crate) fn success_path(&self) -> Option<String> {
        match (&self.success_page, self.backend) {
            (Some(page), _) => Some(normalize_page_path(page)),
            (None, ContactBackend::Custom) => None,
            (None, _) => Some(child_path(&self.page_path(), "thanks")),
        }
    }

    /// Where the Cloudflare Worker sends visitors when sending failed.
    pub(crate) fn error_path(&self) -> Option<String> {
        (self.backend == ContactBackend::Cloudflare).then(|| child_path(&self.page_path(), "error"))
    }

    pub(crate) fn shows_in_menu(&self) -> bool {
        self.menu.unwrap_or(true)
    }

    pub(crate) fn netlify_name(&self) -> &str {
        self.name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .unwrap_or(Self::DEFAULT_NETLIFY_NAME)
    }

    /// Where the form posts to, or `None` when `custom` has no endpoint.
    pub(crate) fn action(&self) -> Option<String> {
        match self.backend {
            ContactBackend::Netlify => Some(
                self.success_path()
                    .unwrap_or_else(|| child_path(&self.page_path(), "thanks")),
            ),
            ContactBackend::Cloudflare => Some(self.cloudflare_endpoint()),
            ContactBackend::Custom => self
                .endpoint
                .as_deref()
                .map(str::trim)
                .filter(|e| !e.is_empty())
                .map(String::from),
        }
    }

    pub(crate) fn cloudflare_endpoint(&self) -> String {
        self.endpoint
            .as_deref()
            .map(str::trim)
            .filter(|e| !e.is_empty())
            .unwrap_or(Self::DEFAULT_CLOUDFLARE_ENDPOINT)
            .to_string()
    }

    /// The honeypot field's name: Netlify's and the Worker's own, or the
    /// one `custom` names.
    pub(crate) fn honeypot(&self) -> Option<&str> {
        match self.backend {
            ContactBackend::Netlify | ContactBackend::Cloudflare => Some(HONEYPOT_FIELD),
            ContactBackend::Custom => self
                .honeypot_field
                .as_deref()
                .map(str::trim)
                .filter(|h| !h.is_empty()),
        }
    }

    pub(crate) fn turnstile_site_key(&self) -> Option<&str> {
        (self.backend == ContactBackend::Cloudflare)
            .then_some(self.turnstile_site_key.as_deref())
            .flatten()
            .map(str::trim)
            .filter(|k| !k.is_empty())
    }
}

/// The honeypot field Netlify is told about and the Worker checks.
pub(crate) const HONEYPOT_FIELD: &str = "bot-field";

/// A site path as vados keys pages: a leading `/`, no trailing one.
fn normalize_page_path(path: &str) -> String {
    let trimmed = path.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        String::from("/")
    } else if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        format!("/{trimmed}")
    }
}

fn child_path(parent: &str, child: &str) -> String {
    if parent == "/" {
        format!("/{child}")
    } else {
        format!("{parent}/{child}")
    }
}
