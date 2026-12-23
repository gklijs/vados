Canonical: https://vados.gklijs.tech/getting-started

# Installation and setup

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

Releases after 0.7.0 also give each archive a signed build provenance attestation, which shows it was built by this
repository's release workflow. With the [GitHub CLI](https://cli.github.com/):

```
gh attestation verify $archive --repo gklijs/vados
```

To compile it instead, which needs a fairly recent stable Rust toolchain (see `rust-version` in `Cargo.toml`):

```
cargo install vados
```

## Getting started

`vados init` scaffolds a fresh, deployable project into the current directory: a `root/` source tree (`main.json`,
`menu.json`, a home `page.json`, an empty `static/` directory for [static files](/guides/writing#static-files-and-unlisted-pages)),
an `imgroot/` image tree, and the deployment files for where the site will be hosted: a `netlify.toml` that builds and deploys on Netlify with no further
setup, or a `wrangler.jsonc` for a [Cloudflare Worker](/guides/publishing#hosting) serving the site. It asks a few questions
interactively (site title, home intro, primary color for [the stylesheet](/guides/look-and-feel#bulma-and-dark-mode), footer text, site language, an optional favicon file to copy in,
an optional site URL, social handles, the host, and whether to add a [contact form](/guides/search-and-contact#contact-form)) and refuses to run
if anything it would create already exists.

```
vados init
```

From there:

```
vados check --source root --img-source imgroot                       # validate before publishing
vados generate --source root --img-source imgroot --destination public  # publish the site
```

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
  rav1e encoder, which takes about 4 CPU seconds for a small photo's widths and about 20 for a large one, where WebP
  needs a few tenths. vados spreads that over every core (see `--jobs`), but a first build of a site with many photos
  still takes much longer. The 12 photos in vados's own test site take 8 seconds on 22 threads. A blog with 26 large
  photos takes 41 seconds, against 3 without AVIF. Later builds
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
in [`schemas/`](https://github.com/gklijs/vados/tree/main/schemas). Editors that understand JSON Schema (VS Code, the JetBrains IDEs, Zed, Neovim with a JSON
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


## [Configuration reference](</configuration>)

## [Guides](</guides>)

## [Developing vados](</developing>)
