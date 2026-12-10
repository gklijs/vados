//! The `init` command: scaffolds a fresh, deployable vados project into the
//! maintainer's current directory. Unlike `generate`/`check`, which read an
//! existing source and image tree, `init` creates one; see vados.allium's
//! `InitializationRun`.
//!
//! This module holds everything testable without a terminal: conflict
//! detection and the actual scaffolding. The interactive prompt sequence
//! that gathers `ProjectBasics` lives in `src/cli/init.rs`, the same way the
//! spec excludes the prompt sequence itself from the domain while keeping
//! the bundle of basics gathered as a first-class type here.

use crate::config_files::{favicon_media_type, schema_url, ContactBackend, ContactConfig};
use crate::content::escape_html;
use crate::files::GITKEEP;
use crate::json_files::write_json_pretty;
// Re-exported so callers outside this crate (the CLI in `src/cli/`) can name
// the provider type through `vados::init` without reaching into the
// otherwise-private `structure` module.
pub use crate::structure::RecognizedSocialProvider;
use serde::Serialize;
use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where `init` puts the source tree, the image tree and, per
/// `netlify.toml`, where a build publishes to. Named once here so the
/// scaffolded files and the conflict check always agree.
pub const SOURCE_DIR: &str = "root";
pub const IMAGE_DIR: &str = "imgroot";
pub const DESTINATION_DIR: &str = "public";
/// The static directory, relative to the source root as main.json's
/// `staticDir` is.
const STATIC_DIR: &str = "static";

const DEFAULT_PRIMARY_COLOR: &str = "#00d1b2";
const DEFAULT_FOOTER_TEXT: &str = "Built with vados.";
const DEFAULT_LANGUAGE: &str = "en";

fn default_home_intro_for(site_title: &str) -> String {
    format!("Welcome to {}.", site_title)
}

/// What `init` would create in the maintainer's current directory. Named so
/// a conflict can say which artifact is in the way, not just that something
/// is; see vados.allium's `ScaffoldArtifactKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaffoldArtifactKind {
    SiteConfig,
    MenuConfig,
    HomePage,
    ImageTree,
    StylesheetEntry,
    PackageManifest,
    NetlifyConfig,
    Readme,
    StaticDir,
    WranglerConfig,
    ContactWorker,
}

impl ScaffoldArtifactKind {
    /// Everything `init` might create. Checked before anything is asked, so
    /// the hosting-specific files are checked whichever host is chosen.
    pub fn all() -> [ScaffoldArtifactKind; 11] {
        use ScaffoldArtifactKind::*;
        [
            SiteConfig,
            MenuConfig,
            HomePage,
            ImageTree,
            StylesheetEntry,
            PackageManifest,
            NetlifyConfig,
            Readme,
            StaticDir,
            WranglerConfig,
            ContactWorker,
        ]
    }

    /// Where this artifact lives, relative to the maintainer's current
    /// directory.
    fn relative_path(self) -> String {
        match self {
            ScaffoldArtifactKind::SiteConfig => format!("{SOURCE_DIR}/main.json"),
            ScaffoldArtifactKind::MenuConfig => format!("{SOURCE_DIR}/menu.json"),
            ScaffoldArtifactKind::HomePage => format!("{SOURCE_DIR}/page.json"),
            ScaffoldArtifactKind::ImageTree => IMAGE_DIR.to_string(),
            ScaffoldArtifactKind::StylesheetEntry => String::from("sass/main.scss"),
            ScaffoldArtifactKind::PackageManifest => String::from("package.json"),
            ScaffoldArtifactKind::NetlifyConfig => String::from("netlify.toml"),
            ScaffoldArtifactKind::Readme => String::from("README.md"),
            ScaffoldArtifactKind::StaticDir => format!("{SOURCE_DIR}/{STATIC_DIR}"),
            ScaffoldArtifactKind::WranglerConfig => String::from("wrangler.jsonc"),
            ScaffoldArtifactKind::ContactWorker => crate::contact::WORKER_PATH.to_string(),
        }
    }
}

impl fmt::Display for ScaffoldArtifactKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ScaffoldArtifactKind::SiteConfig => "site configuration (main.json)",
            ScaffoldArtifactKind::MenuConfig => "menu configuration (menu.json)",
            ScaffoldArtifactKind::HomePage => "home page (page.json)",
            ScaffoldArtifactKind::ImageTree => "image tree root directory",
            ScaffoldArtifactKind::StylesheetEntry => "Sass stylesheet entry",
            ScaffoldArtifactKind::PackageManifest => "package manifest (package.json)",
            ScaffoldArtifactKind::NetlifyConfig => "Netlify build configuration (netlify.toml)",
            ScaffoldArtifactKind::Readme => "README",
            ScaffoldArtifactKind::StaticDir => "static directory",
            ScaffoldArtifactKind::WranglerConfig => "Cloudflare configuration (wrangler.jsonc)",
            ScaffoldArtifactKind::ContactWorker => "contact form Worker",
        })
    }
}

/// An artifact `init` would create whose path was already occupied.
/// Recorded rather than raised, so every occupied path is found in one pass
/// instead of stopping at the first; see vados.allium's `ScaffoldConflict`.
#[derive(Debug)]
pub struct ScaffoldConflict {
    pub kind: ScaffoldArtifactKind,
    pub path: String,
}

/// Checks every artifact `init` would create in one pass, before the
/// maintainer is asked anything. See vados.allium's `DetectScaffoldConflicts`.
pub fn detect_conflicts(dir: &Path) -> Vec<ScaffoldConflict> {
    ScaffoldArtifactKind::all()
        .into_iter()
        .filter_map(|kind| {
            let path = kind.relative_path();
            dir.join(&path)
                .exists()
                .then_some(ScaffoldConflict { kind, path })
        })
        .collect()
}

/// One social handle the maintainer gave `init` for a recognised provider.
/// See vados.allium's `SocialHandle` value type.
#[derive(Debug, Clone)]
pub struct SocialHandle {
    pub provider: RecognizedSocialProvider,
    pub handle: String,
}

