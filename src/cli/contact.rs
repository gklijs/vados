use super::prompt::report_change;
use clap::Subcommand;
use std::process::ExitCode;
use vados::authoring::contact::{self, GivenContact};

// Parsed once per run, so the size of `Enable` doesn't matter.
#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
pub enum ContactCommand {
    /// Publishes a contact form, at `/contact` with an entry in the main menu
    /// unless told otherwise. Run again to change it: settings not given
    /// stay as they are. For Cloudflare it also writes the Worker that
    /// receives the form, unless one is there.
    Enable {
        #[arg(long)]
        source: String,
        /// Where submissions go: netlify, cloudflare or custom. Needed the
        /// first time.
        #[arg(long)]
        backend: Option<String>,
        /// The page showing the form; /contact when not given.
        #[arg(long)]
        page: Option<String>,
        /// A field, in order; give it once per field: name, firstName,
        /// lastName, email, phone, subject, message. name, email and message
        /// when not given.
        #[arg(long = "field")]
        fields: Vec<String>,
        /// The page visitors see after sending.
        #[arg(long = "success-page")]
        success_page: Option<String>,
        /// Leave the form's page out of the main menu.
        #[arg(long = "no-menu")]
        no_menu: bool,
        /// netlify: the form's name in Netlify's dashboard.
        #[arg(long)]
        name: Option<String>,
        /// custom: the form service's https:// address. cloudflare: the path
        /// the Worker answers, /api/contact when not given.
        #[arg(long)]
        endpoint: Option<String>,
        /// custom: the hidden spam-trap field your form service expects.
        #[arg(long = "honeypot-field")]
        honeypot_field: Option<String>,
        /// custom: a hidden field as name=value, such as
        /// _next=https://example.com/contact/thanks; give it once per field.
        #[arg(long = "hidden-field")]
        hidden_fields: Vec<String>,
        /// cloudflare: the site key of your Turnstile widget.
        #[arg(long = "turnstile-site-key")]
        turnstile_site_key: Option<String>,
    },
    /// Removes the contact form. A Cloudflare Worker is left where it is.
    Disable {
        #[arg(long)]
        source: String,
    },
}

pub fn run(command: ContactCommand) -> ExitCode {
    match command {
        ContactCommand::Enable {
            source,
            backend,
            page,
            fields,
            success_page,
            no_menu,
            name,
            endpoint,
            honeypot_field,
            hidden_fields,
            turnstile_site_key,
        } => {
            let given = GivenContact {
                backend,
                page,
                fields,
                success_page,
                no_menu,
                name,
                endpoint,
                honeypot_field,
                hidden_fields,
                turnstile_site_key,
            };
            report_change(contact::enable_contact(&source, given).map(|outcome| {
                let mut message = format!(
                    "The site now publishes a contact form at {}, sending to {}.",
                    outcome.page, outcome.backend
                );
                if let Some((path, written)) = outcome.worker {
                    message.push_str(&if written {
                        format!("\nWrote the Worker that receives it to {path}.")
                    } else {
                        format!("\n{path} already exists, so it was left as it is.")
                    });
                }
                if let Some((problem, settings)) = outcome.wrangler_hint {
                    message.push_str(&format!(
                        "\n\nThe Wrangler configuration isn't ready yet: {problem}.\n\
                         Add these settings to wrangler.jsonc, with your own addresses:\n\n{settings}\n\n\
                         Then set the Turnstile secret, if you use Turnstile:\n  npx wrangler secret put TURNSTILE_SECRET_KEY"
                    ));
                }
                message
            }))
        }
        ContactCommand::Disable { source } => {
            report_change(contact::disable_contact(&source).map(|removed| {
                String::from(if removed {
                    "The site no longer publishes a contact form."
                } else {
                    "The site had no contact form."
                })
            }))
        }
    }
}
