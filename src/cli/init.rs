use super::prompt::{prompt_favicon, prompt_optional, prompt_optional_site_url, prompt_required};
use std::path::Path;
use std::process::ExitCode;
use vados::init::{
    self, Hosting, InitContact, ProjectBasics, RecognizedSocialProvider, SocialHandle,
};

pub fn run_init() -> ExitCode {
    let dir = Path::new(".");

    // Every artifact `init` would create is checked in one pass before the
    // maintainer is asked anything; see vados.allium's
    // `DetectScaffoldConflicts`.
    let conflicts = init::detect_conflicts(dir);
    if !conflicts.is_empty() {
        println!(
            "init found {} existing path(s) it would need to create:\n",
            conflicts.len()
        );
        for conflict in &conflicts {
            println!("  {:<45} {}", conflict.kind, conflict.path);
        }
        println!("\nMove or remove them, then run `vados init` again.");
        return ExitCode::FAILURE;
    }

    // The wizard reads answers interactively; without a real terminal on
    // both ends a prompt can never be answered, so fail fast with a clear
    // message instead of leaving a `Site title` prompt blocked forever.
    if !dialoguer::console::user_attended() {
        eprintln!("init needs an interactive terminal to ask its questions; none was found.");
        return ExitCode::FAILURE;
    }

    println!("Scaffolding a new vados project in the current directory.\n");

    let site_title = prompt_required("Site title");
    let home_intro = prompt_optional(&format!(
        "Home page intro [default: \"Welcome to {}.\"]",
        site_title
    ));
    let primary_color = prompt_optional("Primary color [default: #00d1b2, Bulma's own]");
    let footer_text = prompt_optional("Footer text [default: \"Built with vados.\"]");
    let language = prompt_optional("Site language, as a BCP 47 tag [default: \"en\"]");
    let favicon = prompt_favicon();
    let site_url = prompt_optional_site_url();

    println!("\nSocial links -- leave any of these blank to skip it.");
    let mut socials: Vec<SocialHandle> = Vec::new();
    for provider in RecognizedSocialProvider::all() {
        let input = match provider {
            RecognizedSocialProvider::Discord
            | RecognizedSocialProvider::StackOverflow
            | RecognizedSocialProvider::Spotify => "user ID",
            RecognizedSocialProvider::WhatsApp => "phone number (international digits only)",
            RecognizedSocialProvider::Signal => "share-link token (after #eu/)",
            RecognizedSocialProvider::Email => "address",
            _ => "handle (without a leading @)",
        };
        if let Some(handle) = prompt_optional(&format!("{} {input}", provider.label())) {
            socials.push(SocialHandle { provider, handle });
        }
    }

    println!();
    let hosting = prompt_hosting();
    let contact = prompt_contact(hosting, site_url.as_deref());

    let basics = ProjectBasics {
        site_title,
        home_intro,
        primary_color,
        footer_text,
        language,
        favicon,
        site_url,
        socials,
        hosting,
        contact,
    };

    match init::scaffold(dir, basics) {
        Ok(outcome) => {
            println!("\nScaffolded a new vados project:\n");
            println!("  site title:    {}", outcome.site_title);
            println!("  home intro:    {}", outcome.home_intro);
            println!("  primary color: {}", outcome.primary_color);
            println!("  footer text:   {}", outcome.footer_text);
            println!("  language:      {}", outcome.language);
            println!(
                "  favicon:       {}",
                outcome.favicon.as_deref().unwrap_or("none")
            );
            println!(
                "  site URL:      {}",
                outcome.site_url.as_deref().unwrap_or("none yet")
            );
            println!("  hosting:       {}", outcome.hosting);
            println!(
                "  contact form:  {}",
                outcome.contact_page.as_deref().unwrap_or("none")
            );
            if outcome.socials.is_empty() {
                println!("  socials:       none");
            } else {
                println!("  socials:");
                for social in &outcome.socials {
                    println!("    {}: {}", social.provider.label(), social.handle);
                }
            }
            println!(
                "  git repo:      {}",
                if outcome.repository_initialized {
                    "initialized"
                } else {
                    "already present"
                }
            );
            println!(
                "  .gitignore:    {}",
                if outcome.gitignore_created {
                    "created"
                } else {
                    "merged into the existing one"
                }
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("init failed while writing the project: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Asks where the site will be hosted; Netlify when left blank.
fn prompt_hosting() -> Hosting {
    loop {
        let answer =
            prompt_optional("Hosting: netlify, cloudflare or elsewhere [default: netlify]");
        match answer.as_deref().map(str::to_ascii_lowercase).as_deref() {
            None | Some("netlify") => return Hosting::Netlify,
            Some("cloudflare") => return Hosting::Cloudflare,
            Some("elsewhere") | Some("other") => return Hosting::Elsewhere,
            Some(_) => println!("  Answer netlify, cloudflare or elsewhere."),
        }
    }
}

fn prompt_yes_no(prompt: &str) -> bool {
    loop {
        match prompt_optional(prompt)
            .map(|a| a.to_ascii_lowercase())
            .as_deref()
        {
            None | Some("n") | Some("no") => return false,
            Some("y") | Some("yes") => return true,
            Some(_) => println!("  Answer y or n."),
        }
    }
}

/// Asks whether to add a contact form and what its backend needs.
fn prompt_contact(hosting: Hosting, site_url: Option<&str>) -> Option<InitContact> {
    if !prompt_yes_no("Add a contact form? [y/N]") {
        return None;
    }
    match hosting {
        Hosting::Netlify => Some(InitContact::default()),
        Hosting::Cloudflare => {
            let to =
                prompt_required("Address messages go to (verify it in Cloudflare Email Routing)");
            let domain = site_url
                .and_then(|u| u.split("://").nth(1))
                .map(|rest| rest.split(['/', ':']).next().unwrap_or(rest))
                .map(|host| host.trim_start_matches("www.").to_string());
            let from = match &domain {
                Some(domain) => prompt_optional(&format!(
                    "Address on your domain they are sent from [default: contact@{domain}]"
                ))
                .unwrap_or_else(|| format!("contact@{domain}")),
                None => prompt_required("Address on your domain they are sent from"),
            };
            let turnstile_site_key =
                prompt_optional("Turnstile site key [leave blank to add later]");
            Some(InitContact {
                to: Some(to),
                from: Some(from),
                turnstile_site_key,
                ..InitContact::default()
            })
        }
        Hosting::Elsewhere => loop {
            let endpoint =
                prompt_required("The form service's address, e.g. https://formspree.io/f/...");
            if endpoint.starts_with("https://") {
                break Some(InitContact {
                    endpoint: Some(endpoint),
                    ..InitContact::default()
                });
            }
            println!("  That isn't an https:// address; try again.");
        },
    }
}
