Canonical: https://vados.gklijs.tech/developing

# Developing vados

## Developing vados

`cargo test` covers everything that doesn't need a browser. `tests/browser` drives real Chromium over generated sites
for layout, keyboard use, scripts and colours, compiling its stylesheet from the [module list](/guides/look-and-feel#compiling-only-what-vados-needs):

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
update runs the browser tests against the [module list](/guides/look-and-feel#compiling-only-what-vados-needs); a new Bulma minor or major may need that list updated.
The audit workflow runs `cargo deny check advisories licenses` weekly and whenever `Cargo.lock`, `Cargo.toml` or
`deny.toml` changes: it fails on a RustSec advisory or on a dependency licence missing from `deny.toml`'s allow-list.
Run the same command locally after `cargo install cargo-deny`. The workflows pin each action to a commit, with its
version in a comment, and Dependabot's updates move both.

To move the default Mermaid to another release, change `DEFAULT_SCRIPT` in `src/mermaid.rs` and the `mermaid` version
in `tests/browser/package.json` together, then rewrite the integrity hashes from the npm package with
`python3 -I scripts/mermaid-integrity.py <version> --check-cdn`. A unit test fails while the hashes belong to another
version, and the browser tests load the new files through the hashes.

To release, set the new `version` in `Cargo.toml`, rename the changelog's "Unreleased" heading to
`## <version> - <date>`, and push a `v<version>` tag. The release workflow checks the tag against `Cargo.toml`, builds
and tests the Linux binaries, and publishes them with that changelog section as the release notes. A version such as
`0.6.0-rc.1` becomes a pre-release, using "Unreleased" if it has no section of its own. Publishing to crates.io stays
a manual `cargo publish`.

## This documentation

These pages are a vados site in [`site/`](https://github.com/gklijs/vados/tree/main/site) of the repository, so a
change to vados's behaviour updates them in the same pull request. Some tests read them: the configuration reference
must list every key the schemas accept, the look and feel guide every Bulma module the templates need, and every JSON
example must validate. To look at them locally:

```
cargo build
target/debug/vados generate --source site/root --img-source site/imgroot --destination site/public --check-links
```

The docs workflow does the same for every push and pull request, and on `main` deploys `site/public` to the
`vados-docs` Cloudflare Pages project (`site/wrangler.jsonc`), served on the custom domain `vados.gklijs.tech`. The
domain's DNS stays where it is: a `CNAME vados → vados-docs.pages.dev` record is all it needs. The deploy needs two
repository secrets, `CLOUDFLARE_API_TOKEN` (a custom token with the account permission Cloudflare Pages: Edit) and
`CLOUDFLARE_ACCOUNT_ID`, and the project has to exist; create it once with
`npx wrangler pages project create vados-docs --production-branch main`.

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


## [Commands](</commands>)

## [Configuration reference](</configuration>)

## [Guides](</guides>)
