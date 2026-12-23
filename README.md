# Vados

vados is a static site generator for people who want to maintain a personal site,
blog or event calendar with Markdown content and small JSON configuration files.
It builds HTML pages from a directory tree, styled with [Bulma](https://bulma.io/).

Sites get responsive AVIF and WebP images, accessible navigation, link-preview metadata and
a dark mode that follows the reader's preference. Image descriptions are required;
keyboard navigation and screen-reader behaviour are covered by browser tests.

**Documentation: [vados.gklijs.tech](https://vados.gklijs.tech)**, built with vados itself from [`site/`](https://github.com/gklijs/vados/tree/main/site).

- [Get started](https://vados.gklijs.tech/getting-started) with an interactive scaffold, and learn the [commands](https://vados.gklijs.tech/commands).
- Publish [dated posts](https://vados.gklijs.tech/guides/writing#blogs-and-dated-pages), [topic pages](https://vados.gklijs.tech/guides/writing#tags-and-topics), [Atom feeds](https://vados.gklijs.tech/guides/writing#feeds) and [site search](https://vados.gklijs.tech/guides/search-and-contact#site-search).
- Share [events and calendars](https://vados.gklijs.tech/guides/events), or embed [Luma events](https://vados.gklijs.tech/guides/events#luma-events).
- Generate [Markdown versions](https://vados.gklijs.tech/guides/writing#markdown-versions), [highlight code](https://vados.gklijs.tech/guides/writing#code-blocks) and render [diagrams](https://vados.gklijs.tech/guides/writing#diagrams).
- [Check configuration and links](https://vados.gklijs.tech/guides/publishing#checking-links) before publishing, and [host](https://vados.gklijs.tech/guides/publishing#hosting) the result anywhere.
- Find every setting in the [configuration reference](https://vados.gklijs.tech/configuration).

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

`vados init` asks a few questions and scaffolds a deployable project into the current directory: a `root/` source
tree, an `imgroot/` image tree, and the files for Netlify or Cloudflare. From there:

```
vados check --source root --img-source imgroot                       # validate before publishing
vados generate --source root --img-source imgroot --destination public  # publish the site
```

The [documentation](https://vados.gklijs.tech/getting-started) explains the project layout and editor support, and
[developing vados](https://vados.gklijs.tech/developing) covers its tests and releases.

## License

This project is licensed under MIT license ([LICENSE-MIT](LICENSE-MIT) or (http://opensource.org/licenses/MIT)

vados includes Bulma, compiled, MIT licensed by Jeremy Thomas (see [`assets/bulma/LICENSE`](assets/bulma/LICENSE)),
and the icon sets described in [icon sources](assets/mdi/README.md).

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in Vados by you shall be
MIT licensed as above, without any additional terms or conditions.
