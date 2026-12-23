# Vados

## Introduction

vados is a static site generator for people who want to maintain a personal site,
blog or event calendar with Markdown content and small JSON configuration files.
It builds HTML pages from a directory tree, styled with [Bulma](https://bulma.io/).

Sites get responsive AVIF and WebP images, accessible navigation, link-preview metadata and
a dark mode that follows the reader's preference. Image descriptions are required;
keyboard navigation and screen-reader behaviour are covered by browser tests.

- [Get started](#getting-started) with an interactive scaffold and authoring commands.
- Publish [dated posts](#blogs-and-dated-pages), [topic pages](#tags-and-topics), [Atom feeds](#feeds) and [site search](#site-search).
- Share [events and calendars](#events), or embed [Luma events](#luma-events).
- Generate [Markdown versions](#markdown-versions), [highlight code](#code-blocks) and render [diagrams](#diagrams).
- [Check configuration and links](#checking-links) before publishing.
- Find every setting in the [configuration reference](#configuration-reference).

The name nods to Dragon Ball: Bulma supplies the styling, and Vados can destroy
and recreate worlds, much as a generator rebuilds a site.

## Installation

vados is developed and tested on Linux. On Windows, use [WSL](https://learn.microsoft.com/windows/wsl/). macOS may work
but isn't tested.

Each [release](https://github.com/gklijs/vados/releases) has ready-made binaries for x86_64 and aarch64 Linux. They are
statically linked, so they run on any distribution. [cargo-binstall](https://github.com/cargo-bins/cargo-binstall)
finds them:

```
cargo binstall vados
```

Or download one yourself, check it and put `vados` on your `PATH`:

```
version=0.6.0   # the release you want
archive=vados-$version-x86_64-unknown-linux-musl.tar.gz
curl -sSfL -O https://github.com/gklijs/vados/releases/download/v$version/$archive \
  -O https://github.com/gklijs/vados/releases/download/v$version/$archive.sha256
sha256sum -c $archive.sha256 && tar -xzf $archive
```

To compile it instead, which needs a fairly recent stable Rust toolchain (see `rust-version` in `Cargo.toml`):

```
cargo install vados
```

## Getting started

`vados init` scaffolds a fresh, deployable project into the current directory: a `root/` source tree (`main.json`,
`menu.json`, a home `page.json`, an empty `static/` directory for [static files](#static-files-and-unlisted-pages)),
an `imgroot/` image tree, and the deployment files for where the site will be hosted: a `netlify.toml` that builds and deploys on Netlify with no further
setup, or a `wrangler.jsonc` for a [Cloudflare Worker](#hosting) serving the site. It asks a few questions
interactively (site title, home intro, primary color for [the stylesheet](#bulma-and-dark-mode), footer text, site language, an optional favicon file to copy in,
an optional site URL, social handles, the host, and whether to add a [contact form](#contact-form)) and refuses to run
if anything it would create already exists.

```
vados init
```

From there:

```
vados check --source root --img-source imgroot                       # validate before publishing
vados generate --source root --img-source imgroot --destination public  # publish the site
```

## Commands

Run `vados <command> --help` (or `vados <command> <subcommand> --help`) for the full flag list; this is a summary.

### `generate`

Reads the source and image trees and publishes a complete site to `--destination`.

```
vados generate --source root --img-source imgroot --destination public
```

Image processing, page rendering and HTML minification use available CPUs by default. Set `--jobs N` to
limit the workers, or `--jobs 1` for a serial run. Output bytes and diagnostic order are independent of the
worker count. Image cache reuse and cleanup follow the same rules in either mode.

Before writing, generation checks the source and reads every configuration file. Invalid JSON, unreadable source
folders, unsupported content references and incomplete menu or social entries fail with file-specific diagnostics,
leaving an existing destination untouched. Unreadable or malformed image manifests and missing image source files also
fail; an image that cannot be decoded or processed fails during publication. Invalid events and Luma events are
omitted with warnings, which are counted at the end. Other tolerated source problems are warnings too.

Output creation, writing and cleanup failures exit non-zero. An I/O or image-processing failure during publication
can leave partial output; fix the reported problem and run generation again. The output manifest advances only after
a complete run.

The library's `generator::generate` returns `Result<GenerateReport, GenerateError>`; the report contains the warnings,
and the error contains the findings that prevented publication. `generator::generate_with_jobs` accepts a
`NonZeroUsize` worker limit.

`--check-links` also runs the [link check](#checking-links) on the result, and fails if it finds anything broken;
`--external` adds other sites to it, as warnings.

### `check`

Reads the same trees as `generate` and reports every problem it can find -- unreadable files, dangling content or
image references, incomplete social links, [accessibility problems](#accessibility) in content, and so on -- without writing anything. Exits non-zero iff at least one
error-severity finding turned up; warnings are reported but never fail the check. Safe (and fast) to run on every
save.

Unknown JSON keys are warnings, including nested keys, with a close-name suggestion where possible.
Authoring commands refuse to rewrite a file containing unknown keys, so your data is not silently lost.
There are no exemptions for `_` or `x-` keys. In `main.json`, omitted `jsFiles` and `cssFiles` default to empty lists.

```
vados check --source root --img-source imgroot
```

`--output public` also runs the [link check](#checking-links) on a site already generated there; `--external` adds
other sites to it, and `--weight` reports what each page [weighs](#page-weight).

### Authoring content into an existing project

These subcommands change one piece of an already-scaffolded project at a time, instead of reading it wholesale the way
`generate`/`check` do. Each one checks itself against the same problems `check` would find before writing anything.
Any flag left unset is asked for interactively (a plain terminal prompt); a required piece with no terminal available
fails fast with a clear message instead of hanging.

- **`vados page new --source root --path /blog/my-post --title "My Post"`** -- creates a `page.json` for a path not
  yet in the source tree. `--content` names a `.md`/`.html` file or inline HTML; omitted, the page gets a bare
  `<h1>` heading. `--image` attaches an already-declared image as the hero, given `--img-source` to resolve it
  against. `--date 2026-10-22` (or `2026-10-22T09:30`) sets its publication date; under a parent ordered by date
  (see [Blogs and dated pages](#blogs-and-dated-pages)) it defaults to today. `--child-order date-desc` (or
  `date-asc`, or `order`, the default) sets how the new page lists its own children -- e.g. for a new blog section.
- **`vados image add --img-source imgroot --dir team --file-name alice.jpg --alt-text "Alice smiling"`** -- registers
  one image in an `images.json`, creating the file if the directory has none yet. `--alt-text` is required; images
  without it fail `check`.
- **`vados page add-image --source root --img-source imgroot --path /blog/my-post --existing-reference /team/alice`**
  -- attaches an image (freshly registered via `--dir`/`--file-name`, or already declared via
  `--existing-reference`) to a page. The first image attached to a page becomes its hero; every one after becomes a
  notification, unless `--as hero`/`--as notification` overrides that.
- **`vados social add --source root --provider github --handle gklijs`** -- adds a social link, named either by
  `--provider`/`--handle` for a recognised provider (see below) or by `--url`
  (plus `--icon`/`--brand-color`/`--label` for one vados doesn't recognise automatically -- `--label` is the link's
  accessible name, since it's rendered as an icon with no visible text). `--brand-color` (hex, with or without `#`)
  also overrides a recognised provider's own color, for example to show every icon in white on a dark navbar.
  `--provider mastodon --handle you@instance` adds a Mastodon link with its icon, color and label filled in.
  Supported providers: github, linkedin, facebook, youtube, twitter (X), bluesky, instagram, threads, tiktok,
  twitch, discord, reddit, gitlab, codeberg, stackoverflow, medium, spotify, soundcloud, vimeo, pinterest,
  telegram, whatsapp, signal and email. The init wizard offers these too. A URL alone is enough, for example
  `vados social add --source root --url https://bsky.app/profile/you.bsky.social` or
  `--url mailto:you@example.com`. Web links are recognised by their exact host, with or without `www.`,
  regardless of the path; a shared `/@you` path on an unknown host doesn't identify a provider.
  For `--handle`, omit a leading `@` (the provider's profile URL adds it where needed). Use a Discord user ID,
  Stack Overflow user ID, Spotify user ID, WhatsApp international phone number (digits only), Signal share-link
  token (the part after `#eu/`), or a full email address. For Discord invitations and Signal phone-number links,
  supply the complete `--url` instead. Self-hosted GitLab and other hosts still need custom metadata.
  Existing custom links to the new providers keep their explicit icon, colour and accessible name; missing
  fields get provider defaults. The original five providers keep their canonical icon and name.
- **`vados social update --source root --match github --url https://github.com/newhandle`** -- replaces an existing
  social link wholesale (same naming rules as `add`). `--match` is a substring of the existing link's url; `--index`
  disambiguates when more than one matches.
- **`vados social remove --source root --match github`** -- removes an existing social link.
- **`vados footer set --source root --content footer.md`** -- replaces the site-wide footer's content reference.
- **`vados menu add-item --source root --url /blog`** -- appends one entry to the main menu. `--title` is required
  for an external (`https://`) url; an internal one falls back to its target page's own title.
- **`vados menu remove-item --source root --match /blog`** -- removes a main-menu entry selected by a URL
  substring. When several match, `--index` selects one by its zero-based index among the matches.
- **`vados menu update-item --source root --match /blog --title News --position 0`** -- updates supplied
  `--url`, `--title` or `--icon` fields, keeping omitted fields. `--clear-title` restores an internal link's
  page title; `--clear-icon` removes its icon. `--position` moves the entry to a zero-based final position
  in the full menu. Selection uses the same `--match`/`--index` rules as removal. Invalid edits leave the file untouched.
- **`vados page add-luma-event --source root --path /events --event-id evt-AbC123 --title "Spring jam"`** -- links
  an event hosted on [Luma](https://luma.com) to a page; see [Luma events](#luma-events). `--display` picks
  `event-page` (the default), `register-button` or `both`; `--button-label` changes the button's text (default
  "Register", in the site's language). `--start`, `--end` and `--time-zone` say when it is, so that
  [agendas](#events) can list it.
- **`vados page enable-feed --source root --path /blog`** -- publishes an Atom feed of a page's dated children; see
  [Feeds](#feeds). `--title` and `--limit` set the feed's title and size. A feed needs the site's address, so when
  `main.json` has no `siteUrl` yet, `--site-url https://example.com` is required (or asked for) and written there.
  `--from`, `--depth`, `--include-unlisted` and `--summaries-only` choose its entries.
- **`vados page set-event --source root --path /agenda/jam --start 2026-11-05T14:00:00+01:00 --time-zone Europe/Amsterdam`**
  -- makes a page an event; see [Events](#events). Takes `--end`, `--attendance`, `--status`, `--venue`, `--address`
  (or its parts: `--street`, `--postal-code`, `--locality`, `--region`, `--country`), `--organiser`,
  `--organiser-url`, `--performer` (repeated), `--cost`, `--price`, `--currency`, `--availability`, `--valid-from`,
  `--registration-url` and `--virtual-url`, and replaces any event the page has. An invalid event is refused. Changing an event raises its calendar `sequence`, unless `--sequence` sets it.
- **`vados page enable-agenda --source root --path /agenda`** -- lists events on a page. `--from`, `--depth` and
  `--include-unlisted` choose which.
- **`vados page add-tag --source root --path /blog/my-post --tag accessibility --tag events`** -- tags a page with
  [topics](#tags-and-topics), keeping the tags it has; `vados page remove-tag` takes them off again, however they're
  written. `page new` takes `--tag` too.
- **`vados page set-noindex --source root --path /check-your-email`** -- keeps a page out of search results and the
  sitemap; `--off` undoes it.
- **`vados search enable --source root`** -- publishes a [site search](#site-search). Takes `--from`, `--depth`,
  `--include-unlisted` and `--no-menu`.
- **`vados contact enable --source root --backend netlify`** -- publishes a [contact form](#contact-form). Takes
  `--page`, `--field` (once per field), `--success-page` and `--no-menu`, and for one backend each `--name`
  (Netlify), `--turnstile-site-key` (Cloudflare), or `--endpoint`, `--honeypot-field` and `--hidden-field name=value`
  (custom; `--endpoint` is also the Cloudflare Worker's path). Settings not given stay as they are; a new backend drops
  the old one's. For Cloudflare it writes the Worker if missing. `vados contact disable --source root` removes the form.
- **`vados spare-tile set --source root --title "More" --link "/topics=All topics" --link "/feed.xml=Subscribe"`** --
  sets the block of links (each `--link` splits at its last `=`) for [spare cells](#bulma-and-dark-mode); `vados spare-tile remove --source root` removes it.
- **`vados navbar set --source root --theme dark --dropdown-limit 8`** -- sets `navbarTheme` and `menuDropdownLimit`;
  see [The navbar](#the-navbar).

## Project layout

A vados project is two plain-text trees plus generated output:

- **Source tree** (`--source`): `main.json` (site title, footer, extra CSS/JS, background, navbar color, language,
  description, favicon, site URL) and `menu.json` (main menu, social links) at the root, and one `page.json` per content directory. Every directory
  under the root is a page, whether or not it has its own `page.json` -- one without gets a title from its directory
  name and a placeholder paragraph for content.
- **Image tree** (`--img-source`): one `images.json` per directory of images to publish. Each declared image is
  centre-cropped to the closest standard aspect ratio and published as a set of responsively sized variants, each
  width as AVIF and as WebP. Pages show them in a `<picture>` that offers the AVIF ones first, about 20% smaller for
  a similar look, and falls back to WebP for browsers without AVIF. AVIF is slow to encode: vados uses the pure-Rust
  rav1e encoder, which takes about 4 CPU seconds for an average photo's widths where WebP needs a few tenths. vados
  spreads that over every core (see `--jobs`), but a first build of a site with many photos takes noticeably longer:
  the 12 photos in vados's own test site take 8 seconds on 22 threads, under 1 second without AVIF. Later builds
  reuse the cached variants, as described next, so on a host that builds from a clean checkout every time, such as
  the Netlify build `init` writes, every deploy pays this again. AVIF also adds about 2 MB to the `vados` binary.
  A page's hero image is fetched first (`fetchpriority="high"`), and the first row of its tile images eagerly; the
  rest load lazily.
- **Destination** (`--destination`, `generate` only): the published site. Image variants are reused only when the
  source bytes and processing settings match and every variant is present. Replacing an image under the same name
  regenerates its AVIF and WebP variants and link-preview crop. Unchanged images skip decoding; keep `.vados-images/`
  between builds for this cache (deleting it safely forces regeneration). Image URLs stay the same, so browser
  caching still depends on your host. Each completed run records its output (including reused images) in
  `.vados-manifest.json` inside the destination. The next run removes previously recorded files it no longer needs
  and directories left empty, including removed pages, static files and disabled features. Files from other build
  steps, such as compiled CSS, are preserved. With no previous manifest, nothing is deleted; output left by older
  vados versions needs a one-time manual cleanup. Keep the manifest between builds; it contains only relative output
  paths, and can be excluded from deployment if your host serves dotfiles.

## Editor support

vados publishes a [JSON Schema](https://json-schema.org/) for `main.json`, `menu.json`, `page.json` and `images.json`
in [`schemas/`](schemas). Editors that understand JSON Schema (VS Code, the JetBrains IDEs, Zed, Neovim with a JSON
language server) then complete keys, show what each one does, and flag a misspelt key, a wrong type or a value like
`"childOrder": "datedesc"` while you type. They also check the form of dates, event times, Luma event IDs and
social link colours.

A file finds its schema through `"$schema"`, its first key:

```json
"$schema": "https://raw.githubusercontent.com/gklijs/vados/v<version>/schemas/page.schema.json"
```

with `<version>` being what `vados --version` says, such as `0.6.0`. Schemas are published from the first release
that includes them.

`vados init` writes it into every file it creates, and so do `page new` and `image add`, pointing at the schemas of
the vados version that ran. The other authoring commands keep it when they rewrite a file. Add it by hand to files
created before, and change the version in it after upgrading vados, so new keys aren't flagged. vados itself ignores
`$schema`: `check` and `generate` don't need it, and `check` keeps its own findings and messages.

## Configuration reference

Paths below are relative to the source tree, except `images.json`, which lives in
an image-tree directory. Dotted keys describe nested objects; `[]` means each array
entry. Required nested keys apply only when their enclosing object is supplied.
“Absent” means no value or feature is supplied. Optional fields represented as nullable values in the schemas also accept `null`
(the defaulted `jsFiles` and `cssFiles` arrays do not).
The tables describe behaviour when a key is omitted, rather than values written by
`init`. Follow the section links for examples and constraints; the [schemas](#editor-support)
provide enum values and editor validation. Unknown keys produce `check` warnings
and block authoring rewrites that would lose them.

### `main.json`

| Key | Type | Default when omitted | Explanation |
| --- | --- | --- | --- |
| `$schema` | string | Absent | The JSON Schema this file follows, so editors can complete and check it. vados itself ignores it. [Details](#editor-support). |
| `author` | object | Site title | Who writes the site, named in structured data and feeds. The site title when absent. [Details](#search-engines-and-browser-tabs). |
| `author.logo` | string | Absent | An organization's logo, as an image reference such as `/logo`, at least 112×112 pixels. [Details](#search-engines-and-browser-tabs). |
| `author.name` | string | Required | The author's name. [Details](#search-engines-and-browser-tabs). |
| `author.parentOrganization` | object | Absent | The larger organization this one is part of, such as a party for one of its networks. [Details](#search-engines-and-browser-tabs). |
| `author.parentOrganization.name` | string | Required | Its name. [Details](#search-engines-and-browser-tabs). |
| `author.parentOrganization.url` | string | Absent | Its website. [Details](#search-engines-and-browser-tabs). |
| `author.type` | `person`, `organization` | `person` | Whether a person or an organization (a club, network, association or company) runs the site. [Details](#search-engines-and-browser-tabs). |
| `author.url` | string | Absent | The author's own page, when it isn't the site's home page. [Details](#search-engines-and-browser-tabs). |
| `backgroundClass` | string | `has-background-light-soft` | The CSS class(es) on the page's background; `has-background-light-soft` when absent. [Details](#bulma-and-dark-mode). |
| `codeHighlight` | boolean | `true` (with highlight feature) | Whether fenced Markdown code blocks that name a language are highlighted. On when absent. [Details](#code-blocks). |
| `colorScheme` | `light`, `dark` | Reader preference | Pins every page to Bulma's light or dark theme. Without it, pages follow the reader's colour-scheme preference. [Details](#bulma-and-dark-mode). |
| `contact` | object | Absent | Publishes a contact form, at `/contact` unless `page` says otherwise. [Details](#contact-form). |
| `contact.backend` | `netlify`, `cloudflare`, `custom` | Required | Where submissions go: Netlify Forms, a Cloudflare Worker next to the site, or a form service of your own. [Details](#contact-form). |
| `contact.endpoint` | string | `/api/contact` (`cloudflare`) | `custom`: the form service's full `https://` address (required). `cloudflare`: the path the Worker answers. [Details](#contact-form). |
| `contact.fields` | array of `name`, `firstName`, `lastName`, `email`, `phone`, `subject`, `message` | `["name", "email", "message"]` | The form's fields, in this order. `email` and `message` are required. [Details](#contact-form). |
| `contact.hiddenFields` | object of strings | Absent | `custom` only: hidden fields sent with every submission, such as a redirect address or a public access key. Nothing secret: they are in the page's HTML. [Details](#contact-form). |
| `contact.honeypotField` | string | Absent | `custom` only: the hidden spam-trap field your form service expects, such as `_gotcha`, `_honey` or `botcheck`. [Details](#contact-form). |
| `contact.menu` | boolean | `true` | Whether the main menu gets an entry for the form's page. On when absent. [Details](#contact-form). |
| `contact.name` | string | `contact` | `netlify` only: the form's name in Netlify's dashboard. [Details](#contact-form). |
| `contact.page` | string | `/contact` | The page showing the form. A page of your own there gives the title and text above it. [Details](#contact-form). |
| `contact.successPage` | string | `page` + `/thanks` | The page visitors see after sending, made by vados when the site has none there. No default for `custom`, where the form service decides. [Details](#contact-form). |
| `contact.turnstileSiteKey` | string | Absent | `cloudflare` only: your Turnstile widget's site key, checked by the Worker with its secret key. [Details](#contact-form). |
| `colors` | object | Absent | Bulma's named colours in the stylesheet vados compiles, as hex colours such as `#00796b`. Bulma's own for those left out. [Details](#the-stylesheet). |
| `colors.danger` | string | Bulma's red | The colour of `danger` notifications. [Details](#the-stylesheet). |
| `colors.info` | string | Bulma's cyan | The colour of `info` notifications. [Details](#the-stylesheet). |
| `colors.link` | string | Bulma's blue | The colour of links. [Details](#the-stylesheet). |
| `colors.primary` | string | `#00d1b2` | The site's main colour, of `primary` notifications and the like. [Details](#the-stylesheet). |
| `colors.success` | string | Bulma's green | The colour of `success` notifications. [Details](#the-stylesheet). |
| `colors.warning` | string | Bulma's yellow | The colour of `warning` notifications and the navbar's default. [Details](#the-stylesheet). |
| `comfortableTypography` | boolean | `false` | Typography that is easier on the eyes in a page's own content: lines of at most about 70 characters, and more space between lines and paragraphs. Off when absent. [Details](#readability). |
| `cssFiles` | array of strings | `[]` | Extra stylesheets every page loads, as URLs or paths from the site root. They must use Bulma 1.0 or later. [Details](#bulma-and-dark-mode). |
| `defaultImage` | string | Absent | An image reference, like a page's `image` (`/team/alice`), shown in link previews of pages without a hero image of their own. [Details](#search-engines-and-browser-tabs). |
| `description` | string | Absent | A short description of the site for search engines and link previews, used on every page without a `summary` of its own. [Details](#search-engines-and-browser-tabs). |
| `favicon` | string | Absent | A file in the source root, such as `favicon.svg`, `favicon.png` or `favicon.ico`, published at the site root as every page's icon. [Details](#search-engines-and-browser-tabs). |
| `fediverseCreator` | string | From Mastodon social link | Your fediverse handle, `@user@instance`, which Mastodon shows as the author of link previews. Taken from a Mastodon social link when absent. [Details](#search-engines-and-browser-tabs). |
| `footerContent` | string | Required | The footer on every page: inline HTML, or the name of a `.md` or `.html` file in the source root. [Details](#project-layout). |
| `includeDefaultCss` | boolean | `true` | Whether vados publishes the part of Bulma its pages use, compiled with `colors`, as `/css/bulma.min.css`, and pages load it. On when absent; turn it off when `cssFiles` holds a Bulma of your own. [Details](#the-stylesheet). |
| `includeDefaultJs` | boolean | `true` | Whether pages also load vados's own script, which runs the navbar's dropdowns and burger menu. On when absent. [Details](#project-layout). |
| `jsFiles` | array of strings | `[]` | Extra scripts every page loads, as URLs or paths from the site root. [Details](#project-layout). |
| `language` | string | `en` | The site's language as a BCP 47 tag, such as `en`, `nl` or `nl-BE`; `en` when absent. It sets each page's `lang` and the language of the text vados adds itself. [Details](#search-engines-and-browser-tabs). |
| `markdown` | boolean | `false` | Publishes a Markdown version of every page next to its HTML, such as `/blog/post.md`. Off when absent. [Details](#markdown-versions). |
| `menuDropdownLimit` | unsigned integer | `12` | How many children a main menu dropdown lists before ending in a link to the section; 12 when absent. [Details](#the-navbar). |
| `mermaid` | boolean | `true` | Whether fenced `mermaid` blocks become diagrams in the reader's browser. On when absent. [Details](#diagrams). |
| `mermaidScript` | string | jsDelivr Mermaid module | Where pages with a diagram load Mermaid from: an http(s) module URL, or a path from the site root to a file in `staticDir`. jsDelivr when absent. [Details](#diagrams). |
| `navbarColor` | `White`, `Black`, `Light`, `Dark`, `Primary`, `Link`, `Info`, `Success`, `Warning`, `Danger` | `Warning` | The navbar's Bulma colour; `Warning` when absent. [Details](#the-navbar). |
| `navbarTheme` | `light`, `dark` | Navbar colour brightness | Which Bulma theme sits on the navbar, for a stylesheet that recolours `navbarColor` to the opposite brightness. Without it, the colour's default brightness decides. [Details](#the-navbar). |
| `pageWeightBudget` | unsigned integer | No budget | The most a page may weigh on a first visit, in bytes: `check --output` warns about every published page that weighs more. No budget when absent. [Details](#page-weight). |
| `readingTime` | boolean | `false` | Shows how long a dated page takes to read, next to its date on the page and on the tiles that link to it. Off when absent. [Details](#readability). |
| `search` | boolean / object | Disabled | Publishes a site search at `/search`: `true`, or which pages to search. [Details](#site-search). |
| `search.depth` | unsigned integer | Unlimited | How many levels below `from` to look; any depth when absent. [Details](#site-search). |
| `search.from` | string / array of strings | Every page | Only pages below this path, or these paths. Every page when absent. [Details](#site-search). |
| `search.includeUnlisted` | boolean | `false` | Also search pages with `"listed": false`. [Details](#site-search). |
| `search.menu` | boolean | `true` | Whether the main menu gets an entry for the search. On when absent. [Details](#site-search). |
| `siteTitle` | string | Required | The site's name: the home page's title, and part of every other page's `<title>`. [Details](#search-engines-and-browser-tabs). |
| `siteUrl` | string | Absent | Where the site is published, such as `https://example.com`. Feeds, the sitemap, calendar files and link-preview images need it. [Details](#search-engines-and-browser-tabs). |
| `spareTile` | object | Absent | A block of links for the cells the shorter column of tiles leaves empty, such as an archive or a way to subscribe. [Details](#the-navbar). |
| `spareTile.links` | array of objects | Required | Links shown in the spare tile. [Details](#the-navbar). |
| `spareTile.links[].title` | string | Required | The link's text. [Details](#the-navbar). |
| `spareTile.links[].url` | string | Required | A page's path, such as `/topics`, or a full URL. [Details](#the-navbar). |
| `spareTile.title` | string | Absent | The block's heading. [Details](#the-navbar). |
| `speculationRules` | boolean | `true` | Whether pages tell the browser to fetch a page of the site in the background once the reader hovers over a link to it, so it opens sooner. On when absent. [Details](#faster-navigation). |
| `staticDir` | string | Absent | A directory, relative to the source root, whose files are published as they are at the site root: `robots.txt`, `_headers`, downloads. [Details](#static-files-and-unlisted-pages). |
| `stretchSideNotification` | boolean | `false` | Whether the last side notification grows to end where the page's content does. Off when absent. [Details](#project-layout). |
| `tags` | object | Absent | Where the pages for pages' `tags` are published. [Details](#tags-and-topics). |
| `tags.path` | string | `/topics` | The path of the page listing every topic, such as `/onderwerpen`; each topic's page goes below it. `/topics` when absent. [Details](#tags-and-topics). |
| `titleSeparator` | string | ` · ` | What goes between a page's title and the site title in `<title>`; ` · ` when absent. [Details](#search-engines-and-browser-tabs). |
| `viewTransitions` | boolean | `true` | Whether moving between pages of the site cross-fades instead of flashing, unless the reader asks for reduced motion. On when absent. [Details](#faster-navigation). |

### `menu.json`

| Key | Type | Default when omitted | Explanation |
| --- | --- | --- | --- |
| `$schema` | string | Absent | The JSON Schema this file follows, so editors can complete and check it. vados itself ignores it. [Details](#editor-support). |
| `mainMenu` | array of objects | Required | The navbar's entries, in order. [Details](#the-navbar). |
| `mainMenu[].icon` | string | Page icon | A Material Design Icons name, such as `home`; the page's own icon when absent. [Details](#the-navbar). |
| `mainMenu[].title` | string | Page title; required for external URL | The entry's text. Required for a full URL; a page's own title when absent. [Details](#the-navbar). |
| `mainMenu[].url` | string | Required | A page's path, such as `/blog`, or a full URL. [Details](#the-navbar). |
| `socials` | array of objects | Required | Links to your profiles on other sites, in order. [Details](#the-navbar). |
| `socials[].color` | string | Provider default; required for custom URL | The icon's colour, in hex with or without `#`, such as `6364FF`. Required for a site vados doesn't recognise; it also overrides a recognised site's own colour. [Details](#the-navbar). |
| `socials[].icon` | string | Provider default; required for custom URL | A bundled icon name (Material Design Icons plus extra social logos). Required for a site vados doesn't recognise. [Details](#the-navbar). |
| `socials[].label` | string | Provider default; required for custom URL | What screen readers announce for the link, which has no visible text. Required for a site vados doesn't recognise. [Details](#the-navbar). |
| `socials[].url` | string | Required | The profile address or mailto: email link, or a page of the site itself such as `/contact`. Common providers are recognised by host (with or without www.); see the README for the supported list. [Details](#the-navbar). |

### `page.json`

| Key | Type | Default when omitted | Explanation |
| --- | --- | --- | --- |
| `$schema` | string | Absent | The JSON Schema this file follows, so editors can complete and check it. vados itself ignores it. [Details](#editor-support). |
| `agenda` | boolean / object | Disabled | Lists events from elsewhere on this page, soonest first: `true` for those below it, or which pages to take them from. [Details](#events). |
| `agenda.depth` | unsigned integer | Unlimited | How many levels below `from` to look; any depth when absent. [Details](#events). |
| `agenda.from` | string / array of strings | Current page | Events on pages below this path, or these paths. The pages below this one when absent. [Details](#events). |
| `agenda.includeUnlisted` | boolean | `false` | Also list events on pages with `"listed": false`. [Details](#events). |
| `childOrder` | `order`, `dateDesc`, `dateAsc` | `order` | How this page's children are ordered in menus and tiles; `order` when absent. [Details](#blogs-and-dated-pages). |
| `content` | string | Required | The page's content: inline HTML, or the name of a `.md` or `.html` file in the page's directory. [Details](#blogs-and-dated-pages). |
| `date` | string | Absent | When the page was published: `YYYY-MM-DD`, optionally with a time, such as `2026-10-22T09:30`. [Details](#blogs-and-dated-pages). |
| `event` | object | Absent | Makes the page an event. [Details](#events). |
| `event.address` | string / object | Absent | The venue's address: a line of text, or its parts, which search engines read best. [Details](#events). |
| `event.address.country` | string | Absent | The country: a two-letter code such as `NL`, or its name. [Details](#events). |
| `event.address.locality` | string | Absent | The town or city. [Details](#events). |
| `event.address.postalCode` | string | Absent | The postal code, such as `1234 AB`. [Details](#events). |
| `event.address.region` | string | Absent | The province, state or region. [Details](#events). |
| `event.address.street` | string | Absent | The street and number, such as `Street 1`. [Details](#events). |
| `event.attendance` | `online`, `inPerson`, `mixed` | Not confirmed | How people attend. [Details](#events). |
| `event.availability` | `inStock`, `soldOut`, `preOrder` | Absent | Whether tickets or places are still to be had. [Details](#events). |
| `event.cost` | string | Absent | What it costs, as the organiser states it. Leaving it out means unknown, never free. [Details](#events). |
| `event.currency` | string | Absent | The currency of `price`, as an ISO 4217 code such as `EUR`. [Details](#events). |
| `event.end` | string | Absent | When it ends, in the same form as `start`. [Details](#events). |
| `event.organiser` | string | Absent | Who organises it. [Details](#events). |
| `event.organiserUrl` | string | Absent | The organiser's website, as an http(s) URL. [Details](#events). |
| `event.performers` | array of strings | Absent | Who performs or speaks, by name. [Details](#events). |
| `event.price` | number | Absent | The price as a number, `0` when free, for search engines; `cost` stays what readers see. Needs `currency`. [Details](#events). |
| `event.registrationUrl` | string | Absent | Where to register, as an http(s) URL. [Details](#events). |
| `event.sequence` | unsigned integer | `0` | Raise it whenever the event changes, so calendar subscribers take the change. `vados page set-event` does so for you. [Details](#events). |
| `event.start` | string | Required | When it starts, with the UTC offset `timeZone` shows at that moment: `2026-11-05T14:00:00-05:00`. [Details](#events). |
| `event.status` | `scheduled`, `cancelled`, `postponed`, `rescheduled` | Not confirmed | Whether it goes ahead. [Details](#events). |
| `event.timeZone` | string | Required | The IANA time zone it happens in, such as `America/New_York`. [Details](#events). |
| `event.validFrom` | string | Absent | When registration or ticket sales open, in the same form as `start`. [Details](#events). |
| `event.venue` | string | Absent | Where it happens: the venue's name. [Details](#events). |
| `event.virtualUrl` | string | Absent | Where to attend online, as an http(s) URL. Never taken from `registrationUrl`. [Details](#events). |
| `feed` | boolean / object | Disabled | Publishes an Atom feed of the page's dated children at the page's path plus `/feed.xml`: `true`, or the feed's settings. Needs main.json's `siteUrl`. [Details](#feeds). |
| `feed.content` | `full`, `summary` | `full` | What an entry carries; the page's full content when absent. [Details](#feeds). |
| `feed.depth` | unsigned integer | Direct children without from; unlimited with from | How many levels below `from` to look: any depth when `from` is given, only direct children when it isn't. [Details](#feeds). |
| `feed.from` | string / array of strings | Absent | Takes entries from below this path, or these paths, instead of the page's own direct children. [Details](#feeds). |
| `feed.includeUnlisted` | boolean | `false` | Also takes pages with `"listed": false`, which feeds otherwise leave out. [Details](#feeds). |
| `feed.limit` | unsigned integer | `20` | How many entries the feed holds; 20 when absent. [Details](#feeds). |
| `feed.title` | string | Site title plus page title | The feed's title; the site title plus the page's when absent. [Details](#feeds). |
| `icon` | string | Absent | A Material Design Icons name, such as `home` or `rss`, shown with the page in menus. [Details](#blogs-and-dated-pages). |
| `image` | string | Absent | The page's hero image, as an image reference: the image's directory in the image tree and its file name without extension, such as `/team/alice`. [Details](#blogs-and-dated-pages). |
| `latest` | object | Absent | Shows the newest dated pages from elsewhere in the site as tiles. [Details](#feeds). |
| `latest.depth` | unsigned integer | Unlimited | How many levels below a section to look; any depth when absent. [Details](#feeds). |
| `latest.from` | object | Required | A section's path, such as `/blog`, or a list of them. [Details](#feeds). |
| `latest.limit` | unsigned integer | `4` | How many pages to show; 4 when absent. [Details](#feeds). |
| `leftNotifications` | array of objects | Absent | Tiles in the left column below the page's content. [Details](#blogs-and-dated-pages). |
| `leftNotifications[].color` | `White`, `Black`, `Light`, `Dark`, `Primary`, `Link`, `Info`, `Success`, `Warning`, `Danger` | `Info` or `Link`, by tile | The tile's Bulma colour; `Info` or `Link` when absent, depending on the tile. [Details](#blogs-and-dated-pages). |
| `leftNotifications[].content` | string | Required | The tile's text: inline HTML, or the name of a `.md` or `.html` file in the page's directory. [Details](#blogs-and-dated-pages). |
| `leftNotifications[].image` | string | Absent | An image reference, such as `/team/alice`, shown in the tile. [Details](#blogs-and-dated-pages). |
| `leftNotifications[].title` | string | Absent | The tile's heading. [Details](#blogs-and-dated-pages). |
| `leftNotifications[].url` | string | Absent | Where the tile links to: a page's path or a full URL. [Details](#blogs-and-dated-pages). |
| `listed` | boolean | `true` | `false` publishes the page but keeps it out of menus, side tiles, feeds, the site search and the sitemap. [Details](#static-files-and-unlisted-pages). |
| `lumaEvents` | array of objects | Absent | Events hosted on Luma, shown after the page's content. [Details](#luma-events). |
| `lumaEvents[].buttonLabel` | string | Localized “Register” | The register button's text; "Register" in the site's language when absent. [Details](#luma-events). |
| `lumaEvents[].display` | `eventPage`, `registerButton`, `both` | `eventPage` | How the event is shown; `eventPage` when absent. [Details](#luma-events). |
| `lumaEvents[].end` | string | Absent | When it ends, in the same form as `start`. [Details](#luma-events). |
| `lumaEvents[].eventId` | string | Required | Luma's event ID, `evt-...`, shown in the event's embed options on Luma. [Details](#luma-events). |
| `lumaEvents[].start` | string | Absent | When it starts, for agendas and calendars, in the same form as an event's `start`. Nothing is fetched from Luma. [Details](#luma-events). |
| `lumaEvents[].timeZone` | string | Absent | The IANA time zone it happens in, such as `Europe/Amsterdam`. [Details](#luma-events). |
| `lumaEvents[].title` | string | Required | The text of the link to the event on Luma, and the embedded event page's accessible name. Required. [Details](#luma-events). |
| `noindex` | boolean | `false` | Keeps the page out of search results, the site search and the sitemap, while it stays listed in menus. [Details](#blogs-and-dated-pages). |
| `order` | unsigned integer | `4294967295` (after explicit orders) | Where the page comes among its siblings when they are ordered by `order`: lower first, then by title. [Details](#blogs-and-dated-pages). |
| `rightNotifications` | array of objects | Absent | Tiles in the right column below the page's content. [Details](#blogs-and-dated-pages). |
| `rightNotifications[].color` | `White`, `Black`, `Light`, `Dark`, `Primary`, `Link`, `Info`, `Success`, `Warning`, `Danger` | `Info` or `Link`, by tile | The tile's Bulma colour; `Info` or `Link` when absent, depending on the tile. [Details](#blogs-and-dated-pages). |
| `rightNotifications[].content` | string | Required | The tile's text: inline HTML, or the name of a `.md` or `.html` file in the page's directory. [Details](#blogs-and-dated-pages). |
| `rightNotifications[].image` | string | Absent | An image reference, such as `/team/alice`, shown in the tile. [Details](#blogs-and-dated-pages). |
| `rightNotifications[].title` | string | Absent | The tile's heading. [Details](#blogs-and-dated-pages). |
| `rightNotifications[].url` | string | Absent | Where the tile links to: a page's path or a full URL. [Details](#blogs-and-dated-pages). |
| `subTitle` | string | Absent | A line shown under the title. [Details](#blogs-and-dated-pages). |
| `summary` | string | Absent | A short description of the page for search engines, link previews, feeds and the tiles advertising it. [Details](#blogs-and-dated-pages). |
| `tags` | array of strings | Absent | The topics the page is about, such as `["accessibility", "events"]`. Each topic gets a page listing the pages tagged with it. [Details](#tags-and-topics). |
| `title` | string | Required | The page's title: its heading, and its name in menus and tiles. [Details](#blogs-and-dated-pages). |
| `updated` | string | Absent | When the page last changed meaningfully, in the same form as `date`. [Details](#blogs-and-dated-pages). |

### `images.json`

| Key | Type | Default when omitted | Explanation |
| --- | --- | --- | --- |
| `$schema` | string | Absent | The JSON Schema this file follows, so editors can complete and check it. vados itself ignores it. [Details](#editor-support). |
| `list` | array of objects | Required | The images, each published as responsive AVIF and WebP variants. [Details](#project-layout). |
| `list[].altText` | string | Required | What the image shows, for readers who can't see it. Required; `check` warns about a file name or "image of ...". [Details](#accessibility). |
| `list[].fileName` | string | Required | The image file, in the same directory as this images.json. [Details](#project-layout). |
| `list[].title` | string | Absent | The image's caption. [Details](#project-layout). |
| `title` | string | Absent | A title for the directory's images. [Details](#project-layout). |

## Luma events

A page can show events hosted on [Luma](https://luma.com) in its main area, right after its own content. Each one is
listed under `lumaEvents` in the page's `page.json`; most pages link one, but any number is fine:

```json
"lumaEvents": [
  { "eventId": "evt-AbC123", "title": "Spring jam", "display": "both", "buttonLabel": "Sign up" }
]
```

- `eventId` is Luma's event ID (`evt-...`), shown in the event's embed options on Luma.
- `title` is required: it's the text of a plain link to the event on Luma, always shown, and the accessible name of
  the embedded event page.
- `display` is `eventPage` (Luma's embedded event page, which includes registration -- the default),
  `registerButton` (a button opening Luma's registration over the page), or `both`.
- `buttonLabel` is the register button's text, defaulting to "Register" in the site's language.

An event is shown only on the page that lists it, not on pages beneath it. Luma's button script is loaded only on
pages that show a register button; pages without a Luma event make no requests to Luma. `check` reports an event
ID that isn't of the form `evt-...` or an event without a title as errors (`generate` leaves such an event off the
page), and the same event listed twice on one page as a warning. Nothing is fetched from Luma by `check` or
`generate`, so whether the event actually exists isn't checked.

An event can also say when it happens, with `start`, `end` and `timeZone` read the same way as a page's
[`event`](#events). Those are typed by hand, since nothing is fetched from Luma, and they only matter to agendas and
calendars: an event without them is shown on its page as usual and stays out of those.

## Blogs and dated pages

A page can carry a publication date in its `page.json`, and a section can list its pages by that date instead of by
`order`, so a new post appears first without renumbering anything:

```jsonc
// blog/page.json
{ "title": "Blog", "content": "posts.md", "childOrder": "dateDesc" }

// blog/my-post/page.json
{ "title": "My post", "content": "post.md", "date": "2026-10-22" }
```

- `date` is `YYYY-MM-DD`, optionally with a time (`2026-10-22T09:30`) to order posts published the same day. It's
  shown under the page's title and on the tiles advertising it, written the way the site's language writes dates
  (`22 October 2026`, `22 oktober 2026`, ...).
- `childOrder` is `order` (the default: by `order`, then title), `dateDesc` (newest first) or `dateAsc` (oldest
  first). It applies wherever the section's pages are listed: the main menu dropdown, the side menu and the side
  tiles. Undated pages come after the dated ones; pages with the same date fall back to `order`, then title.
- In a `dateDesc` section, the side tiles show the newest pages.

A page can also show the newest dated pages from elsewhere -- a home page showing the blog's latest posts, at any
depth below it (`/blog/2026/my-post`):

```json
"latest": { "from": "/blog", "limit": 4, "depth": 2 }
```

`from` is a path or a list of them; `limit` defaults to 4, and `depth` (how many levels below `from` to look) to any.
They're shown as tiles with their date, summary and image, newest first, before the page's own notifications. `check`
warns about a `from` that matches no page.

`vados page new --path /blog --title Blog --child-order date-desc` creates such a section; every `page new` beneath it
then gets today's date unless `--date` says otherwise.

`check` reports a `date` it can't read as an error (`generate` treats that page as undated), and an undated page
under a parent ordered by date as a warning.

## Feeds

A page can publish an [Atom](https://en.wikipedia.org/wiki/Atom_(web_standard)) feed of its dated children, so
readers can subscribe to a blog or news section:

```jsonc
// main.json
"siteUrl": "https://example.com"

// blog/page.json
{ "title": "Blog", "content": "posts.md", "childOrder": "dateDesc", "feed": true }
```

- `feed` is `true`, or `{ "title": "My blog", "limit": 10 }` to name the feed (default: the site title plus the
  page's) and cap its size (default 20). It's published at the page's path plus `/feed.xml`, e.g. `/blog/feed.xml`,
  or `/feed.xml` for the home page.
- It lists the page's children that have a `date`, newest first whatever their `childOrder`, each with its title,
  `summary` and full content. A feed has no time zone to go by, so dates are given as UTC.
- `siteUrl` is required: a feed is read away from the site, so every link in it is given in full. Without a usable
  one, `generate` publishes the site without feeds.
- Every page of the section links the feed in its `<head>`, where feed readers look for it, and the section's own
  page shows a "Subscribe" link in the site's language.

A feed can also draw from elsewhere, the way [`latest`](#blogs-and-dated-pages) does, for content that is nested or
unlisted:

```json
"feed": { "from": "/i", "depth": 1, "limit": 50, "includeUnlisted": true, "content": "summary" }
```

- `from` is a path or a list of them, and `depth` how many levels below it to look: any depth when `from` is given,
  and only direct children when it isn't.
- `includeUnlisted` takes pages with `"listed": false` too, which are otherwise left out of feeds.
- `content` is `full` (the default) or `summary`, for entries that carry only their `summary`. A page without one keeps
  its full content, since an entry needs one or the other.

`check` reports a feed without a usable `siteUrl`, and a `siteUrl` that isn't an absolute http(s) URL, as errors. It
warns about a feed with no entries, a `from` that matches no page and, for a feed of its own children, an undated page
it leaves out.

## Tags and topics

A page can say which topics it's about, so a post about two subjects can be found under both:

```json
"tags": ["Accessibility", "Events"]
```

- **Topic pages.** vados publishes a page per tag at `/topics/<tag>`, such as `/topics/accessibility`, listing every
  listed page with that tag as tiles: dated pages newest first, then the rest. `/topics` lists every tag with how
  many pages it has. Link to it from the menu or a [spare tile](#bulma-and-dark-mode); vados doesn't add a menu entry.
- **On the page** its tags are shown under the content, linking to their pages, in the site's language ("Topics" in
  English, "Onderwerpen" in Dutch).
- **Elsewhere** tags go into the site search, the structured data's `keywords` and feeds as Atom categories.
- **Same tag, same page.** A tag's address is lowercase, without accents and with hyphens for spaces and punctuation,
  so `Café culture` and `café-culture` are one tag, named as the first page (by path) writes it. `check` warns about
  tags written differently and about pairs like `event` and `events`, which are probably meant to be one, and about a
  tag with no letters or digits, which is left out.
- **Your own words.** `"tags": { "path": "/onderwerpen" }` in `main.json` moves the pages. A `page.json` of your own at
  the overview or a tag's path gives it a title and text; the list goes below them. The pages vados makes are
  [unlisted](#static-files-and-unlisted-pages): they stay out of menus, tiles and the sitemap, but search engines
  may index them. Unlisted pages' tags are shown on those pages, but don't make a topic page by themselves.

To tag existing pages, `vados page add-tag --source root --path /blog/my-post --tag Accessibility` adds tags without
touching the rest of the page.

## Search engines and browser tabs

Two optional `main.json` settings describe the site to search engines and browsers:

```json
"description": "A short description of the site, shown by search engines.",
"favicon": "favicon.svg"
```

- `description` becomes every page's `<meta name="description">` (and link-preview description), except on a page
  with a `summary` of its own in its `page.json`, which describes that page instead.
- Every page's `<title>` is its own title followed by the site title (`My post · My site`), so browser tabs and
  search results say whose site it is; the home page's is just the site title. `titleSeparator` changes the ` · `
  in between. Link previews get the bare page title, plus the site title as `og:site_name`.
- Link previews (LinkedIn, Mastodon, Slack, X, ...) get the page's type (`article` for a dated page), locale and,
  with a `siteUrl`, its canonical URL and an image: the page's hero `image`, or else `main.json`'s `defaultImage`
  (an image reference, like a page's). vados publishes a 1200×630 JPEG crop of every image used this way next to its
  AVIF and WebP variants (e.g. `/img/photos/batman-og.jpg`), since LinkedIn doesn't reliably show WebP or AVIF. `check` warns when
  pages have images but there's no `siteUrl` to point previews at them.
- The locale (`og:locale`) is the site `language` as `language_TERRITORY`: its region when it has one (`nl-BE` gives
  `nl_BE`), or else where the language is usually published from (`nl` gives `nl_NL`, `en` gives `en_US`, `pt` gives
  `pt_BR`). Give a region for another (`pt-PT`, `en-GB`). For a language vados knows no territory for, pages leave
  `og:locale` out and `check` warns.
- Every dated page carries [schema.org](https://schema.org/BlogPosting) structured data for search engines: a
  `BlogPosting` with its title, `summary`, date, preview image and author; the home page describes the site and its
  author. The author is `main.json`'s `"author": { "name": "...", "url": "..." }` (both optional, defaulting to the
  site title and home page), with the social links as their other profiles. A page's optional `updated` date (same
  form as `date`) becomes its modified date there and in feeds. `check` warns about a dated page without a `summary`.
- A site run by a club, network, association or company describes its author as an organization instead of a person:

  ```json
  "author": {
    "name": "Example Network",
    "type": "organization",
    "logo": "/logo",
    "parentOrganization": { "name": "Example Party", "url": "https://party.example" }
  }
  ```

  `logo` is an image reference, at least 112×112 pixels, which search engines may show with the site; with a
  `siteUrl` its `src` variant is named in full. `parentOrganization` names the larger organization it belongs to.
  `check` warns about a logo that matches no image, and about a `logo` or `parentOrganization` on a person.
- Social links carry `rel="me"`, so Mastodon can verify the site as yours (the green checkmark on your profile).
  A social link to a page of the site itself, such as `"url": "/contact"` for an envelope that opens the
  [contact form](#contact-form), opens in the same tab without `rel="me"`, isn't named as one of your profiles, and
  needs its own `icon`, `color` and `label`; `check` warns when it matches no page.
  Every page also names your fediverse handle as `fediverse:creator`, which Mastodon shows as the author under link
  previews: `main.json`'s `"fediverseCreator": "@you@instance"`, or else taken from a social link with the
  `mastodon` icon. `vados social add --source root --provider mastodon --handle you@hachyderm.io` adds such a link.
- `favicon` is a file in the source root -- SVG, PNG or ICO -- published at the site root and linked as every
  page's icon. `vados init` asks for one (leave it blank to skip). `check` warns when the file is missing; `generate` then publishes the site without an icon.

## Sitemap

With a `siteUrl`, vados publishes `/sitemap.xml`, listing every page (except unlisted ones) by its full address, to
submit in Google Search Console or Bing Webmaster Tools. A page's `<lastmod>` is its `updated` date, or else its
`date`; pages with neither get none, since search engines distrust a date that just records the build.

A `/robots.txt` allowing all crawlers is always published, so crawlers never get a 404 for it. With a `siteUrl` it
also names the sitemap. A `robots.txt` in the static directory replaces it.

## Static files and unlisted pages

Files a site needs at a fixed address -- `robots.txt`, search engine verification files, `.well-known/...`,
[`_headers`/`_redirects`](#hosting), downloads -- go in a static directory, named in `main.json`:

```json
"staticDir": "static"
```

Everything in it is published as it is, at the same path under the site root (`static/.well-known/security.txt`
becomes `/.well-known/security.txt`). The path is relative to the source root; a directory inside it isn't a page.
Pages are written after static files, so a page at the same path replaces one; `check` warns about that, and about a
`staticDir` that doesn't exist. A `.gitkeep` is never published, so it can keep an empty static directory in git;
`vados init` scaffolds `root/static/` with one and sets `staticDir` for you.

A page with `"listed": false` in its `page.json` is published in the site's layout but listed nowhere: not in menus,
side tiles, feeds or the sitemap. Search engines can still find it if something links to it.

`"noindex": true` is the opposite question: it writes `<meta name="robots" content="noindex, follow">` and leaves the
page out of the sitemap and the [site search](#site-search). That suits confirmation pages and lists not worth showing
in search results. `check` warns about a noindexed page that is still listed, which is sometimes what you want and
sometimes a mistake. The two combine for a 404 page: `root/404/page.json` with `"listed": false, "noindex": true`
publishes `404.html`, which Netlify, GitHub Pages and Cloudflare Pages serve for unknown paths. Links in it must start
with `/`, since it's served at any depth.

## Bulma and dark mode

Pages are styled with [Bulma](https://bulma.io/) 1.0, by default [compiled by vados](#the-stylesheet). Bulma follows the reader's
colour-scheme preference, so pages show its dark theme to readers who prefer one, and so does the default background
(`has-background-light-soft`). Colours a site chooses -- the navbar, notification colours, brand colours of social
icons -- stay as chosen in both themes. What sits on a chosen colour follows that colour instead of the reader's
scheme (Bulma's `theme-light` on a light colour, `theme-dark` on a dark one), so a heading in a yellow notification
stays dark, and a yellow navbar's menus stay light. No brand colour is readable on every navbar: black logos (Threads,
TikTok, Medium and email) disappear on a black navbar, and bright ones (Instagram, Spotify, WhatsApp) on the default
yellow one. `check` warns about a social icon with less than 3:1 contrast against the navbar (WCAG's minimum for
graphics), worked out from `navbarColor` and the site's [`colors`](#the-stylesheet), and suggests black (`000000`) or
white (`ffffff`) instead; give it as `color` in `menu.json` or `--brand-color` when adding/updating the link. With
`"includeDefaultCss": false` vados can't know the navbar's colour and doesn't check, and a stylesheet that sets
`--vados-nav-bg` may need other colours than the ones `check` suggests.

A page's own content sits in Bulma columns, with its left and right notifications in a two-column Bulma grid below it,
read row by row; on a phone they stack in that same order. Side by side the tiles grow to end with a taller side
column. When one column has more tiles, the cells the other is missing can hold a block of links, such as an archive,
topics or a way to subscribe:

```json
"spareTile": { "title": "More to read", "links": [{ "url": "/topics", "title": "All topics" }] }
```

It's shown on a tablet and wider, since tiles stack on a phone and leave no cell over, and needs no script. `check`
warns about a link to a page that doesn't exist. Without one, the shorter column's last tile stretches down alongside
the longer one, unless it has an image: then the stretch would look like a large empty block, so the cell stays empty. With
`"stretchSideNotification": true` in `main.json` the last side notification also grows to end with the page's content;
without it, side notifications keep their own height. A site that brings its own stylesheet in `cssFiles`, or compiles
Bulma through `package.json`, must use Bulma 1.0 or later: Bulma 0.9's tiles are no longer used, and `check` fails on a stylesheet
or dependency still on Bulma 0.x. After bumping `package.json`, run `npm run build` to rewrite the compiled CSS.

A site with a fixed palette, which isn't meant to change with the reader's preference, can opt out: `"colorScheme":
"light"` (or `"dark"`) in `main.json` pins every page to that Bulma theme with `data-theme` on `<html>`. Colours chosen
for notifications and the navbar keep their own theme either way. The theme a chosen colour carries is based on Bulma's
default colours (a light `warning` and `info`, a dark `link`), so a site that recolours these to something of the
opposite brightness gets the wrong hint on that colour and needs CSS of its own for what sits on it.

### The stylesheet

`generate` compiles the part of Bulma vados's pages use (the [list below](#compiling-only-what-vados-needs)) into one
stylesheet, publishes it as `/css/bulma.min.css` and links it from every page. Nothing is loaded from another site, so
visitors' addresses aren't sent to a CDN, and no Node.js or Sass is needed: vados carries Bulma 1.0.4 compiled by Dart
Sass, and puts in the site's colours as Bulma's Sass would; see [`assets/bulma`](assets/bulma/README.md).

Give the site's colours in `main.json`, as hex colours; those left out keep Bulma's own:

```json
"colors": { "primary": "#00796b", "link": "#1a5fb4" }
```

The names are Bulma's: `primary`, `link`, `info`, `success`, `warning` and `danger`, which also colour notifications
and the navbar (`navbarColor`). `check` fails on a colour that isn't hex (`#00796b` or `#077`), and warns about colours
set while `"includeDefaultCss": false` turns the compiled stylesheet off.

With `#00796b` as primary, the stylesheet is 580 KB, 53.3 KB with gzip, against 678 KB and 65.2 KB for all of Bulma
from jsDelivr: 18% less to download, over a connection the browser already has open. Most of what's left are Bulma's
colour variables for both themes and its colour helper classes.

To compile Bulma yourself, with other variables or modules, put your stylesheet in `cssFiles` and set
`"includeDefaultCss": false`; the [next sections](#moving-an-existing-site-to-bulma-10) show how. To keep loading all
of Bulma from jsDelivr, do the same with its address:

```json
"cssFiles": ["https://cdn.jsdelivr.net/npm/bulma@1.0.4/css/bulma.min.css"],
"includeDefaultCss": false
```

A site scaffolded by an earlier `vados init` compiles Bulma with npm. To let vados do it instead, move the `$primary`
from `sass/main.scss` to `colors.primary`, remove `/css/main.min.css` from `cssFiles` and the `includeDefaultCss` line,
delete `package.json`, `package-lock.json` and `sass/`, and drop `npm install && npm run build` from the `command` in
`netlify.toml`.

### Moving an existing site to Bulma 1.0

1. Set `"bulma": "^1.0.4"` in `package.json` and run `npm install`.
2. In `sass/main.scss`, replace `$primary: ...; @import "bulma/bulma";` by
   `@use "bulma/sass" with ($primary: ...);`. Bulma's variables are given as it is loaded now; `@import` still works
   but is deprecated. In `package.json`, build with `sass --load-path=node_modules --quiet-deps ...`.
3. Check the other variables you set. Bulma 1.0 has no `$colors` map: the named colours are `$primary`, `$link`, `$info`,
   `$success`, `$warning` and `$danger`, and `$custom-colors` adds more. Bulma's own defaults for `$link` and the
   others now apply where the old stylesheet left them out, so a tile in a colour you never styled may now show one.
   `$footer-background-color` and the other footer variables still exist, but default to colours that follow the colour
   scheme; set `--bulma-footer-background-color` in CSS to colour the footer in both.
4. Drop CSS that was written for Bulma 0.9's tiles or for vados's old mobile layout: anything on `.tile`, `.is-ancestor`,
   `.is-parent`, `#child-tiles-left`, `#child-tiles-right`, or an inline `order` on `#sub-l-*`/`#sub-r-*`. vados no
   longer emits them.
5. Run `npm run build`, then `vados check`: it fails while `cssFiles` or `package.json` still name Bulma 0.x, and warns
   about an `@import` of Bulma left in `sass/main.scss`.
6. Look at dark mode, or pin the site with `colorScheme`. Your own `$title-color` or other colour overrides apply in
   both themes.

### Compiling only what vados needs

These are the parts of Bulma that vados's templates use, in Bulma's own order, and what [its own
stylesheet](#the-stylesheet) compiles. A site that compiles its own stylesheet can load just these instead of all of
Bulma. A test keeps the list in step with the templates, so check it again when you upgrade vados:

```scss
@use "bulma/sass/themes";
@use "bulma/sass/base";
@use "bulma/sass/elements/block";
@use "bulma/sass/elements/box";
@use "bulma/sass/elements/button";
@use "bulma/sass/elements/content";
@use "bulma/sass/elements/icon";
@use "bulma/sass/elements/image";
@use "bulma/sass/elements/notification";
@use "bulma/sass/elements/title";
@use "bulma/sass/form/shared";          // these three only for the site search and contact form
@use "bulma/sass/form/input-textarea";
@use "bulma/sass/form/tools";
@use "bulma/sass/components/breadcrumb";
@use "bulma/sass/components/menu";
@use "bulma/sass/components/navbar";
@use "bulma/sass/grid/columns";
@use "bulma/sass/grid/grid";
@use "bulma/sass/layout/container";
@use "bulma/sass/layout/footer";
@use "bulma/sass/layout/section";
@use "bulma/sass/helpers/color";
@use "bulma/sass/helpers/flexbox";
@use "bulma/sass/helpers/gap";
@use "bulma/sass/helpers/spacing";
@use "bulma/sass/helpers/typography";
@use "bulma/sass/helpers/visibility";
```

Give your colours to the first one that takes them, for example `@use "bulma/sass/utilities" with ($primary: #00796b);`
before this list. Classes your own content uses need their modules added too.

## The navbar

A main menu entry with children has a normal link to its page, plus a button that opens the list of its children. The
button follows the [disclosure navigation pattern](https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/examples/disclosure-navigation/):
opening one list closes the others, `Escape` closes it and returns focus to the button, and it closes when focus leaves
it or on a click elsewhere. `Escape` also closes the burger menu. Without JavaScript the button stays hidden and
hovering or focusing opens the list. `"includeDefaultJs": false` leaves that script out, so a site doing this needs its
own.

No menu item is ever out of reach. A menu too wide for its bar wraps onto a second line, and the page moves down to stay
clear of the taller bar (that part needs the script). Open lists stay on the screen and scroll when long. A dropdown
lists up to 12 children, newest first in a section ordered by date, then ends in a link to the section;
`"menuDropdownLimit"` in `main.json` changes the number. Pages not shown there stay listed everywhere else.

Bulma's burger breakpoint, 1024px by default, is compiled into its stylesheet, so `main.json` can't set it. A long menu
that looks better with a burger on a small laptop can raise it in a [stylesheet of its own](#the-stylesheet), where
Bulma is loaded:
`@use "bulma/sass/components/navbar" with ($navbar-breakpoint: 1216px);`. vados's own rules follow whichever one you
compile.

The bar's text follows its colour, and the page you're on is marked by a bottom line and heavier text. With Bulma's
default colours every `navbarColor` reaches at least 4.5:1, in both colour schemes. A stylesheet that recolours the bar
can set these custom properties, with no need for selectors that depend on vados's markup:

| Property | What it colours | Default |
| --- | --- | --- |
| `--vados-nav-bg` | the bar and the open burger menu | Bulma's colour for `navbarColor` |
| `--vados-nav-ink` | text, icons, the burger and the dropdown buttons | what Bulma pairs with that colour |
| `--vados-nav-accent` | the line under the current and hovered item | the ink |
| `--vados-nav-hover` | the background of a hovered item | none |
| `--vados-nav-dropdown-bg` | an open list | Bulma's surface for the theme |
| `--vados-nav-dropdown-ink` | text in an open list | Bulma's strong text colour |

```css
:root { --vados-nav-bg: #4a1d96; --vados-nav-ink: #fff; }
```

vados can't see a colour compiled into your stylesheet, so when you make `$warning` deep violet, say which theme belongs
on it with `"navbarTheme": "dark"` in `main.json` (or `"light"`). Without it, the theme comes from the colour's default
brightness in Bulma. Set the properties on `:root` or `#nav-bar`. vados's inline style comes before your stylesheets, so
a rule of your own with the same weight wins.

## Site search

`"search": true` in `main.json` publishes a working search at `/search`, in the site's language, with an entry in the
main menu. It makes no outside requests, and needs only `connect-src 'self'` under a strict Content-Security-Policy.

```json
"search": { "from": ["/blog", "/agenda"], "depth": 2, "includeUnlisted": true, "menu": false }
```

- `from` limits it to pages below these, `depth` to so many levels down, and `includeUnlisted` also takes pages with
  `"listed": false`. Without them it covers every listed page. Pages with `"noindex": true` are always left out.
- `menu: false` leaves it out of the main menu. A menu entry of your own for `/search` keeps its place.
- A `root/search/page.json` of your own gives the page its title and text; the search goes below them. The page vados
  makes when you have none has `noindex`.
- The index, `/search-index.json`, holds each page's title, address, date, section and `summary`, or else the start of
  its text. It's only downloaded once someone searches. A failed download can be tried again.
- Every word must match, ignoring accents and case, so "cafe" finds "Café". Title matches come first, then the newest.
- The page says so when there's no JavaScript, and results are announced to screen readers.

## Contact form

`contact` in `main.json` publishes a contact form at `/contact`: a real HTML form that posts its fields, with no script
of vados's own.

```json
"contact": { "backend": "netlify", "fields": ["firstName", "lastName", "email", "phone", "message"] }
```

`vados contact enable --source root --backend netlify --field firstName --field lastName --field email --field phone
--field message` writes the same. Run it again to change a setting; the ones you don't give stay as they are.
`vados contact disable --source root` removes the form.

- `fields` come from a fixed list, `name`, `firstName`, `lastName`, `email`, `phone`, `subject` and `message`, shown in
  the order given, with labels and a send button in the site's language. `email` and `message` are required; the others
  are marked optional. Each field has the `autocomplete` value browsers fill it in with.
- A `root/contact/page.json` of your own gives the page its title and text, with the form below them. Without one vados
  makes the page, unlisted but not hidden from search engines. The main menu gets an entry for it, unless `menu` is
  `false` or `menu.json` already names the page. `page` puts the form somewhere else.
- After sending, visitors land on `successPage`, `/contact/thanks` by default. vados makes it, unlisted and with
  `noindex`, unless the site has its own page there.
- A hidden field that people leave empty and spam bots fill in, a honeypot, catches the simplest spam.
- The Markdown version of the page says the form is on the HTML page.
- `check` reports a `custom` form without a usable `endpoint` as an error (`generate` leaves the form off the page), and
  warns about settings for another backend, a field listed twice, `name` together with `firstName` or `lastName`, a
  noindexed form page, and a Cloudflare form without Turnstile or without its Worker set up. `--check-links` doesn't
  follow a form's `action`, since a form that posts sends data rather than linking.

**Netlify** (`"backend": "netlify"`) needs nothing else from vados: Netlify finds the form in the generated HTML by its
`data-netlify` attribute and collects what visitors send. Turn on form detection in Netlify's dashboard, under the
project's Forms settings, and deploy again; Netlify only looks for forms once it's on. Email notifications are set up
there too. `name` is the form's name in that dashboard, `contact` by default.

**Cloudflare** (`"backend": "cloudflare"`) sends each message by email from a small Worker, `worker/contact.js`, next to
the site's static files. The site must be served by a [Worker with static assets](https://developers.cloudflare.com/workers/static-assets/),
the way `vados init` sets it up for Cloudflare: Pages Functions can't use the email and rate-limiting bindings the
Worker needs, so move a Pages project over with Cloudflare's [migration guide](https://developers.cloudflare.com/workers/static-assets/migration-guides/migrate-from-pages/).
`vados init` writes the Worker and its `wrangler.jsonc`. `vados contact enable --backend cloudflare` writes the Worker
when it's missing, and prints the `wrangler.jsonc` settings to add when they aren't there yet. vados never changes the
Worker after writing it, so it's yours to adapt.

- The Worker runs only for the form's address, `/api/contact` (`endpoint` changes it), through `run_worker_first`.
  Every other request is served from the generated site as before.
- For each message it checks the honeypot, applies the rate limit (by default 5 messages a minute from one IP address,
  per Cloudflare location, so a brake rather than a guarantee), checks the Turnstile token, accepts only the form's
  fields, and emails the message to `CONTACT_TO` from `CONTACT_FROM`, with the sender as Reply-To. Visitors then land
  on the thank-you page, or on `/contact/error` when it couldn't be sent; vados makes that page too.
- Turn on [Email Routing](https://developers.cloudflare.com/email-service/) for your domain and verify the address
  messages go to. `CONTACT_FROM` must be an address on that domain.
- Make a [Turnstile](https://developers.cloudflare.com/turnstile/) widget for your domain. Its site key goes in
  `main.json` as `turnstileSiteKey`; its secret key goes in the Worker with
  `npx wrangler secret put TURNSTILE_SECRET_KEY`. Turnstile's script then loads on the form's page only, and the page
  says when JavaScript is needed. Without a key the form relies on the honeypot and rate limit.
- The rate limit's `namespace_id` in `wrangler.jsonc` must be unique within your Cloudflare account. Without the
  `ratelimits` binding the Worker skips rate limiting.
- **Costs:** the Workers free plan is enough. Sending to a verified destination address in your own account is free on
  every plan and doesn't count toward any quota. The Workers Paid plan, from $5 a month, is only needed to send to other
  addresses, with 3,000 emails a month included. Checked in Cloudflare's documentation on 2026-12-10; prices change.

**Custom** (`"backend": "custom"`) posts to a form service or an endpoint of your own, with `endpoint` as the form's
`action`. The service decides where visitors land after sending, so vados doesn't make a thank-you page unless you set
`successPage`, for a redirect to point at. Redirects take a full address, which also works for a site under a subpath,
such as a GitHub Pages project site. Some services only allow redirects on paid plans and show their own confirmation
page otherwise.

```jsonc
// Formspree, in main.json
"contact": { "backend": "custom", "endpoint": "https://formspree.io/f/abcdwxyz", "honeypotField": "_gotcha" }
// FormSubmit, with a redirect to a thank-you page vados makes, in main.json
"contact": { "backend": "custom", "endpoint": "https://formsubmit.co/your-form-id", "honeypotField": "_honey",
             "successPage": "/contact/thanks", "hiddenFields": { "_next": "https://example.com/contact/thanks" } }
// Web3Forms, in main.json
"contact": { "backend": "custom", "endpoint": "https://api.web3forms.com/submit", "honeypotField": "botcheck",
             "hiddenFields": { "access_key": "your-public-access-key" } }
```

`hiddenFields` end up in the page's HTML, so they can hold a public access key but nothing secret. Send one test
message through the service after deploying, and check both where you land and that it arrived.

Under a strict Content-Security-Policy, the form needs `form-action 'self'`, or the service's origin for `custom`. A
Cloudflare form with Turnstile also needs `https://challenges.cloudflare.com` in `script-src` and `frame-src`.

## Events

A page becomes an event with `event` in its `page.json`:

```json
"event": {
  "start": "2026-11-05T14:00:00-05:00",
  "end": "2026-11-05T15:30:00-05:00",
  "timeZone": "America/New_York",
  "attendance": "online",
  "status": "scheduled",
  "organiser": "Community group",
  "venue": "Online",
  "address": null,
  "cost": null,
  "registrationUrl": "https://example.com/register",
  "virtualUrl": null,
  "sequence": 0
}
```

Only `start` and `timeZone` are required. `attendance` is `online`, `inPerson` or `mixed`; `status` is `scheduled`,
`cancelled`, `postponed` or `rescheduled`.

- **Nothing is made up.** A detail left out shows as "not confirmed" and is left out of structured data and calendar
  files. No `cost` never means free, and no `virtualUrl` is taken from a registration link.
- **Times are checked strictly.** `start` and `end` need a UTC offset, and must be what `timeZone` really shows at that
  moment. That catches a winter offset in summer and a time a clock change skips, while either occurrence of a repeated
  autumn hour stays valid. An invalid event, including one that's missing a field or has a misspelt status, is an error
  in `check`, and `generate` leaves it off the page and publishes the rest.
- **Search engines** get schema.org `Event` data instead of `BlogPosting`. Its identity is the page's address plus
  `#event`, so keep the path when you reschedule or cancel.
- **Rich results.** Google shows an event more readily with a few more details, all optional and never guessed:

  ```json
  "event": {
    "start": "2026-11-05T19:30:00+01:00",
    "timeZone": "Europe/Amsterdam",
    "address": { "street": "Street 1", "postalCode": "1234 AB", "locality": "Utrecht", "country": "NL" },
    "organiser": "Example Network",
    "organiserUrl": "https://example.org",
    "performers": ["Alice", "Bob"],
    "cost": "Free",
    "price": 0, "currency": "EUR", "availability": "inStock",
    "validFrom": "2026-10-01T09:00:00+02:00"
  }
  ```

  An address in parts becomes a `PostalAddress`, and readers and calendars see it on one line; a text `address` keeps
  working. `price` and `currency` go to search engines only, while readers see `cost`; `check` warns when only one of
  them is given. Performers are shown under "With" and named as `performer`s. `validFrom` is when registration or
  ticket sales open; `check` warns when it's after the start.
- **Calendars:** with a `siteUrl`, each event gets a calendar file next to its page, `/agenda/jam.ics`, linked from the
  page. Raise `sequence` whenever an event changes, so subscribers take the change; `vados page set-event` does that for
  you. Serve `.ics` files as `text/calendar`, with short caching. `check` warns about events without a `siteUrl`.

A page can list events with `"agenda": true`, or `{ "from": "/events", "depth": 1, "includeUnlisted": true }`. Without
`from` it takes those below it. They're listed soonest first, and with a `siteUrl` also published as a subscribable
`calendar.ics`. [Luma events](#luma-events) that say when they are join in, linking to Luma: those on the selected pages,
and those on the agenda's own page, whatever `from` says. To keep one of its own out, leave off its `start` and
`timeZone`. Every event is in the page, and a small script hides those that have ended, with a button to show them
again, so a page cached for days stays right. Without JavaScript all of them stay visible.

## Markdown versions

Set `"markdown": true` in `main.json` to publish a Markdown alternate alongside
every HTML page. The homepage gets `/index.md`; `/blog/post` gets `/blog/post.md`.
Each HTML page links its alternate with `rel="alternate"` and `type="text/markdown"`.
This is off by default and needs no `siteUrl`; with one, the Markdown includes
the full canonical HTML URL, otherwise the site-root path.

Markdown versions contain the title, subtitle, dates, hero image, page content,
child listings, notifications, latest posts, event details, agendas and Luma links.
Navigation, footer, forms, scripts and embedded frames are omitted. Authored
Markdown keeps its formatting; HTML content becomes readable Markdown. Relative
links and image URLs resolve against the original HTML page URL, including
fragment links, so their targets remain the same. Page links continue to use HTML.

Unlisted and `noindex` pages also get alternates: these settings control discovery,
not access. A Markdown alternate does not carry HTML's robots meta tag; apply an
`X-Robots-Tag: noindex` hosting header to its `.md` URL if it must stay out of
search results. Markdown alternates are not added to the XML sitemap.

Generated Markdown replaces static files at the same path, which `vados check`
reports. Configure your host to serve `.md` as `text/markdown; charset=utf-8`.
For example, in a Netlify or Cloudflare Pages `_headers` file:

```
/*.md
  Content-Type: text/markdown; charset=utf-8
```

`/llms.txt` is not generated.

## Checking links

`vados check --output public` or `vados generate --check-links` check the generated site itself, which catches what
source checks can't, such as mistakes in hand-written HTML:

- links to pages on the site, including absolute ones using `siteUrl`, resolved the way hosts do (`/agenda` is
  `agenda.html`, even with an `agenda/` directory next to it)
- `#fragments`, which must exist as an `id` on the target page
- images and `srcset` entries, stylesheets and scripts, and files named by `url()` in CSS
- every address in `sitemap.xml`

Problems are errors, naming the page and the target. Other sites aren't contacted unless you ask, because their
availability shouldn't block a build. A directory that can't be read is an error, so a mistyped path doesn't pass.

`--external` asks them too, each site one request at a time. Problems are only ever warnings, and only a clear "not
there" (404, 410) or no answer at all counts, since many sites refuse anything that isn't a browser. Addresses on private
networks are skipped, also through a redirect, so that content can't make your machine call its own network. Building vados
with `--no-default-features --features highlight` leaves this out, along with its HTTP client.

Plain `vados check` needs no build, and warns about links in your content to pages that don't exist. It only looks at
addresses starting with `/` without a file extension, since a file could be something `generate` writes, and it knows
your static files.

## Page weight

Static pages with hardly any script are light, but images add up quickly. `vados check --output public --weight`
shows what a first visit to each page of a site already generated there downloads, heaviest first:

```
     total       html        css         js     images      fonts      other third-party  page
  648.4 kB    10.1 kB          -     1.6 kB   636.7 kB          -          -           0  /photos/2026
  248.3 kB     9.6 kB     4.0 kB     1.6 kB   233.2 kB          -          -           1  /tech/2026/replace-the-newsroom
  ...

41 page(s): median 153.8 kB, heaviest 648.4 kB (/photos/2026)
estimated CO2e per visit: median 0.02 g, heaviest 0.10 g (Sustainable Web Design model v4, ...)
not weighed, from another site: https://www.youtube-nocookie.com/embed/s8nC8lIAcB8 (1 page(s))
```

How to read it:

- **A first visit, with an empty cache.** The HTML, its stylesheets and what they point at (fonts, background
  images), its scripts, its favicon and every image on the page, the lazy ones too, since a reader scrolling through
  the page fetches them. Shared files such as the stylesheet count on every page, so a page's number is what a visitor
  arriving there downloads. Later pages of the same visit cost less, because the browser keeps what it already has.
  Links, feeds, the search index and anything a script fetches later don't count.
- **Text counts compressed.** HTML, CSS, JavaScript and SVG count at the size gzip compresses them to, as Netlify,
  Cloudflare and most hosts send them (Brotli does a little better). Images and fonts are compressed already and count
  as they are.
- **Images as a phone picks them.** Of an image with several sizes, the one a browser picks on a phone 412 CSS pixels
  wide at 1.75 device pixels per CSS pixel (Lighthouse's mobile setting) counts, and AVIF where vados offers it, as
  current browsers support it. A wide screen at the same density fetches larger variants of a page's main image, a
  phone at 3x larger ones still.
- **Other sites are counted, not weighed.** vados never contacts them, so a YouTube video, a Luma embed or Mermaid
  from jsDelivr shows up as a third-party request, and its address is listed below the table. These are often the
  heaviest part of a page: an embedded video player alone is several hundred kB.
- **Files that aren't there** aren't weighed either, and are listed, such as a stylesheet your host compiles after
  `generate`. The link check reports them too.
- **The CO2e estimate** uses the [Sustainable Web Design model](https://sustainablewebdesign.org/estimating-digital-emissions/),
  version 4: 0.3 kWh per GB transferred across data centres, networks and devices, at the global average of 494 g
  CO2e per kWh, so about 0.15 g per MB, every visitor counted as new. It is an estimate from the bytes alone, not a
  measurement of your site: a green host or a reader on a laptop on solar power changes the real number, while the
  model gives a fair way to compare pages and to see a change.

With `"pageWeightBudget": 500000` in `main.json`, `check --output` and `generate --check-links` warn about every page
that weighs more than 500 kB, without `--weight` too. It is a warning, never an error, so a heavy page doesn't stop a
build. For scale: the HTTP Archive's median page on a phone weighed over 2 MB in 2024, while the median page of the
vados blog, photo pages included, weighs about 150 kB.

To make a page lighter: fewer or smaller images on it (each image in `images.json` is published in several sizes, so
the source size matters less than how many images a page shows), a picture or link in place of an embedded video, and
no extra `jsFiles` or `cssFiles` a page doesn't need.

## Faster navigation

Moving to another page of a vados site is an ordinary page load, made quicker and smoother by two browser features
that need no script. Browsers without them load pages as before.

- **Speculation Rules.** Every page carries a `<script type="speculationrules">` that has the browser fetch a page of
  the site in the background once the reader holds the pointer over a link to it for a moment, or starts pressing
  it, so the page is usually there by the time the click lands. Chrome and Edge support them. Only the page itself is
  fetched (a prefetch): its images and scripts load as usual once it opens, and none of its scripts run before then,
  so a hover never loads Mermaid, a Luma checkout or an embedded video. A hover that doesn't end in a click costs that
  page's HTML, typically about 10 kB.
- **View transitions.** Moving between pages of the site cross-fades instead of flashing white, through
  `@view-transition { navigation: auto; }` in vados's inline style. Readers who ask their system for reduced motion
  get the ordinary page change. Chrome, Edge and Safari support it.

Links that are never fetched ahead: those to other sites, to a path ending in a file extension (feeds, calendar
files, Markdown versions, images and other downloads; vados's pages have none), to the contact form's endpoint, and
links marked `download`, `rel="nofollow"` or `class="no-prefetch"`. The browser fetches an address when any link to
it qualifies, so marking one link doesn't stop the fetch when another link on the page leads to the same address.

`"speculationRules": false` and `"viewTransitions": false` in `main.json` turn them off, each on its own. A strict
Content-Security-Policy needs `'inline-speculation-rules'` in `script-src` for the rules, or a hash of them: they're
the same on every page of a site. Without either, the browser ignores them and reports the policy violation, and
pages work as without them.

## Hosting

`generate` writes plain files, so any static host can serve them. These are the two vados sites run on.

**Cloudflare Workers:** `vados init`, told the site goes on Cloudflare, writes a `wrangler.jsonc` that serves
`public/` as a [Worker with static assets](https://developers.cloudflare.com/workers/static-assets/). Build, then run
`npx wrangler deploy`; the first deploy creates the Worker, and the domain goes under its Settings, Domains & Routes.
A [contact form](#contact-form) on Cloudflare needs this rather than Pages. Workers custom domains need the domain's
DNS on Cloudflare.

**Cloudflare Pages:** build wherever you like and upload the result:

```
npx wrangler login
npx wrangler pages project create my-site --production-branch main
vados generate --source root --img-source imgroot --destination public --check-links
npx wrangler pages deploy public --project-name my-site
```

Pages rather than Workers static assets suits a domain whose DNS isn't on Cloudflare, since Workers custom domains need
Cloudflare-managed nameservers. Point a CNAME at the project's `pages.dev` address and add the domain under the project's
custom domains. If `pages project create` hands you over to Workers and fails, add `--force`.

**Netlify:** connect the repository. The `netlify.toml` from `vados init` downloads the vados release binary, checks it
against the release's checksum and builds the site. No Rust toolchain is installed. It uses the version set as
`VADOS_VERSION` in its `[build.environment]`, which is the version that scaffolded the site, so a new vados release
can't break a deploy. To upgrade, change that line. A site that installs vados with `cargo install` can switch to the
same download: copy the `command` and `VADOS_VERSION` from a freshly scaffolded `netlify.toml`.

Both serve `/agenda` from `agenda.html` and `/404.html` for a missing path, including nested ones, and read a `_headers`
and `_redirects` file from the site root. Put those in your static directory:

```
/*
  X-Content-Type-Options: nosniff

/agenda/*.ics
  Content-Type: text/calendar; charset=utf-8
  Cache-Control: no-cache
```

Some things to know, the first two of which `check` warns about, in the static directory and in `--output`:

- **No comment lines in `_headers`.** A `#` line made every request on Cloudflare Pages answer an empty 404 when we
  tested it on 2026-10-30.
- **A header value is limited to about 2,000 bytes** on Cloudflare, which a Content-Security-Policy listing many hashes
  can reach.
- **Rules combine rather than override** on Cloudflare Pages, so a general `Cache-Control` plus a specific one sends both.
- **A strict Content-Security-Policy needs hashes** of the inline `<style>` and any JSON-LD on each page. vados doesn't
  generate these: compute them from the built pages, in a step after `generate`, and rerun it whenever vados changes.
  The speculation rules need `'inline-speculation-rules'` in `script-src` instead; see [Faster navigation](#faster-navigation).
- **Calendar files need that `Content-Type`** for calendar apps to subscribe, which is what the example above is for.

## Code blocks

Fenced Markdown code blocks that name a language (```` ```rust ````, ```` ```python ````, ...) are highlighted when the
site is generated: no script, and they read the same without one. Blocks without a language, in one vados doesn't
know, or indented stay plain, as does inline code. The colours (GitHub's light theme, and base16 Ocean in Bulma's dark
theme, each adjusted where needed to stay readable on Bulma's code background in that theme) come from `/css/vados-highlight.css`, which only pages with highlighted code
load. `"codeHighlight": false` in `main.json` turns it off. Building vados with `--no-default-features` leaves the
highlighter out, about 1 MB of the binary.

## Diagrams

A fenced `mermaid` block in Markdown becomes a diagram in the reader's browser:

````markdown
```mermaid
flowchart LR
    accTitle: Publishing a site
    accDescr: Markdown passes through vados to become a website.
    Markdown --> vados --> Site
```
````

Give each diagram an `accTitle` or `accDescr` (preferably both) so Mermaid can
label its SVG for assistive technology. See [Mermaid's accessibility syntax](https://mermaid.js.org/config/accessibility.html).
`vados check` warns about missing alternatives and empty diagrams. It doesn't
validate diagram syntax; an invalid diagram stays visible as source code.

Diagrams work in page content, Markdown notifications and the footer. Only pages
showing one load the loader and Mermaid. Without JavaScript, or if loading or
rendering fails, the source remains readable. Wide diagrams scroll within their
column. Mermaid follows the reader's light/dark preference, `colorScheme`, and a
notification's `.theme-light` or `.theme-dark`, and updates on preference changes.
Diagram colours use Mermaid's default and dark themes; authored colours and all
Mermaid diagram types are not covered by the code highlighter's 4.5:1 contrast
guarantee. Check the colours of your diagrams before publishing.

`"mermaid": false` in `main.json` leaves the blocks as ordinary code and makes
`check` warn that diagram rendering is disabled. This is independent of
`codeHighlight`. HTML content is left alone. Atom feeds keep ordinary Mermaid
code blocks, and Markdown alternates keep the diagram source.

By default, diagram pages import Mermaid **12.4.1** from jsDelivr. Visitors to those
pages make requests to that CDN, which receives their IP address. To self-host,
copy the Mermaid npm package's complete `dist` directory (including its chunks)
into `staticDir`, for example `root/static/vendor/mermaid`, then set:

```json
"mermaidScript": "/vendor/mermaid/mermaid.esm.min.mjs"
```

The override must be an absolute HTTP(S) module URL or a root-relative file path
that exists in `staticDir`; `check` reports invalid or missing paths as errors.
The module must export the Mermaid API as its default export. A strict
Content-Security-Policy needs `script-src` to allow the module and its chunks
(`'self'` when self-hosted, `https://cdn.jsdelivr.net` for the default), plus the
styles used by Mermaid's SVGs. The local loader is `/js/vados-mermaid.js`.
No Node.js or browser is needed to generate a site.

## Icons

Icons -- on menu entries (`icon` in `menu.json` and `page.json`), social links, breadcrumbs and the side menu -- are
[Material Design Icons](https://pictogrammers.com/library/mdi/) names (`home`, `github`, `rss`, ...), drawn inline as
SVG in the colour of the surrounding text, and `list` is short for `format-list-bulleted`. Pages load no icon font.
The bundled set also includes `bluesky`, `threads`, `tiktok`, `discord`, `codeberg`, `medium`, `telegram` and
`signal-messenger` from [Simple Icons](https://github.com/simple-icons/simple-icons) (CC0; see
[icon sources](assets/mdi/README.md)). `signal` itself remains MDI's signal-strength icon.
`check` warns about a name that isn't in the set,
suggesting close ones when there are any; that icon is then left out, with no gap where it would have been. Content that uses the font's own classes (`<span class="mdi mdi-github">`) needs its
stylesheet in `cssFiles`.

## Accessibility

Every published page declares the site's language (`main.json`'s `language`, defaulting to `en`) on its root
element, offers a skip-to-content link and marked-up navigation/main/footer landmarks, and gives every icon-only
control (social links, the menu toggles, the [dropdown buttons](#the-navbar)) an accessible name -- a social link's is
its provider's own name, or an explicit `--label` for one vados doesn't recognise. Every declared image requires alternative text; `check` flags
one that doesn't.

A page's title is its one `<h1>`, and the titles of its tiles and Luma events are `<h2>`s under it, so headings
outline the page for search engines and for screen-reader users jumping between headings. Start a page's own content
at `##` (or `<h2>`): `check` warns about a `#` heading or `<h1>` in it, since that would make a second one.

`check` also warns about common problems in what you write, in pages' content, tiles and the footer. They are
warnings, so a site still builds:

- **Vague link text.** Screen-reader users often list a page's links, out of context, so a link's text should say
  where it goes. `check` warns about links reading "click here", "read more", "here", "link", "more" and the like (in
  English, Dutch, German, French and Spanish, ignoring case and surrounding punctuation such as "»"), and about links
  with no text at all: no words, no `aria-label`, no image with alternative text in them. A link whose `aria-label`
  names the destination passes, whatever its visible text.
- **Skipped heading levels.** Headings go down one level at a time: `##` followed by `####` makes screen-reader users
  look for the missing `###`. Content right below the page title starts at `##`, and a tile's content below its title
  at `###`. Going back up any number of levels is fine.
- **Tables without header cells.** A `<table>` with no `<th>` leaves screen readers unable to say which column a cell
  is in. Markdown tables always have a header row.
- **Alternative text that says nothing**, in `images.json` and in images in content: a file name (`IMG_1234.jpg`,
  `photo.png`), a camera's file name (`DSC_0042`), just "image" or "photo", or a description starting with "image of",
  "picture of" or "photo of" (or "foto van", "Bild von", "photo de", "imagen de"), which screen readers already
  announce. An empty `alt=""` in content marks a decorative image and is left alone.
- **Social icons that hardly stand out from the navbar**; see [Bulma and dark mode](#bulma-and-dark-mode).
- **Very long sentences and paragraphs**; see [Readability](#readability).

The text vados adds itself -- the skip link, the names of the navigation landmarks and menu toggles, event details, the
site search and a Luma register button's default label -- follows the site language. It's available in English, Dutch, German, French and
Spanish (matched on the language alone, so `nl-BE` gets Dutch); for any other language it falls back to English and
`check` warns about it.

### Readability

Accessibility is more than screen readers. Readers with dyslexia or ADHD, autistic readers and readers in a second
language all do better with text that is easy to scan. vados helps with that without any script in the browser:

- **Reading time.** With `"readingTime": true` in `main.json`, dated pages show how long they take to read after
  their date, such as "12 March 2026 · 4 min read", on the page itself and on the tiles and side notifications that
  link to it. It counts the words of the page's content at 200 a minute, a bit below the average adult's pace so it
  also holds for slower readers, rounded up. The text follows the site language.
- **Comfortable typography.** With `"comfortableTypography": true`, the text of a page's own content -- paragraphs,
  lists, quotes and headings, not images, tables or code -- runs at most about 70 characters wide, with lines 1.6 times
  the font size apart and more space between paragraphs and list items. It is part of the inline style, so it works
  with your own stylesheet too, and like the rest of vados's styling it is in `rem`/`em`, so it follows the reader's
  font size.
- **Long sentences and paragraphs.** `check` warns about a sentence of more than 40 words and a paragraph of more than
  150, in pages' content and tiles, naming how long it is and how it starts. Plain-language guides advise 15 to 25
  words a sentence on average, so only the sentences far past that are flagged. Sentence ends take the site language's
  common abbreviations into account (English, Dutch, German, French and Spanish), such as "e.g.", "bijv.", "z.B.",
  "p.ex." or "p.ej.", and initials. Lists, table cells and lines ended by a line break count on their own; code blocks
  don't count.

Beyond that, plain language helps most: short sentences, one idea per paragraph, common words, headings that say what
follows, lists for steps and options, and explaining a term the first time it's used. vados doesn't score readability
(that needs dictionaries or language models per language), so read your text back, or have someone else read it.

## Developing vados

`cargo test` covers everything that doesn't need a browser. `tests/browser` drives real Chromium over generated sites
for layout, keyboard use, scripts and colours, compiling its stylesheet from the [module list](#compiling-only-what-vados-needs):

```
cargo build
cd tests/browser
npm ci
npx playwright-core install chromium   # or set BROWSER_PATH to a browser you have
npm test
```

After changing a configuration struct or its doc comments, which become the schemas' descriptions, rewrite `schemas/`
with `VADOS_UPDATE_SCHEMAS=1 cargo test --lib schemas`; without it, that test fails while they're out of date.

Dependabot opens weekly pull requests for the Rust crates, the browser tests' npm packages and the GitHub Actions,
one grouped pull request per ecosystem for minor and patch updates and a separate one for each major update. A Bulma
update runs the browser tests against the module list above; a new Bulma minor or major may need that list updated.
The audit workflow runs `cargo deny check advisories licenses` weekly and whenever `Cargo.lock`, `Cargo.toml` or
`deny.toml` changes: it fails on a RustSec advisory or on a dependency licence missing from `deny.toml`'s allow-list.
Run the same command locally after `cargo install cargo-deny`.

To release, set the new `version` in `Cargo.toml`, rename the changelog's "Unreleased" heading to
`## <version> - <date>`, and push a `v<version>` tag. The release workflow checks the tag against `Cargo.toml`, builds
and tests the Linux binaries, and publishes them with that changelog section as the release notes. A version such as
`0.6.0-rc.1` becomes a pre-release, using "Unreleased" if it has no section of its own. Publishing to crates.io stays
a manual `cargo publish`.

## Examples

These sites use vados:

- [Neurodiversity news](https://neurodiversity.gklijs.tech) and
  [Neurodiversiteit nieuws](https://neurodiversiteit.gklijs.tech).
- [Basic income news](https://basic-income.gklijs.tech) and
  [Basisinkomen nieuws](https://basisinkomen.gklijs.tech).

These four news sites are deployed to Cloudflare Pages; their content, themes and
build scripts are in [swamp_sites](https://github.com/gklijs/swamp_sites).

[Bass adventures](https://bass.gklijs.tech) is a personal learning log hosted on
Netlify, with source in [vados_bass](https://github.com/gklijs/vados_bass).

## License

This project is licensed under MIT license ([LICENSE-MIT](LICENSE-MIT) or (http://opensource.org/licenses/MIT)

vados includes Bulma, compiled, MIT licensed by Jeremy Thomas (see [`assets/bulma/LICENSE`](assets/bulma/LICENSE)),
and the icon sets described in [icon sources](assets/mdi/README.md).

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in Vados by you shall be
MIT licensed as above, without any additional terms or conditions.
