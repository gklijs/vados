# Open issue implementation plan

Only open work lives here. Finished work is in `CHANGELOG.md`, the pull
requests and git history; the full plan up to #111, with every decision and
validation note, is `git show a377a54:PLAN.md`.

## Roadmap (2026-12-21)

Chosen by the maintainer from a top-10 list, in this order. Not doing: a
`serve`/watch command and drafts or scheduled posts (simplicity first).

1. [x] Structured data (#99, #98, #100): PR #104.
2. [x] Tags and topic pages (#105): PR #112.
3. [x] Self-hosted Bulma (#106): PR #113.
4. [x] AVIF variants in `<picture>` (#107): PR #114.
5. [x] More accessibility checks (#108): PR #115.
6. [x] Readability help (#109).
7. [x] Page weight report and budget (#110): PR #117.
8. [x] Speculation rules and view transitions (#111).

## Hardening, maintainability and docs (2026-12-23)

Items 1-4 of a top-5 review the maintainer asked for (5, macOS and Windows
release binaries, skipped). Branch `hardening-and-docs`, uncommitted; no
issue numbers yet.

1. Mermaid integrity
   - [x] `scripts/mermaid-integrity.py` hashes Mermaid's ESM build (entry
     and all 109 chunks, checked to be everything it can import) from the
     npm tarball, itself checked against the registry's sha512; with
     `--check-cdn` it confirmed jsDelivr serves the same bytes. Output:
     `assets/mermaid/integrity.txt`.
   - [x] Pages loading the default `mermaidScript` get an inline
     `<script type='importmap'>` with an `integrity` entry per file (single
     quotes for the minifier). A custom `mermaidScript` gets none. Not the
     single-file `mermaid.min.js` with plain SRI: 5.7 MB against the ESM
     build's lazily loaded chunks.
   - [x] Found: with a hash in `script-src`, Chromium no longer accepts
     `'inline-speculation-rules'` alone; documented under Hosting.
   - [x] Tests: unit (version match, every URL hashed, none for custom
     scripts), integration (minified page keeps the import map), browser
     (real files via the CDN URL render under a strict CSP with the hashes;
     a changed entry module or chunk is refused and the source stays).
2. CI and release supply chain
   - [x] `ci.yml` token limited to `contents: read`.
   - [x] Every action pinned to a commit SHA with its version in a comment
     (Dependabot updates both); `dtolnay/rust-toolchain` pinned to a master
     commit with `toolchain:` as an input.
   - [x] Release archives get a build provenance attestation
     (`actions/attest-build-provenance`); README shows `gh attestation verify`.
3. Maintainability
   - [x] `config_files.rs` split into `config_files/{main_json, page_json,
     menu_json, images_json, contact}.rs`, re-exported so paths stay;
     schemas unchanged.
   - [x] `check`'s finding types moved to `check/findings.rs`. The 470-line
     `check()` itself is left for a separate refactor.
   - [x] `vados.allium` had 21 parse errors (a wrapped `if` expression and a
     two-variable `for`); earlier notes said "no allium findings" because
     `findings` is empty while `diagnostics` was not. Fixed; CI's new
     `spec` job fails on errors. Four warnings remain (external entities
     without a governing spec, `requested` statuses of `GenerationRun` and
     `MenuLinkChangeRun`), for the maintainer to judge.
   - [x] This file pruned to open work.
4. Documentation site built with vados (maintainer's choices: tables and
   heading ids for every site; hosting on Cloudflare Workers)
   - [x] vados: `content/extensions.rs` parses Markdown with GitHub tables
     and gives every heading a GitHub-style id (`-1`, `-2` for repeats);
     tables sit in a `.vados-table` box that scrolls, code in them wraps
     except in the first column. Same parser for `check`. Unit and
     integration tests (ids, tables, link check accepts `#anchors`, no
     table-header warning); `MarkdownTablesAndHeadingIds` in the spec.
   - [x] `site/root`: the README split into 12 pages (getting started,
     commands, configuration, six guides, developing); `#anchor` links
     rewritten to `/page#anchor`, all resolving under `--check-links`.
     `check`: 0 errors, 25 long-sentence/paragraph warnings in the moved
     prose, left as they were.
   - [x] Tests that read the README (configuration reference, JSON examples
     in two tests, Bulma module list, `tests/browser/bulma.mjs`) read the
     docs via `src/docs.rs`. The `socials[].url` schema description no
     longer says "see the README".
   - [x] README cut to intro, installation, start and licence, linking to
     <https://vados.gklijs.tech>.
   - [x] `site/wrangler.jsonc` (Pages project `vados-docs`) and
     `.github/workflows/docs.yml`: build and link-check on every push and
     PR; `wrangler pages deploy --branch main` from `main`.
   - [x] Custom domain `vados.gklijs.tech` (owner's choice). Pages rather
     than Workers: gklijs.tech's DNS is Netlify DNS (NS1, with Netlify
     sites and Titan mail), and Pages takes a CNAME from outside
     Cloudflare, so the domain doesn't move.
   - [ ] Maintainer: create the Pages project once
     (`npx wrangler pages project create vados-docs --production-branch
     main`); secrets `CLOUDFLARE_API_TOKEN` (Account, Cloudflare Pages:
     Edit) and `CLOUDFLARE_ACCOUNT_ID`; after the first deploy, add
     `vados.gklijs.tech` under the project's Custom domains, then
     `CNAME vados -> vados-docs.pages.dev` in Netlify DNS.

- [x] Locally: fmt, Clippy `-D warnings` (both feature sets), full Rust
  suite, browser tests with `/snap/bin/chromium`.
- [x] Locally also: 1006 of 1006 browser checks, the Worker tests, the docs
  site generated with `--check-links`.
- [ ] Not run locally: the 1.88.0 check, the release workflow (attestation),
  the `spec` and docs jobs on GitHub, the first deploy; CI.
- [ ] Maintainer commit, push, PR; CI.

## Follow-ups

Collected from the finished sections; none is scheduled.

- [ ] `timeRequired` in structured data (#109).
- [ ] A switch to turn AVIF off, or keeping the image cache between Netlify
  builds; ravif's `asm` feature is faster but needs nasm (#107).
- [ ] Drop Bulma rules for classes no generated page uses (`themes` and
  `helpers/color` are two thirds of the size) (#106).
- [ ] A feed per tag (#105).
- [ ] Feature removal commands (Luma events, feeds, agendas, search, page
  event and image attachments) and page deletion with child-page and
  incoming-link safeguards (#60).
- [ ] Offer the schemas to SchemaStore (needs path patterns, since
  `main.json`, `menu.json` and `page.json` are common names) (#62).
- [ ] Contact form: confirm the `ratelimits` binding on Workers Free; check
  Turnstile's `hostname` in the Worker (#93).
- [ ] vados-swamp (separate repository): `add-tag`/`remove-tag` and
  `page new --tag`, the `page set-event` flags, a `contact` method, the
  newer social provider list, and the #60 commands.
- [ ] Maintainer checks still open in the old plan, possibly done since:
  proneurodiversiteit.nl on 0.7.0 and its Cloudflare contact form with real
  email, Turnstile and rate limit; one test submission through a `custom`
  provider and a Netlify form.