/// Where the site will be hosted, which decides the deployment files `init`
/// writes and, with a contact form, where the form sends. See
/// vados.allium's `Hosting`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hosting {
    /// `netlify.toml`, and Netlify Forms for a contact form.
    #[default]
    Netlify,
    /// `wrangler.jsonc` for a Worker serving the site, and the contact
    /// form's Worker.
    Cloudflare,
    /// No deployment files; a contact form posts to a form service.
    Elsewhere,
}

impl fmt::Display for Hosting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Hosting::Netlify => "Netlify",
            Hosting::Cloudflare => "Cloudflare",
            Hosting::Elsewhere => "elsewhere",
        })
    }
}

/// A contact form asked for during `init`. Its backend follows the
/// hosting; these are what that backend needs.
#[derive(Debug, Clone, Default)]
pub struct InitContact {
    /// Elsewhere: the form service's `https://` address.
    pub endpoint: Option<String>,
    /// Cloudflare: where messages go, a verified destination address in
    /// Email Routing.
    pub to: Option<String>,
    /// Cloudflare: the address on the site's own domain they are sent from.
    pub from: Option<String>,
    /// Cloudflare: the Turnstile widget's site key, when there is one yet.
    pub turnstile_site_key: Option<String>,
}

/// The bundle of basics gathered by `InitBasics`, all at once -- mirroring
/// how `SiteConfigurationDeclared` already bundles main.json's fields.
/// `site_title` is the one basic with no default; the rest are `None` when
/// the maintainer accepted the default rather than typing one.
#[derive(Debug, Clone)]
pub struct ProjectBasics {
    pub site_title: String,
    pub home_intro: Option<String>,
    pub primary_color: Option<String>,
    pub footer_text: Option<String>,
    /// The site's content language, as an IETF BCP 47 tag. See
    /// vados.allium's `SiteLanguageIsDeclared`.
    pub language: Option<String>,
    /// A favicon to copy into the source root, already accepted by
    /// `check_favicon`. Unlike the other basics there's no default: `None`
    /// means the maintainer skipped it and the site has no icon.
    pub favicon: Option<PathBuf>,
    /// Where the site will be published, already accepted by `is_site_url`.
    /// No default: `None` means the maintainer will set it later, e.g. with
    /// `page enable-feed`.
    pub site_url: Option<String>,
    pub socials: Vec<SocialHandle>,
    pub hosting: Hosting,
    /// A contact form, when the maintainer asked for one.
    pub contact: Option<InitContact>,
}

/// Why a favicon given to `init` can't be used. See vados.allium's
/// `InitFaviconIsUsable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaviconProblem {
    NotAFile,
    UnsupportedType,
}

impl fmt::Display for FaviconProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            FaviconProblem::NotAFile => "no file exists at that path",
            FaviconProblem::UnsupportedType => "a favicon must be an SVG, PNG or ICO file",
        })
    }
}

/// Whether `path` can be scaffolded as the site's favicon: an existing file
/// of a kind browsers show as a tab icon. Checked as the maintainer gives it,
/// so a typo is asked about again rather than failing the whole scaffold.
pub fn check_favicon(path: &Path) -> Result<(), FaviconProblem> {
    if !path.is_file() {
        return Err(FaviconProblem::NotAFile);
    }
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    match favicon_media_type(file_name) {
        Some(_) => Ok(()),
        None => Err(FaviconProblem::UnsupportedType),
    }
}

/// What `init` created, once it has. See vados.allium's `InitOutcome`
/// surface.
#[derive(Debug)]
pub struct InitOutcome {
    pub site_title: String,
    pub home_intro: String,
    pub primary_color: String,
    pub footer_text: String,
    pub language: String,
    /// The favicon's file name in the source root, when one was given.
    pub favicon: Option<String>,
    pub site_url: Option<String>,
    pub socials: Vec<SocialHandle>,
    pub hosting: Hosting,
    /// Where the contact form is, when there is one.
    pub contact_page: Option<String>,
    pub repository_initialized: bool,
    pub gitignore_created: bool,
}

/// Scaffolds a fresh vados project into `dir`. Callers are expected to have
/// already run `detect_conflicts` and found it empty -- exactly like
/// `ScaffoldProject`'s `requires: run.status = init_requested`, reachable
/// only once `DetectScaffoldConflicts` found nothing occupied.
pub fn scaffold(dir: &Path, basics: ProjectBasics) -> io::Result<InitOutcome> {
    // Refused before anything is written.
    let contact = basics
        .contact
        .as_ref()
        .map(|c| contact_config(basics.hosting, c))
        .transpose()?;
    let home_intro = basics
        .home_intro
        .clone()
        .unwrap_or_else(|| default_home_intro_for(&basics.site_title));
    let primary_color = basics
        .primary_color
        .clone()
        .unwrap_or_else(|| DEFAULT_PRIMARY_COLOR.to_string());
    let footer_text = basics
        .footer_text
        .clone()
        .unwrap_or_else(|| DEFAULT_FOOTER_TEXT.to_string());
    let language = basics
        .language
        .clone()
        .unwrap_or_else(|| DEFAULT_LANGUAGE.to_string());

    // Copied under its own file name, which can't collide with anything else
    // scaffolded there: check_favicon only accepts .svg, .png and .ico.
    let favicon = match &basics.favicon {
        None => None,
        Some(path) => {
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| io::Error::other("favicon path has no file name"))?
                .to_string();
            fs::create_dir_all(dir.join(SOURCE_DIR))?;
            fs::copy(path, dir.join(SOURCE_DIR).join(&file_name))?;
            Some(file_name)
        }
    };

    write_site_config(
        dir,
        &basics.site_title,
        &footer_text,
        &language,
        favicon.as_deref(),
        basics.site_url.as_deref(),
        contact.as_ref(),
    )?;
    write_menu_config(dir, &basics.socials)?;
    write_home_page(dir, &basics.site_title, &home_intro)?;
    fs::create_dir_all(dir.join(IMAGE_DIR))?;
    write_stylesheet_entry(dir, &primary_color)?;
    write_package_manifest(dir, &basics.site_title)?;
    match basics.hosting {
        Hosting::Netlify => write_netlify_config(dir)?,
        Hosting::Cloudflare => {
            let worker = contact.as_ref().zip(basics.contact.as_ref());
            write_wrangler_config(dir, &basics.site_title, worker)?;
            if worker.is_some() {
                let path = dir.join(crate::contact::WORKER_PATH);
                fs::create_dir_all(path.parent().expect("the Worker path has a directory"))?;
                fs::write(path, crate::contact::WORKER_SOURCE)?;
            }
        }
        Hosting::Elsewhere => {}
    }
    write_readme(dir, &basics.site_title, basics.hosting, contact.as_ref())?;
    // Holds only a .gitkeep, so git keeps it and generate and check find it
    // on a fresh clone; no robots.txt, since the generated one keeps up with
    // siteUrl.
    let static_dir = dir.join(SOURCE_DIR).join(STATIC_DIR);
    fs::create_dir_all(&static_dir)?;
    fs::write(static_dir.join(GITKEEP), "")?;

    let repository_initialized = initialize_repository(dir);
    let gitignore_created = write_or_merge_gitignore(dir)?;

    Ok(InitOutcome {
        site_title: basics.site_title,
        home_intro,
        primary_color,
        footer_text,
        language,
        favicon,
        site_url: basics.site_url,
        socials: basics.socials,
        hosting: basics.hosting,
        contact_page: contact.as_ref().map(ContactConfig::page_path),
        repository_initialized,
        gitignore_created,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MainJson {
    /// Points editors to the file's JSON Schema.
    #[serde(rename = "$schema")]
    schema: String,
    site_title: String,
    js_files: Vec<String>,
    include_default_js: Option<bool>,
    css_files: Vec<String>,
    include_default_css: Option<bool>,
    background_class: Option<String>,
    navbar_color: Option<String>,
    language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    favicon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    site_url: Option<String>,
    static_dir: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    contact: Option<ContactConfig>,
    footer_content: String,
}

fn invalid(problem: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, problem.into())
}

/// main.json's contact form for what `init` was told.
fn contact_config(hosting: Hosting, given: &InitContact) -> io::Result<ContactConfig> {
    let trimmed = |v: &Option<String>| {
        v.as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(String::from)
    };
    match hosting {
        Hosting::Netlify => Ok(ContactConfig::new(ContactBackend::Netlify)),
        Hosting::Cloudflare => {
            if trimmed(&given.to).is_none() || trimmed(&given.from).is_none() {
                return Err(invalid(
                    "a Cloudflare contact form needs the address messages go to and the one they come from",
                ));
            }
            let mut config = ContactConfig::new(ContactBackend::Cloudflare);
            config.turnstile_site_key = trimmed(&given.turnstile_site_key);
            Ok(config)
        }
        Hosting::Elsewhere => match trimmed(&given.endpoint) {
            Some(endpoint) if crate::contact::is_https_endpoint(&endpoint) => {
                let mut config = ContactConfig::new(ContactBackend::Custom);
                config.endpoint = Some(endpoint);
                Ok(config)
            }
            _ => Err(invalid(
                "a contact form hosted elsewhere needs the form service's https:// address",
            )),
        },
    }
}

fn write_site_config(
    dir: &Path,
    site_title: &str,
    footer_text: &str,
    language: &str,
    favicon: Option<&str>,
    site_url: Option<&str>,
    contact: Option<&ContactConfig>,
) -> io::Result<()> {
    // Bulma is compiled locally instead of taken from the default CDN link,
    // so `$primary` can be overridden. Icons are inlined, so need no
    // stylesheet.
    let json = MainJson {
        schema: schema_url("main.json"),
        site_title: site_title.to_string(),
        js_files: vec![],
        include_default_js: None,
        css_files: vec![String::from("/css/main.min.css")],
        include_default_css: Some(false),
        background_class: None,
        navbar_color: None,
        language: Some(language.to_string()),
        favicon: favicon.map(String::from),
        site_url: site_url.map(String::from),
        static_dir: STATIC_DIR.to_string(),
        contact: contact.cloned(),
        footer_content: format!("<p>{}</p>", escape_html(footer_text)),
    };
    write_json_pretty(dir.join(SOURCE_DIR).join("main.json"), &json)
}

#[derive(Serialize)]
struct SocialEntryJson {
    url: String,
    icon: Option<String>,
    color: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MenuJson {
    /// Points editors to the file's JSON Schema.
    #[serde(rename = "$schema")]
    schema: String,
    main_menu: Vec<serde_json::Value>,
    socials: Vec<SocialEntryJson>,
}

fn write_menu_config(dir: &Path, socials: &[SocialHandle]) -> io::Result<()> {
    // No main-menu entries: the maintainer adds those by hand once there are
    // pages to link to. Every social handle is for a recognised provider, so
    // its icon and color are left for `generate`/`check` to fill in
    // canonically rather than repeated here.
    let socials_json = socials
        .iter()
        .map(|s| SocialEntryJson {
            url: s.provider.profile_url(s.handle.trim()),
            icon: None,
            color: None,
        })
        .collect();
    let json = MenuJson {
        schema: schema_url("menu.json"),
        main_menu: vec![],
        socials: socials_json,
    };
    write_json_pretty(dir.join(SOURCE_DIR).join("menu.json"), &json)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HomePageJson {
    /// Points editors to the file's JSON Schema.
    #[serde(rename = "$schema")]
    schema: String,
    title: String,
    sub_title: Option<String>,
    image: Option<String>,
    icon: Option<String>,
    summary: Option<String>,
    content: String,
    order: Option<u32>,
    left_notifications: Option<Vec<serde_json::Value>>,
    right_notifications: Option<Vec<serde_json::Value>>,
}

fn write_home_page(dir: &Path, site_title: &str, home_intro: &str) -> io::Result<()> {
    let json = HomePageJson {
        schema: schema_url("page.json"),
        title: site_title.to_string(),
        sub_title: None,
        image: None,
        icon: None,
        summary: None,
        content: format!("<p>{}</p>", escape_html(home_intro)),
        order: None,
        left_notifications: None,
        right_notifications: None,
    };
    write_json_pretty(dir.join(SOURCE_DIR).join("page.json"), &json)
}

fn write_stylesheet_entry(dir: &Path, primary_color: &str) -> io::Result<()> {
    let contents = format!(
        "// Generated by `vados init`.\n\
         // Bulma's Sass variables are set as it is loaded; see\n\
         // https://bulma.io/documentation/customize/with-sass/\n\
         @use \"bulma/sass\" with (\n\
         \x20\x20$primary: {primary_color}\n\
         );\n"
    );
    let path = dir.join("sass").join("main.scss");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, contents)
}

/// Turns a site title into a lowercase, hyphenated `package.json` name.
fn slugify(title: &str) -> String {
    let mut out = String::new();
    for c in title.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        String::from("vados-site")
    } else {
        out
    }
}

fn write_package_manifest(dir: &Path, site_title: &str) -> io::Result<()> {
    let name = slugify(site_title);
    let contents = format!(
        "{{\n\
         \x20\x20\"name\": \"{name}\",\n\
         \x20\x20\"private\": true,\n\
         \x20\x20\"version\": \"1.0.0\",\n\
         \x20\x20\"scripts\": {{\n\
         \x20\x20\x20\x20\"build\": \"sass --load-path=node_modules --quiet-deps sass/main.scss:{DESTINATION_DIR}/css/main.min.css --style=compressed --no-source-map\"\n\
         \x20\x20}},\n\
         \x20\x20\"dependencies\": {{\n\
         \x20\x20\x20\x20\"bulma\": \"^1.0.4\"\n\
         \x20\x20}},\n\
         \x20\x20\"devDependencies\": {{\n\
         \x20\x20\x20\x20\"sass\": \"^1.109.0\"\n\
         \x20\x20}}\n\
         }}\n"
    );
    fs::write(dir.join("package.json"), contents)
}

fn write_netlify_config(dir: &Path) -> io::Result<()> {
    fs::write(dir.join("netlify.toml"), netlify_config_contents())
}

/// The release archive a Netlify build downloads. Netlify's build image is
/// x86_64 Linux; the static musl build runs there whatever its C library.
const NETLIFY_TARGET: &str = "x86_64-unknown-linux-musl";

/// The Netlify build configuration: downloads the release binary of the
/// version that scaffolded the site, checks it against the release's
/// checksum, then builds the stylesheet and generates. The version is pinned
/// in `[build.environment]`, so a release can't break a deploy and upgrading
/// is a one-line change; see vados.allium's `InstallsTheScaffoldingVersion`.
/// The binary goes to the build's home directory, outside the repository.
fn netlify_config_contents() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let repository = env!("CARGO_PKG_REPOSITORY");
    // TOML's line-ending backslash joins the command into one shell line.
    format!(
        r#"[build]
  publish = "{DESTINATION_DIR}"
  command = """\
    archive="vados-$VADOS_VERSION-{NETLIFY_TARGET}.tar.gz" \
    && release="{repository}/releases/download/v$VADOS_VERSION" \
    && mkdir -p "$HOME/vados" \
    && (cd "$HOME/vados" \
      && curl --proto '=https' --tlsv1.2 -sSfL -O "$release/$archive" -O "$release/$archive.sha256" \
      && sha256sum -c "$archive.sha256" \
      && tar -xzf "$archive") \
    && npm install && npm run build \
    && "$HOME/vados/vados-$VADOS_VERSION-{NETLIFY_TARGET}/vados" generate --source {SOURCE_DIR} --img-source {IMAGE_DIR} --destination {DESTINATION_DIR} --check-links\
    """

[build.environment]
  # The vados release this site builds with. Change it to upgrade.
  VADOS_VERSION = "{version}"
"#
    )
}

/// The Cloudflare configuration: a Worker serving the generated site, plus,
/// with a contact form, the Worker receiving it and its bindings.
fn wrangler_config_contents(
    site_title: &str,
    compatibility_date: &str,
    contact: Option<(&ContactConfig, &InitContact)>,
) -> String {
    let name = slugify(site_title);
    let directory = format!("./{DESTINATION_DIR}");
    let settings = match contact {
        Some((config, given)) => crate::contact::wrangler_settings(
            config,
            &directory,
            given.to.as_deref().unwrap_or_default().trim(),
            given.from.as_deref().unwrap_or_default().trim(),
        ),
        None => format!("  \"assets\": {{ \"directory\": \"{directory}\" }}"),
    };
    format!(
        "// Generated by `vados init`: `npx wrangler deploy` uploads {DESTINATION_DIR}/ as a\n\
         // Worker that serves the site. See README.md.\n\
         {{\n\
         \x20\x20\"name\": \"{name}\",\n\
         \x20\x20\"compatibility_date\": \"{compatibility_date}\",\n\
         {settings}\n\
         }}\n"
    )
}

fn write_wrangler_config(
    dir: &Path,
    site_title: &str,
    contact: Option<(&ContactConfig, &InitContact)>,
) -> io::Result<()> {
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .date()
        .to_string();
    fs::write(
        dir.join("wrangler.jsonc"),
        wrangler_config_contents(site_title, &today, contact),
    )
}

/// The README's deployment section for the chosen host and contact form.
fn deployment_section(hosting: Hosting, contact: Option<&ContactConfig>) -> String {
    let local_build = format!(
        "```\n\
         npm install\n\
         npm run build\n\
         vados generate --source {SOURCE_DIR} --img-source {IMAGE_DIR} --destination {DESTINATION_DIR} --check-links\n\
         ```\n"
    );
    let mut text = String::from(
        "## Deployment\n\n\
         The generated site in `public/` is plain files, so any static host can serve it.\n\n",
    );
    match hosting {
        Hosting::Netlify => text.push_str(
            "**Netlify:** connect the repository, and `netlify.toml` downloads `vados`, checks it against the release's checksum, and runs the Sass build and `generate`. It uses the vados version set as `VADOS_VERSION` in `netlify.toml`, the one that created this site; change it there to upgrade.\n",
        ),
        Hosting::Cloudflare => text.push_str(&format!(
            "**Cloudflare:** build locally or in CI, then deploy with Wrangler. `wrangler.jsonc` uploads `{DESTINATION_DIR}/` as a Worker that serves the site.\n\n\
             {local_build}\n\
             ```\n\
             npx wrangler login\n\
             npx wrangler deploy\n\
             ```\n\n\
             The first deploy creates the Worker. Then add your domain under the Worker's Settings, Domains & Routes, as a custom domain.\n"
        )),
        Hosting::Elsewhere => text.push_str(&format!(
            "Build it, then upload `{DESTINATION_DIR}/` to your host:\n\n{local_build}"
        )),
    }
    if let Some(contact) = contact {
        let page = contact.page_path();
        text.push_str(&format!("\n## Contact form\n\nThe contact form is at `{page}`, set up in `main.json`'s `contact`. "));
        text.push_str(match contact.backend {
            ContactBackend::Netlify => "Netlify Forms receives it. In Netlify's dashboard, turn on form detection under the project's Forms settings, then deploy again; set up email notifications for the `contact` form there as well. Netlify finds the form in the generated HTML, so there's nothing else to install.\n",
            ContactBackend::Cloudflare => "`worker/contact.js` receives it and emails each message; `wrangler.jsonc` routes the form to it. Before the first deploy:\n\n\
                1. Turn on Email Routing for your domain in the Cloudflare dashboard and verify the address messages go to (`CONTACT_TO` and `destination_address` in `wrangler.jsonc`). `CONTACT_FROM` must be an address on that domain.\n\
                2. Sending to a verified address of your own is free on every Workers plan, including the free one. The Workers Paid plan (from $5 a month, checked in December 2026) is only needed to send to other addresses.\n\
                3. Make a Turnstile widget for your domain in the dashboard. Put its site key in `main.json` as `contact.turnstileSiteKey`, and its secret key in the Worker with `npx wrangler secret put TURNSTILE_SECRET_KEY`. Without them the form relies on its honeypot and rate limit alone.\n\
                4. The rate limit's `namespace_id` in `wrangler.jsonc` must be unique within your Cloudflare account.\n\n\
                `worker/contact.js` is yours: vados doesn't change it again.\n",
            ContactBackend::Custom => "It posts to the form service in `contact.endpoint`; where visitors land afterwards is set there, or with a redirect in `contact.hiddenFields`.\n",
        });
    }
    text
}

fn write_readme(
    dir: &Path,
    site_title: &str,
    hosting: Hosting,
    contact: Option<&ContactConfig>,
) -> io::Result<()> {
    let deployment = deployment_section(hosting, contact);
    let contents = format!(
        "# {site_title}\n\
         \n\
         A static site built with [vados](https://github.com/gklijs/vados), scaffolded by `vados init`.\n\
         \n\
         ## Content\n\
         \n\
         - `{SOURCE_DIR}/` -- the source tree: `main.json`, `menu.json`, and one `page.json` per page directory.\n\
         - `{IMAGE_DIR}/` -- the image tree: one `images.json` per directory of images to publish.\n\
         - `{SOURCE_DIR}/{STATIC_DIR}/` -- files published as they are, at the same path under the site root: your own `robots.txt` (replacing the generated one), verification files, `.well-known/`, downloads.\n\
         - `sass/main.scss` -- loads Bulma with its `$primary` overridden; rebuilt by `npm run build` into `{DESTINATION_DIR}/css/main.min.css`.\n\
         \n\
         ## Local development\n\
         \n\
         ```\n\
         cargo binstall vados   # or: cargo install vados\n\
         npm install\n\
         npm run build\n\
         vados check --source {SOURCE_DIR} --img-source {IMAGE_DIR}\n\
         vados generate --source {SOURCE_DIR} --img-source {IMAGE_DIR} --destination {DESTINATION_DIR} --check-links\n\
         ```\n\
         \n\
         vados runs on Linux; on Windows, use WSL. [`cargo binstall`](https://github.com/cargo-bins/cargo-binstall) downloads a release binary, which you can also download yourself from the [releases](https://github.com/gklijs/vados/releases); `cargo install` compiles one, which needs a Rust toolchain.\n\
         \n\
         `--check-links` fails the build when a page links to something that wasn't generated, naming the page and the target. Leave it out if you'd rather deploy anyway.\n\
         \n\
         {deployment}"
    );
    fs::write(dir.join("README.md"), contents)
}

/// Whether `dir` is already inside a git work tree -- its own repository or
/// one belonging to an ancestor directory.
fn git_repository_present(dir: &Path) -> bool {
    Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(dir)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Initializes a git repository in `dir` if one isn't already present.
/// Returns whether it did. A `git` invocation that fails or a missing `git`
/// binary is reported but does not fail the whole scaffold -- version
/// control is a courtesy here, not a requirement.
fn initialize_repository(dir: &Path) -> bool {
    if git_repository_present(dir) {
        return false;
    }
    match Command::new("git").arg("init").current_dir(dir).output() {
        Ok(output) if output.status.success() => true,
        Ok(output) => {
            eprintln!(
                "warning: `git init` did not succeed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
            false
        }
        Err(e) => {
            eprintln!("warning: could not run `git init` ({e}); skipping version control setup.");
            false
        }
    }
}

fn default_gitignore_contents() -> String {
    format!("node_modules/\n{DESTINATION_DIR}/\n.netlify/\n.wrangler/\n")
}

/// Creates `.gitignore` fresh if absent, or merges in whichever of our
/// default entries aren't already there. Returns whether it was created
/// fresh (`false` means it existed and was merged into, whether or not that
/// merge actually added anything).
fn write_or_merge_gitignore(dir: &Path) -> io::Result<bool> {
    let path = dir.join(".gitignore");
    if !path.exists() {
        fs::write(&path, default_gitignore_contents())?;
        return Ok(true);
    }

    let existing = fs::read_to_string(&path)?;
    let existing_lines: HashSet<&str> = existing.lines().collect();
    let defaults = default_gitignore_contents();
    let missing: Vec<&str> = defaults
        .lines()
        .filter(|line| !existing_lines.contains(line))
        .collect();

    if !missing.is_empty() {
        let mut merged = existing;
        if !merged.is_empty() && !merged.ends_with('\n') {
            merged.push('\n');
        }
        merged.push_str("# Added by `vados init`\n");
        for line in missing {
            merged.push_str(line);
            merged.push('\n');
        }
        fs::write(&path, merged)?;
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    /// A disposable directory for one test, cleaned up on drop.
    struct TestDir {
        path: PathBuf,
    }

    impl TestDir {
        fn new(name: &str) -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!("vados_init_test_{name}_{id}"));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            TestDir { path }
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn basics(site_title: &str) -> ProjectBasics {
        ProjectBasics {
            site_title: site_title.to_string(),
            home_intro: None,
            primary_color: None,
            footer_text: None,
            language: None,
            favicon: None,
            site_url: None,
            socials: vec![],
            hosting: Hosting::Netlify,
            contact: None,
        }
    }

    fn hosted(hosting: Hosting, contact: Option<InitContact>) -> ProjectBasics {
        ProjectBasics {
            site_url: Some(String::from("https://www.example.com")),
            language: Some(String::from("nl")),
            hosting,
            contact,
            ..basics("Mijn Site")
        }
    }

    fn cloudflare_contact() -> InitContact {
        InitContact {
            to: Some(String::from("me@example.org")),
            from: Some(String::from("contact@example.com")),
            ..InitContact::default()
        }
    }

    #[test]
    fn cloudflare_with_a_contact_form_writes_the_worker_and_its_configuration() {
        let dir = TestDir::new("cloudflare_contact");
        let outcome = scaffold(
            &dir.path,
            hosted(Hosting::Cloudflare, Some(cloudflare_contact())),
        )
        .unwrap();
        assert_eq!(outcome.contact_page.as_deref(), Some("/contact"));
        assert!(!dir.path.join("netlify.toml").exists());
        assert_eq!(
            fs::read_to_string(dir.path.join(crate::contact::WORKER_PATH)).unwrap(),
            crate::contact::WORKER_SOURCE
        );
        let wrangler = fs::read_to_string(dir.path.join("wrangler.jsonc")).unwrap();
        assert!(wrangler.contains(r#""name": "mijn-site""#), "{wrangler}");
        assert!(wrangler.contains(r#""compatibility_date": "20"#));
        assert!(wrangler.contains(r#""directory": "./public""#));
        assert!(wrangler.contains(r#""destination_address": "me@example.org""#));
        let main = fs::read_to_string(dir.path.join(SOURCE_DIR).join("main.json")).unwrap();
        assert!(main.contains(r#""backend": "cloudflare""#), "{main}");
        let readme = fs::read_to_string(dir.path.join("README.md")).unwrap();
        assert!(readme.contains("npx wrangler deploy"));
        assert!(readme.contains("Email Routing"));
        assert!(readme.contains("$5 a month"));
        // What init writes, check accepts, apart from the Turnstile key that
        // can only come later.
        let report = crate::check::check(
            dir.path.join(SOURCE_DIR).to_str().unwrap(),
            dir.path.join(IMAGE_DIR).to_str().unwrap(),
        );
        let found: Vec<_> = report.findings.iter().map(|f| f.kind).collect();
        assert_eq!(found, [crate::check::FindingKind::ContactWithoutTurnstile]);
    }

    #[test]
    fn cloudflare_without_a_contact_form_only_serves_the_site() {
        let dir = TestDir::new("cloudflare_plain");
        scaffold(&dir.path, hosted(Hosting::Cloudflare, None)).unwrap();
        let wrangler = fs::read_to_string(dir.path.join("wrangler.jsonc")).unwrap();
        assert!(
            wrangler.contains(r#""assets": { "directory": "./public" }"#),
            "{wrangler}"
        );
        assert!(!wrangler.contains("main"));
        assert!(!dir.path.join(crate::contact::WORKER_PATH).exists());
    }

    #[test]
    fn netlify_and_elsewhere_contact_forms() {
        let dir = TestDir::new("netlify_contact");
        scaffold(
            &dir.path,
            hosted(Hosting::Netlify, Some(InitContact::default())),
        )
        .unwrap();
        assert!(dir.path.join("netlify.toml").exists());
        let readme = fs::read_to_string(dir.path.join("README.md")).unwrap();
        assert!(readme.contains("form detection"));

        let dir = TestDir::new("elsewhere_contact");
        let contact = InitContact {
            endpoint: Some(String::from("https://formspree.io/f/abc")),
            ..InitContact::default()
        };
        scaffold(&dir.path, hosted(Hosting::Elsewhere, Some(contact))).unwrap();
        assert!(!dir.path.join("netlify.toml").exists());
        assert!(!dir.path.join("wrangler.jsonc").exists());
        let main = fs::read_to_string(dir.path.join(SOURCE_DIR).join("main.json")).unwrap();
        assert!(main.contains(r#""endpoint": "https://formspree.io/f/abc""#));
    }

    #[test]
    fn a_contact_form_missing_what_its_backend_needs_writes_nothing() {
        for (hosting, contact) in [
            (Hosting::Elsewhere, InitContact::default()),
            (
                Hosting::Cloudflare,
                InitContact {
                    to: Some(String::from("a@b.nl")),
                    ..InitContact::default()
                },
            ),
        ] {
            let dir = TestDir::new("contact_incomplete");
            let error = scaffold(&dir.path, hosted(hosting, Some(contact))).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            assert!(!dir.path.join(SOURCE_DIR).join("main.json").exists());
        }
    }

    #[test]
    fn empty_directory_has_no_conflicts() {
        let dir = TestDir::new("no_conflicts");
        assert!(detect_conflicts(&dir.path).is_empty());
    }

    #[test]
    fn every_scaffold_artifact_is_detected_as_a_conflict_in_one_pass() {
        let dir = TestDir::new("all_conflicts");
        fs::create_dir_all(dir.path.join(SOURCE_DIR)).unwrap();
        fs::write(dir.path.join(SOURCE_DIR).join("main.json"), "{}").unwrap();
        fs::write(dir.path.join(SOURCE_DIR).join("menu.json"), "{}").unwrap();
        fs::write(dir.path.join(SOURCE_DIR).join("page.json"), "{}").unwrap();
        fs::create_dir_all(dir.path.join(IMAGE_DIR)).unwrap();
        fs::create_dir_all(dir.path.join("sass")).unwrap();
        fs::write(dir.path.join("sass/main.scss"), "").unwrap();
        fs::write(dir.path.join("package.json"), "{}").unwrap();
        fs::write(dir.path.join("netlify.toml"), "").unwrap();
        fs::write(dir.path.join("README.md"), "").unwrap();
        fs::create_dir_all(dir.path.join(SOURCE_DIR).join(STATIC_DIR)).unwrap();
        fs::write(dir.path.join("wrangler.jsonc"), "").unwrap();
        fs::create_dir_all(dir.path.join("worker")).unwrap();
        fs::write(dir.path.join(crate::contact::WORKER_PATH), "").unwrap();

        let conflicts = detect_conflicts(&dir.path);

        assert_eq!(
            conflicts.len(),
            11,
            "expected every kind to conflict, got {:?}",
            conflicts
        );
    }

    #[test]
    fn a_single_occupied_path_is_reported_without_hiding_the_rest() {
        let dir = TestDir::new("one_conflict");
        fs::write(dir.path.join("README.md"), "existing readme").unwrap();

        let conflicts = detect_conflicts(&dir.path);

        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].kind, ScaffoldArtifactKind::Readme);
        assert_eq!(conflicts[0].path, "README.md");
    }

    #[test]
    fn scaffold_writes_every_artifact() {
        let dir = TestDir::new("scaffold_writes_everything");

        let outcome = scaffold(&dir.path, basics("My Site")).unwrap();

        assert!(dir.path.join(SOURCE_DIR).join("main.json").exists());
        assert!(dir.path.join(SOURCE_DIR).join("menu.json").exists());
        assert!(dir.path.join(SOURCE_DIR).join("page.json").exists());
        assert!(dir.path.join(IMAGE_DIR).is_dir());
        assert!(dir.path.join("sass/main.scss").exists());
        assert!(dir.path.join("package.json").exists());
        assert!(dir.path.join("netlify.toml").exists());
        assert!(dir.path.join("README.md").exists());
        assert!(dir
            .path
            .join(SOURCE_DIR)
            .join(STATIC_DIR)
            .join(GITKEEP)
            .exists());
        assert!(detect_conflicts(&dir.path).len() == 9);

        assert_eq!(outcome.site_title, "My Site");
        assert_eq!(outcome.home_intro, "Welcome to My Site.");
        assert_eq!(outcome.primary_color, DEFAULT_PRIMARY_COLOR);
        assert_eq!(outcome.footer_text, DEFAULT_FOOTER_TEXT);
        assert_eq!(outcome.language, DEFAULT_LANGUAGE);
        assert!(outcome.socials.is_empty());

        let main_json = fs::read_to_string(dir.path.join(SOURCE_DIR).join("main.json")).unwrap();
        assert!(main_json.contains(&format!("\"language\": \"{DEFAULT_LANGUAGE}\"")));
        assert!(main_json.contains(&format!("\"staticDir\": \"{STATIC_DIR}\"")));
    }

    #[test]
    fn given_basics_override_the_defaults() {
        let dir = TestDir::new("given_basics");
        let mut b = basics("Bass Log");
        b.home_intro = Some("Hi there".to_string());
        b.primary_color = Some("#ff00aa".to_string());
        b.footer_text = Some("(c) me".to_string());
        b.language = Some("nl".to_string());
        b.socials = vec![SocialHandle {
            provider: RecognizedSocialProvider::Github,
            handle: "gklijs".to_string(),
        }];

        let outcome = scaffold(&dir.path, b).unwrap();

        assert_eq!(outcome.home_intro, "Hi there");
        assert_eq!(outcome.primary_color, "#ff00aa");
        assert_eq!(outcome.footer_text, "(c) me");
        assert_eq!(outcome.language, "nl");
        assert_eq!(outcome.socials.len(), 1);

        let main_json = fs::read_to_string(dir.path.join(SOURCE_DIR).join("main.json")).unwrap();
        assert!(main_json.contains("(c) me"));
        assert!(main_json.contains("\"language\": \"nl\""));

        let menu_json = fs::read_to_string(dir.path.join(SOURCE_DIR).join("menu.json")).unwrap();
        assert!(menu_json.contains("https://github.com/gklijs"));

        let stylesheet = fs::read_to_string(dir.path.join("sass/main.scss")).unwrap();
        assert!(stylesheet.contains("@use \"bulma/sass\" with ("));
        assert!(stylesheet.contains("$primary: #ff00aa"));
        assert!(!stylesheet.contains("@import"));

        let package = fs::read_to_string(dir.path.join("package.json")).unwrap();
        assert!(package.contains("\"bulma\": \"^1.0.4\""));
        assert!(package.contains("--load-path=node_modules"));
    }

    #[test]
    fn menu_json_starts_with_no_main_menu_entries() {
        let dir = TestDir::new("empty_main_menu");
        scaffold(&dir.path, basics("Site")).unwrap();

        let menu_json: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(dir.path.join(SOURCE_DIR).join("menu.json")).unwrap(),
        )
        .unwrap();

        assert_eq!(menu_json["mainMenu"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn netlify_build_downloads_the_scaffolding_release_instead_of_installing_rust() {
        let dir = TestDir::new("netlify_download");
        scaffold(&dir.path, basics("Site")).unwrap();

        let contents = fs::read_to_string(dir.path.join("netlify.toml")).unwrap();
        if std::env::var_os("VADOS_PRINT_NETLIFY").is_some() {
            println!("{contents}");
        }
        assert!(contents.contains(&format!(
            "VADOS_VERSION = \"{}\"",
            env!("CARGO_PKG_VERSION")
        )));
        assert!(
            contents.contains("https://github.com/gklijs/vados/releases/download/v$VADOS_VERSION")
        );
        assert!(contents.contains(&format!("vados-$VADOS_VERSION-{NETLIFY_TARGET}.tar.gz")));
        assert!(contents.contains("sha256sum -c \"$archive.sha256\""));
        assert!(contents.contains(&format!(
            "/vados\" generate --source {SOURCE_DIR} --img-source {IMAGE_DIR} --destination {DESTINATION_DIR} --check-links"
        )));
        assert!(!contents.contains("rustup"));
        assert!(!contents.contains("cargo install"));
    }

    #[test]
    fn gitignore_is_created_fresh_when_absent() {
        let dir = TestDir::new("gitignore_fresh");
        let outcome = scaffold(&dir.path, basics("Site")).unwrap();

        assert!(outcome.gitignore_created);
        let contents = fs::read_to_string(dir.path.join(".gitignore")).unwrap();
        assert!(contents.contains("node_modules/"));
        assert!(contents.contains(&format!("{DESTINATION_DIR}/")));
    }

    #[test]
    fn gitignore_is_merged_rather_than_overwritten_when_present() {
        let dir = TestDir::new("gitignore_merge");
        fs::write(dir.path.join(".gitignore"), "my-existing-entry/\n").unwrap();

        let outcome = scaffold(&dir.path, basics("Site")).unwrap();

        assert!(!outcome.gitignore_created);
        let contents = fs::read_to_string(dir.path.join(".gitignore")).unwrap();
        assert!(contents.contains("my-existing-entry/"));
        assert!(contents.contains("node_modules/"));
    }

    #[test]
    fn gitignore_merge_does_not_duplicate_entries_already_present() {
        let dir = TestDir::new("gitignore_no_dupe");
        fs::write(dir.path.join(".gitignore"), "node_modules/\n").unwrap();

        scaffold(&dir.path, basics("Site")).unwrap();

        let contents = fs::read_to_string(dir.path.join(".gitignore")).unwrap();
        assert_eq!(contents.matches("node_modules/").count(), 1);
    }

    #[test]
    fn repository_is_initialized_only_when_absent() {
        if Command::new("git").arg("--version").output().is_err() {
            eprintln!("skipping: git binary not available");
            return;
        }
        let dir = TestDir::new("git_repo_fresh");
        let outcome = scaffold(&dir.path, basics("Site")).unwrap();
        assert!(outcome.repository_initialized);
        assert!(dir.path.join(".git").is_dir());
    }

    #[test]
    fn slugify_produces_a_lowercase_hyphenated_name() {
        assert_eq!(slugify("Bass - gklijs!"), "bass-gklijs");
        assert_eq!(slugify(""), "vados-site");
        assert_eq!(slugify("###"), "vados-site");
    }

    #[test]
    fn a_given_favicon_is_copied_into_the_source_root_and_configured() {
        let dir = TestDir::new("favicon_given");
        let icon = dir.path.join("my-icon.svg");
        fs::write(&icon, "<svg/>").unwrap();
        let mut b = basics("Icon Site");
        b.favicon = Some(icon);

        let outcome = scaffold(&dir.path, b).unwrap();

        assert_eq!(outcome.favicon.as_deref(), Some("my-icon.svg"));
        assert_eq!(
            fs::read_to_string(dir.path.join(SOURCE_DIR).join("my-icon.svg")).unwrap(),
            "<svg/>"
        );
        let main_json = fs::read_to_string(dir.path.join(SOURCE_DIR).join("main.json")).unwrap();
        assert!(main_json.contains("\"favicon\": \"my-icon.svg\""));
    }

    #[test]
    fn a_skipped_favicon_leaves_main_json_without_one() {
        let dir = TestDir::new("favicon_skipped");

        let outcome = scaffold(&dir.path, basics("No Icon")).unwrap();

        assert_eq!(outcome.favicon, None);
        let main_json = fs::read_to_string(dir.path.join(SOURCE_DIR).join("main.json")).unwrap();
        assert!(!main_json.contains("favicon"));
    }

    #[test]
    fn a_given_site_url_is_written_to_main_json_and_a_skipped_one_is_left_out() {
        let dir = TestDir::new("site_url_given");
        let mut b = basics("Feed Site");
        b.site_url = Some("https://example.com".to_string());

        let outcome = scaffold(&dir.path, b).unwrap();

        assert_eq!(outcome.site_url.as_deref(), Some("https://example.com"));
        let main_json = fs::read_to_string(dir.path.join(SOURCE_DIR).join("main.json")).unwrap();
        assert!(main_json.contains("\"siteUrl\": \"https://example.com\""));

        let skipped = TestDir::new("site_url_skipped");
        scaffold(&skipped.path, basics("No URL")).unwrap();
        let main_json =
            fs::read_to_string(skipped.path.join(SOURCE_DIR).join("main.json")).unwrap();
        assert!(!main_json.contains("siteUrl"));
    }

    #[test]
    fn check_favicon_rejects_a_missing_file_and_an_unsupported_type() {
        let dir = TestDir::new("favicon_checks");
        let jpg = dir.path.join("icon.jpg");
        fs::write(&jpg, "not an icon").unwrap();
        let png = dir.path.join("icon.PNG");
        fs::write(&png, "png bytes").unwrap();

        assert_eq!(
            check_favicon(&dir.path.join("missing.svg")),
            Err(FaviconProblem::NotAFile)
        );
        assert_eq!(check_favicon(&jpg), Err(FaviconProblem::UnsupportedType));
        assert_eq!(check_favicon(&png), Ok(()));
    }
}
