# Open issue implementation plan

## Roadmap (2026-12-21)

Chosen by the maintainer from a top-10 list, in this order. Not doing: a
`serve`/watch command and drafts or scheduled posts (simplicity first).

1. [x] Open issues #99, #98, #100 (structured data): PR #104, merged.
2. [x] Tags and topic pages (#105): PR #112, merged; see below.
3. [x] Self-hosted Bulma: compile the module subset into the site instead of
   loading all of Bulma from jsDelivr (#106): PR #113, merged; see below.
4. [x] AVIF variants in `<picture>`, WebP as fallback (#107): PR #114,
   merged; see below.
5. [x] More accessibility checks in `check` (vague link text, skipped heading
   levels, file-name alt text, brand colour contrast on the navbar) (#108):
   PR #115, merged; see below.
6. [x] Readability help (cognitive accessibility) (#109): merged; see below.
7. [x] Page weight and sustainability report (#110): PR #117, merged; see
   below.
8. [ ] Speculation rules and cross-document view transitions (#111), on
   branch `speculation-rules-111`; see below.

Issues #105-#111 opened on 2026-12-21, one per item.

### Faster navigation (#111)

- [x] `src/speculation.rs`: an inline `<script type='speculationrules'>`
  (single-quoted type, for the minifier) on every page unless
  `"speculationRules": false`: document rules, `prefetch` with `moderate`
  eagerness (hover about 200 ms or pointerdown), for `href_matches: "/*"`.
  Prefetch rather than prerender: prerendering would run Mermaid, Luma and
  embeds on a hover, and a wasted hover would cost a page's full weight.
  Excluded: paths ending in a file extension (`/*.:ext`: feeds, `.ics`,
  `.md`, images, downloads; pages have none), the contact form's action
  when it's a site path (pattern-escaped), and links matching `[download]`,
  `[rel~=nofollow]` or `.no-prefetch`. Same JSON on every page, so one hash.
- [x] Found in Chromium 159: candidates are per URL, so an excluded link
  is still prefetched when another link on the page (such as a side
  notification) leads to the same address. Documented, not worked around.
- [x] `templates/view_transitions.css` in the inline style unless
  `"viewTransitions": false`: `@view-transition{navigation:auto}` inside
  `@media (prefers-reduced-motion:no-preference)`.
- [x] Two separate settings, so a strict-CSP site can keep the transitions
  without the inline rules. CSP: `'inline-speculation-rules'` in
  `script-src` (the browser-test server now sends it).
- [x] README (config rows, Faster navigation section, Hosting CSP note),
  changelog, schema, `vados.allium` (`NavigationIsSpeculated`,
  `PagesTransition`; no allium findings).
- [x] Locally: fmt, Clippy `-D warnings` (both feature sets), full Rust
  suite, browser tests (1001 of 1001 with `/snap/bin/chromium`): valid rules,
  hover prefetches a page but not a file, download, nofollow or
  `.no-prefetch` link, a view transition on navigation, none under reduced
  motion, nothing with both settings off.
- [ ] Not run locally: the 1.88.0 check; CI.
- [ ] Maintainer commit, push, PR; CI.

### Page weight report (#110)

- [x] `src/page_weight.rs`: `check --output <dir> --weight` (needs
  `--output`) weighs every published HTML page as a first visit with an empty
  cache: the page, stylesheets and their `url()`s, scripts (and the Mermaid
  library a page loads), the first `rel="icon"`, preloads, iframes/media and
  every image, lazy ones too. Text files at their gzip size (flate2, already
  in the tree via `png`), images and fonts as they are. Image candidates as
  a browser picks them for 412 CSS px at 1.75x (Lighthouse mobile), reading
  `sizes` (min/max-width, px/vw/em/rem, `calc`); first matching `<source>`
  (AVIF) of a `<picture>`. Other sites counted as third-party requests and
  listed, not weighed; missing files listed.
- [x] Report: table heaviest first (html/css/js/images/fonts/other,
  third-party count), page count, median, heaviest, CO2e per visit by the
  Sustainable Web Design model v4 (0.300 kWh/GB, 494 g/kWh, so 148.2 g/GB,
  no caching), labelled as an estimate. Figures checked against
  sustainablewebdesign.org on 2026-12-22.
- [x] `"pageWeightBudget"` (bytes, min 1) in `main.json`:
  `page_over_weight_budget` warning per heavier page from `check --output`
  and `generate --check-links` (both go through `check_output_of`).
- [x] README (config row, `check` paragraph, Page weight section),
  changelog, schema, `vados.allium` (`PageWeightReport`, `PageWeightBudget`;
  no allium findings).
- [x] Tried on vados_blog: median 153.8 kB, heaviest `/photos/2026` 648.4 kB;
  the YouTube embed shows as third party, the Sass-built `main.min.css` as
  not in the published site.
- [x] Browser tests, the 1.88.0 check and CI: PR #117, merged.

### Readability help (#109)

- [x] `"readingTime": true` (off when absent): `Item.reading_minutes` for
  dated pages, from the content rendered without highlighting, words (with a
  letter or digit) at 200 a minute, rounded up, at least 1
  (`src/reading_time.rs`). Shown after the date on the page, `latest`/tag
  tiles and side notifications, "· 4 min read", in en/nl/de/fr/es.
- [x] `"comfortableTypography": true` (off when absent, so existing sites
  stay byte-identical): `templates/comfortable_typography.css` added to the
  inline style; text blocks in `#main-content-box>.content` at most 70ch,
  line height 1.6, 1.5em between paragraphs, 0.5em between list items.
  Images, tables and code keep the full width.
- [x] `long_sentence` (> 40 words) and `long_paragraph` (> 150 words)
  warnings in `src/check/readability.rs`, always on, for page and
  notification content (not the footer). Sentence ends: `.!?…` unless an
  initial, a dotted short abbreviation (e.g., d.w.z., z.B.), a German
  ordinal or one of the language's common abbreviations; an ellipsis only
  before a capital; `<br>` ends one. A lower-case word after a stop starts a
  sentence, since names like "skilj" do. Thresholds measured: vados_blog
  gets 3 genuine findings, skilj_dev, vados_pro_neurodiversity and the bass
  fixture none; the longest real paragraph is 142 words.
- [x] README (config rows, Readability section under Accessibility),
  changelog, `vados.allium` (`ReadingTimeIsShown`, `ComfortableTypography`,
  `ReadabilityIsChecked`; no new allium errors).
- [x] Locally: fmt, Clippy `-D warnings` (both feature sets), full suite;
  a vados_blog copy generated with both settings and looked at in Chromium.
- [x] Browser tests, the 1.88.0 check and CI: merged.
- [ ] Not done: `timeRequired` in structured data (possible follow-up).

### More accessibility checks (#108)

- [x] `src/check/accessibility.rs`, all warnings. Content (page, tiles,
  footer) is rendered as `generate` renders it and read with scraper:
  `vague_link_text` (en/nl/de/fr/es list, case and surrounding punctuation
  ignored; an `aria-label` wins), `link_without_text` (no text, label, image
  alt or title), `skipped_heading_level` (from h1 for page content, h2 under
  a tile title), `table_without_header_cells`, `meaningless_alt_text` (file
  or camera name, a bare "image", "image of ..." in five languages; also in
  images.json; empty `alt` in content is decorative and left alone).
- [x] `low_contrast_social_icon`: icon brand colour against the navbar under
  3:1 (WCAG 1.4.11, graphics), navbar from `navbarColor` + `colors` or
  Bulma's defaults (light/dark greys per navbar theme); suggests 000000 or
  ffffff. Skipped with `includeDefaultCss: false` and for text-only links.
  The README's hand-picking advice is replaced.
- [x] Not done: `lang` on foreign-language passages (not detectable cheaply).
- [x] Real findings in fixtures: the bass site gets two (a "Picture of" alt
  text, h1 -> h3 in a log entry); fixture expectations updated, content
  untouched. The SEO fixture's Mastodon colour (2.5:1 on yellow) darkened.
  skilj_dev, vados_blog and vados_pro_neurodiversity check with no new
  findings.
- [x] README (Accessibility, Bulma and dark mode, `check`, images.json row),
  changelog, `vados.allium` (no new allium errors; the 21 existing ones
  come from `for p in run.pages, t in p.tags`).
- [x] Locally: fmt, Clippy `-D warnings` (both feature sets), full suite.
- [ ] Not run locally: browser tests (nothing rendered changed) and the
  1.88.0 check; CI.
- [ ] Maintainer commit, push, PR; CI. Rebase onto main once #114 merges.

### AVIF variants (#107)

- [x] Every WebP width gets an AVIF one (`ravif` 0.13, rav1e without `asm`,
  so no nasm is needed to build; speed 8, one thread per encode so output
  doesn't depend on the core count). An image's AVIF widths are encoded
  through `parallel::map` with `--jobs`; serial and parallel trees match.
- [x] Qualities picked by SSIM against the unencoded resize (Chromium
  decoding, the 12 bass fixture photos): AVIF 70 next to WebP 75, AVIF 60
  next to the 159 px WebP 40, 85 next to 90 for images under 159 px. AVIF is
  22% smaller in total there (2.15 MB against 2.76 MB). At 159 px AVIF saves
  nothing; kept for a uniform `srcset`.
- [x] `<picture>` with an AVIF `<source>` (same `sizes`, `srcset` widths);
  the WebP `<img>` keeps every attribute. Bulma's `.image img` rules are
  descendant selectors, so ratio boxes still hold (browser check added).
- [x] `SETTINGS_VERSION` 2; JPEG preview crop unchanged.
- [x] Cost, release build, 22 threads, bass fixture cold: 0.8 s -> 8.1 s
  (`--jobs 1`: 3.1 s -> 54 s); warm unchanged (0.05 s). Binary 21.9 ->
  23.8 MB. In the README and CHANGELOG.
- [x] cargo-deny: `paste` (rav1e's compile-time macro) ignored as
  unmaintained; `libfuzzer-sys` (rav1e, `cfg(fuzzing)` only) NCSA exception.
- [ ] Possible follow-ups: a switch to turn AVIF off, or keeping the image
  cache between Netlify builds (every deploy there re-encodes now); the
  `asm` feature would be several times faster but needs nasm to build.
- [x] Not run locally, passed in CI: the 1.88.0 check.
- [x] PR #114; CI green (build, browser, cargo-deny, minimum Rust version).
- [ ] Maintainer review and merge.

### Self-hosted Bulma (#106)

- [x] First version (PR #113) compiled vendored Bulma Sass with grass at
  generate time; reworked on review: only Bulma's colour variables in 8
  theme rules depend on `colors`, so vados now embeds
  `assets/bulma/bulma.min.css` (Dart Sass, Bulma's colours; `npm run bulma`
  in tests/browser writes it) and `src/stylesheet.rs` works out the colour
  variables as `css-variables.scss` does (Dart's own float arithmetic and
  fuzzy comparisons) and replaces their values in place. No grass, no Sass
  sources; release binary 21.9 MB (was 24.4 MB with grass).
- [x] `generate` publishes `/css/bulma.min.css` and links it unless
  `includeDefaultCss` is false; jsDelivr only when listed in `cssFiles`.
- [x] `colors` in main.json (primary, link, info, success, warning, danger;
  hex only). `check`: `invalid_color` (error, stops generate before output)
  and `colors_ignored` (warning).
- [x] `init`: no `package.json`/`sass/main.scss`, primary colour into
  `colors`, re-asked until hex, no npm step in netlify.toml.
- [x] Sizes (primary #00796b): 580 KB / 53.3 KB gzip against jsDelivr's
  678 KB / 65.2 KB (-18%).
- [x] Browser tests: the committed stylesheet matches a fresh Dart compile,
  and five colour sets come out byte for byte as Dart compiles them. Locally
  also 466 colour sets (random and edge cases), all identical.
- [ ] Not run locally: the 1.88.0 check; CI.
- [ ] Possible follow-up: drop rules for classes no generated page uses
  (`themes` and `helpers/color` are two thirds of the size).
- [ ] Maintainer commit, push, PR; CI.

### Tags and topic pages (#105)

- [x] `tags` in page.json (`src/tags.rs`): slug = lowercase, Latin accents
  folded, hyphens; one tag per slug, named as the first page by path
  writes it. Only listed pages make a topic page.
- [x] Generated, unlisted pages at `tags.path` (default `/topics`) and one
  per tag below it; a site's own page.json there keeps title and text.
  Overview lists tags with localized page counts (en/nl/de/fr/es); a tag's
  page lists its pages as tiles (`page_tiles`, shared with `latest`),
  dated newest first, then display order. No menu entry, not in sitemap.
- [x] Pages show their tags under the content ("Topics: ..."), linked when
  they have a page; tags go into JSON-LD `keywords`, Atom `<category>` and
  the search index (matched by `search.js`).
- [x] `page add-tag`, `page remove-tag`, `page new --tag`.
- [x] `check`: `similar_tags` (same slug written differently, or plural
  pair), `tag_without_letters`, `unusable_tags_path`; tag pages count as
  link targets.
- [x] README (section, reference rows, commands), changelog, schemas,
  `vados.allium`.
- [x] Locally: fmt, Clippy `-D warnings` (both feature sets), full suite.
- [ ] Not run locally: browser tests and the 1.88.0 check; CI.
- [ ] Not done, possible follow-up: a feed per tag.
- [ ] Maintainer commit, push, PR; CI.
- [ ] Follow-up: `add-tag`/`remove-tag` and `page new --tag` in vados-swamp.

### Structured data issues (#99, #98, #100)

- [x] #99: `og:locale` is `language_TERRITORY` (`src/ui_text.rs`'s
  `og_locale`): the tag's region, or a default territory per language;
  left out, with a `check` warning, when neither is known. No `locale`
  override in `main.json`: a region in `language` does the same.
- [x] #98: `author.type` (`person`/`organization`), `author.logo` (image
  reference, its `src` WebP variant in full with a site URL, as an
  `ImageObject`) and `author.parentOrganization`. `check` warns about an
  unknown logo and about either setting on a person.
- [x] #100: `event.address` as text or parts (`PostalAddress`), `price` +
  `currency`, `availability`, `validFrom`, `performers` (shown under a
  localized "With") and `organiserUrl`; `page set-event` takes them all
  (its flags now sit in a boxed `SetEventArgs`). Invalid price, currency or
  organiser URL make the event invalid; `check` warns about a price without
  a currency (or the reverse) and a `validFrom` after the start. The offer
  points at the registration link, or else the page.
- [x] README, changelog, schemas and `vados.allium` updated.
- [x] Locally: formatting, Clippy with `-D warnings` (default and no default
  features), full `cargo test`.
- [ ] Not run locally: the 1.88.0 check (toolchain not installed) and the
  browser tests; CI runs both.
- [ ] Maintainer commit, push, PR; CI.
- [ ] Follow-up: the new `page set-event` flags in vados-swamp.

## 0.7.0 release

- [x] Social links to the site's own pages (for the contact form's envelope)
  on branch `internal-social-links`, with the release: version `0.7.0`,
  changelog section with a short rc.1 entry.
- [x] Formatting, Clippy (both feature sets), full suite, 1.88.0 check,
  974 browser checks, release archive steps with the host binary,
  release-notes extraction and `cargo publish --dry-run` pass locally.
- [ ] Maintainer commit, push, PR and CI; tag `v0.7.0`; release workflow.
- [ ] Downloaded archives, checksums, notices; `v0.7.0` schema URLs.
- [ ] `cargo publish --locked`; confirm with `cargo info`.
- [ ] proneurodiversiteit.nl on 0.7.0, once the release is published and the
  site's `main` (`eb2bd4e`) is pulled locally.
- Handoff, PR text and release sequence: `docs/release-0.7.0.md`.

## 0.7.0-rc.1 preparation

- [x] Set the package and lockfile version to `0.7.0-rc.1`; dated the
  changelog section, leaving `Unreleased` empty. No other code changes.
- [x] Formatting, Clippy (both feature sets), full suite, 1.88.0 check, the
  release workflow's packaging and archive steps with the host binary, and
  the source package build pass locally.
- [x] Merged as `a177b1c`; tag `v0.7.0-rc.1` on `971a287`; CI, Audit and the
  release workflow passed and the GitHub prerelease has both Linux archives.
- [x] Tagged schema URLs resolve and match source. The downloaded
  archives are checked for 0.7.0 instead.
- [x] Not published to crates.io (`cargo publish --dry-run --locked` on
  `a177b1c` passed); 0.7.0 is published instead.
- [ ] proneurodiversiteit.nl contact form on Cloudflare with the released
  candidate: real email, thank-you and error pages, Turnstile, rate limit.
  - [x] Branch `contact-form` in `vados_pro_neurodiversity`: `build.sh` pins
    `0.7.0-rc.1` (builds with the downloaded static binary, no warnings),
    `contact` in `main.json` with the reference form's fields and the
    Turnstile site key, Worker settings in `wrangler.jsonc`, README section.
    Wrangler dry run bundles the Worker with all bindings.
  - [x] Cloudflare (2026-12-10, via the API with the maintainer's approval):
    Email Routing on, SPF `v=spf1 include:_spf.mx.cloudflare.net -all`,
    destination RoodGroenNeurodiversiteit@protonmail.com added, Turnstile
    widget created, `TURNSTILE_SECRET_KEY` set on the Worker.
  - [x] Destination address verified by the mailbox owner (14:24 UTC).
  - [x] Checked before deploying with `wrangler dev` (local bindings,
    Turnstile test keys): form, 405 on GET, honeypot, valid and empty
    submissions, rate limit after five, Turnstile failures, Dutch pages.
  - [x] Site: Dutch email labels in its `worker/contact.js`; the Protonmail
    address removed from the footer and home page in favour of links to the
    form; the envelope social link now points at `/contact`.
  - [x] vados branch `internal-social-links`: a social link to a site path
    opens in the same tab without `rel="me"`, stays out of `sameAs`, and is
    checked against the pages. Full suite, Clippy, fmt and 974 browser checks
    pass. No rc.2 for it: it goes into 0.7.0, and the site deploys on rc.1
    meanwhile, where the envelope opens in a new tab and `sameAs` lists
    `/contact`.
  - [x] Maintainer merged the site branch (deploy `eb2bd4e`); a real message
    arrived as intended. The live Worker has the `ratelimit` binding.
- Handoff, PR text and release sequence: `docs/release-0.7.0-rc.1.md`.

## Dependency updates (2026-12-10)

Branch `update-dependencies`, before the next release; replaces Dependabot
PRs #85, #89, #90, #91 and #92.

- [x] `cargo update`, plus majors: jiff 1.1 (`Zoned` renamed to
  `ZonedDateTime`, `to_zoned` to `to_zoned_datetime`), minifier 0.5 (default
  features off: its `clap` feature is only for its own binary), walkdir 3,
  jsonschema 0.65 (tests only). No dependency is behind its latest version.
  walkdir 2 (via syntect) and syn 2 remain as transitive duplicates.
- [x] Browser tests: mermaid 12.4.1, playwright-core 1.65.2, sass 1.109.0;
  `npm audit fix` raised mermaid's DOMPurify to 3.5.1 (high-severity
  advisory, test-only). The default `mermaidScript` follows to 12.4.1 (checked
  on jsDelivr); init's `package.json` asks for sass `^1.109.0`.
- [x] GitHub Actions already on their latest major versions.
- [x] The `vados_bass` fixture and proneurodiversiteit.nl generate
  byte-identical output with `main` and with this branch (release builds).
- [x] Locally: formatting, Clippy (default and no default features), full
  suite, `cargo +1.88.0 check --all-targets --locked`, `cargo deny check
  advisories licenses`, 16 Worker tests and 974 browser checks.
- [x] [PR #95](https://github.com/gklijs/vados/pull/95) merged as `a0e646b`; build,
  browser, minimum Rust version and cargo-deny passed in CI.
- [ ] Close the five Dependabot PRs.

## 0.6.0 stable release

- [x] Promote the validated RC to `0.6.0` in Cargo.toml, Cargo.lock and the
  dated changelog. Preserve an RC history entry. No runtime code or dependency
  versions changed after the tested RC.
- [x] Stable-version release build, 11 focused schema/scaffold tests,
  formatting, Clippy with default and no default features, source-package
  compilation and stable release-notes/archive
  smoke checks pass. Host smoke confirms normal-release classification;
  static Linux builds remain tag-triggered CI checks.
- [x] Maintainer pushed stable commit `c347570` and tag `v0.6.0`.
  [CI](https://github.com/gklijs/vados/actions/runs/43616569655) and
  [Audit](https://github.com/gklijs/vados/actions/runs/43616569557) passed.
- [x] [Release workflow](https://github.com/gklijs/vados/actions/runs/43616569561)
  passed; normal GitHub release published. Both downloaded archive checksums
  and icon notices match; x86_64 binary reports 0.6.0. All four stable public
  schema URLs resolve and match source.
- [x] crates.io rejected the original overlong `static-site-generator` keyword.
  Replaced it with `static-site` in `a763890`; all five keywords pass local
  length/character checks and a registry-connected publish dry run passes.
- [x] Metadata-fix [CI](https://github.com/gklijs/vados/actions/runs/43616723849)
  and [Audit](https://github.com/gklijs/vados/actions/runs/43616723871) pass.
  `cargo info vados@0.6.0 --registry crates-io` downloaded the published crate
  and confirmed the corrected keywords. Stable release publication is complete.
- The two sandbox-blocked downstream swamp_sites checks remain documented
  follow-ups; vados's own full suite and browser CI passed for the RC.
- Release handoff and proposed PR text: `docs/release-0.6.0.md`.

## 0.6.0-rc.1 preparation

- [x] Set the package and lockfile version to `0.6.0-rc.1`; moved the pending
  changelog into its dated release section, leaving `Unreleased` for new work.
- [x] Release archives include MDI/Simple Icons licences and provenance;
  the archive smoke test compares each notice against the repository copy.
- [x] Offline release build, 11 focused schema/scaffold tests, formatting,
  Clippy with default and no default features, workflow YAML parsing and
  local host archive/notes smoke checks pass.
- [x] Maintainer pushed `7f0ee2d` on main and tagged `v0.6.0-rc.1`.
  Full suite, browser and minimum Rust version pass in
  [CI](https://github.com/gklijs/vados/actions/runs/43613012034);
  [dependency audit](https://github.com/gklijs/vados/actions/runs/43613012028) passes.
- [x] Both native musl builds and archive smoke tests pass in the
  [release workflow](https://github.com/gklijs/vados/actions/runs/43613012032).
  GitHub prerelease published; downloaded archive checksums and icon notices
  verified, x86_64 binary runs locally, all four public schema URLs resolve
  and match the committed schemas.
- [x] Downloaded x86_64 musl RC rebuilt all four temporary swamp_sites sites
  through their full pipelines, with their temporary version pin updated to
  the RC. All final link checks report zero errors and warnings.
- [x] VS Code JSON language-service checks pass for all four downloaded public
  schemas: property completion, valid configurations, unknown-key diagnostics
  and page childOrder enums. No graphical editor session was tested.
- [x] Fresh released-RC scaffold built through Netlify CLI using its generated
  pinned download/checksum/Sass/generate command, then deployed as a draft.
  HTTPS homepage and CSS checks pass; production blog deploy unchanged.
  This used a local CLI build, not Netlify's hosted build workers.
- Prepared PR and release handoff: `docs/rc1-release.md`.

## Release dry run (2026-11-14)

- [x] Current candidate `8ca3065` built offline in release mode and exercised
  against a temporary snapshot of all four local swamp_sites sites, including
  their current uncommitted news updates. No deployment or source changes.
- [x] All four complete site builds and final generated-link checks pass with
  zero errors/warnings; serial, parallel and cached output hashes match.
- [x] Ten site regression scripts pass, including rendered metadata checks.
- [ ] Archive-navigation regression script and Chromium accessibility review
  need CI: sandbox restrictions blocked subprocess capture and local HTTP
  binding, respectively. Release/deployment checks remain outstanding.
- Details and measured times: `docs/release-dry-run.md`.

Keep issues as separate acceptance checklists and use focused changes. Related
issues share design decisions; they do not all need to land together. Commits
and pushes remain with the maintainer.

## Order

1. Correctness: **#56 stale image variants**, then **#55 unknown JSON keys**.
   - #56 is already implemented in `b0f9e9a`; verify its regression tests.
   - #55: warn in `check`, refuse authoring rewrites that would discard unknown
     keys, and default omitted `jsFiles` and `cssFiles` to empty lists.
2. **#64 module splits**: a behaviour-preserving refactor before substantial
   further CLI/check changes. Keep moves separate from feature work.
3. Configuration and distribution:
   - **#62 JSON Schemas**, coordinated with #55 on accepted keys, defaults and
     future `$schema` preservation. Keep runtime findings useful on their own.
   - **#58 release binaries + #65 Linux/WSL support** together; decide version
     pinning before changing scaffolds.
   - **#59 dependency updates, security auditing and CI caching** separately;
     it can proceed independently.
4. Features and performance, in this order:
   - **#60 undo commands**: split into menu editing, feature removal and page
     deletion, with the last carrying its own link/deletion safeguards.
   - **#63 social providers**: decide provider scope and compatibility for
     existing custom links.
   - **#57 parallel generation**: build on #56's correct cache behaviour;
     measure performance and verify deterministic output.
5. **#61 README, configuration reference and changelog**: finish the refresh
   once configuration and installation details settle. Each earlier change
   still updates its own documentation.

6. **#93 contact form**, with Netlify, Cloudflare and custom-endpoint backends.
   Land it in three focused steps: the form and `custom`, then `netlify`,
   then `cloudflare` with `init`.

**#50 real Luma verification**: done. The maintainer tested it against a real
event (2026-12-09). The README's "not yet tried" note is removed; close #50
once that change is committed.

## Decisions for #55

- Unknown keys are warnings for checking/generation, but block authoring
  rewrites of the affected file.
- No `_` or `x-` exemption: these keys would also be lost when rewritten.
- `$schema` support and preservation belong to #62; until then it is unknown.
- Keep `footerContent` and page `content` required; only the two asset lists
  gain defaults as proposed in #55.

## Validation / progress

- [x] #56 existing image-cache regression tests verified (all five pass).
- [x] #55 implemented with nested-key diagnostics and rewrite protection.
- [x] Formatting and Clippy pass with default features and without default features.
- [x] New key-diagnostic tests and CLI rewrite-protection tests pass.
- [x] Full suite passes in GitHub CI: PR #66 merged with build, browser and
  minimum-Rust-version checks green.

## Progress for #64

- [x] `main.rs` split into `src/cli/` (one file per command group plus
  `prompt.rs`); `main.rs` keeps `Cli`, the top-level `Command` and dispatch.
  Each group exposes `run(command)`; `init` keeps `run_init`.
- [x] `check.rs` moved to `src/check/mod.rs` (the rename is staged on its own),
  then helpers and their tests moved to `config`, `images`, `pages`,
  `content_links`, `events`, `feeds_and_latest` and `bulma`; shared test
  fixtures went to `test_support.rs`. Only visibility changed. All 47 tests are
  kept.
- [x] All 29 `--help`/`-h` outputs, `--version`, the error cases and `check`
  on the `vados_bass` fixture are byte-identical before and after.
- [x] Formatting, Clippy (default and no default features) and the full local
  suite pass (269 library tests plus all integration suites).
- [x] Follow-up: the inline menu/social and hosting blocks of `check()` moved
  into `menu_and_social.rs` (`check_menu`, with the six menu/social tests) and
  `hosting.rs` (`check_static_dir`: missing static directory, `_headers`,
  shadowed static files). Called at the same point, so the order of findings
  is unchanged; `check` output on `vados_bass`, and on a copy broken to trigger
  the menu, icon, social and shadowing findings, is byte-identical to
  `10db018`. The `_headers` path is covered by the integration test.
- [x] First round merged as PR #67 (CLI and check splits), CI green.
- [x] Step 4: `content.rs` moved to `src/content/mod.rs` and `structure.rs` to
  `src/structure/mod.rs` (both renames staged on their own). `content` then
  split into `reference` (content references and reading them), `navigation`
  (navbar, side menu, breadcrumbs), `tiles` (notifications, `latest` tiles,
  reading order) and `page` (main content and page template); `mod.rs` keeps
  `GenericContent`, `ContentHelper` and the shared helpers. The social
  provider table, `SocialItem` and `RecognizedSocialProvider` moved to
  `structure/social.rs`. Re-exports keep every `crate::content::…` and
  `crate::structure::…` path; only imports and visibility changed, and tests
  moved with their code (269 library tests kept).
- [x] Step 4 checks: generated `vados_bass` site, generate log, `check` output
  and all `--help` outputs byte-identical to `557bf43`; formatting, Clippy
  (default and no default features) and the full local suite pass.
- [x] Step 4 merged as PR #68, CI green.
- [x] Check follow-up merged as PR #69, CI green; #64 is done.

## Decisions for #62

- `"$schema"` is always written: by `init` into every file it scaffolds, and by
  `page new`/`image add` into files they create. Authoring rewrites keep it.
  It is accepted at the top level of all four files only (an ordinary struct
  field, so #55's unknown-key check accepts it).
- Address: `https://raw.githubusercontent.com/gklijs/vados/v{version}/schemas/{file}.schema.json`,
  the repository at the release tag, so nothing depends on #58's release
  workflow. Files written by an unreleased build point at a tag that doesn't
  exist yet; editors then just show no hints.
- `check` keeps its own findings and messages and doesn't read the schemas.
- `schemars` and `jsonschema` are dev-dependencies only. The structs derive
  `JsonSchema` under `cfg_attr(test, ...)`; a unit test in `src/schemas.rs`
  fails when `schemas/` is stale (`VADOS_UPDATE_SCHEMAS=1` rewrites it).
- Draft 7, the newest draft every common editor supports. Objects have
  `additionalProperties: false`; optional fields accept `null`, since vados
  writes nulls itself.
- Patterns: page `date`/`updated`, event and Luma `start`/`end` (with a UTC
  offset, in the forms `jiff` reads), Luma `eventId` (`evt-...`) and a social
  link's hex `color`. A Luma event's `title` is required in the schema, since
  `check` reports it missing as an error.
- Field doc comments are written for site authors (they become the schema's
  descriptions); maintainer notes moved to `//` comments next to them.

## Progress for #62

- [x] Schemas generated into `schemas/` and kept in step by a unit test.
- [x] `init`, `page new` and `image add` write `$schema`; rewrites keep it;
  `check`/`generate` accept it without warnings.
- [x] Tests: `vados_bass` fixture, README JSON examples, a fresh scaffold and a
  fully authored project validate; the property tests' generated trees
  validate (except the Luma events deliberately generated with a malformed ID
  or no title); misspelt keys, enum values and malformed dates, times, IDs and
  colours are rejected.
- [x] README "Editor support" section, `vados.allium` (`$schema` accepted;
  schemas excluded as mechanics), CHANGELOG.
- [x] Formatting, Clippy (default and no default features), full local suite
  and `cargo +1.88.0 check --all-targets --locked` pass.
- [x] Merged as PR #70, CI green.
- [x] RC public schema URLs resolve; VS Code JSON language-service completion
  and diagnostics work with the downloaded schemas (no GUI editor check).
- [ ] Offer the schemas to SchemaStore
  (needs path patterns, since `main.json`/`menu.json`/`page.json` are common
  names). Not done here: that's an outside submission.

## Decisions for #58 and #65

- Pinned: the scaffolded `netlify.toml` sets `VADOS_VERSION` in
  `[build.environment]` to the version that ran `init`, matching the `$schema`
  addresses. The spec's `AlwaysInstallsCurrentVados` became
  `InstallsTheScaffoldingVersion`. Like `$schema`, an unreleased build scaffolds
  a version that has no release yet.
- The release workflow doesn't publish to crates.io; `cargo publish` stays
  manual.
- No runtime note on native Windows; documentation only.
- Targets `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, each
  built natively (`ubuntu-24.04`, `ubuntu-24.04-arm`) with `musl-gcc` for
  libwebp's and ring's C code. Static binaries run on Netlify's and
  Cloudflare's images whatever their glibc.
- Archives `vados-{version}-{target}.tar.gz` holding a `vados-{version}-{target}/`
  directory (binary, README, CHANGELOG, licence), plus a `sha256sum` file.
  The Netlify build checks the archive against it; it only guards against a
  corrupt download, since the binary that scaffolds a site can't know its own
  release archive's checksum.
- The tag must equal `v` + the Cargo.toml version. A version with a
  pre-release part makes a GitHub pre-release; its notes fall back to
  "Unreleased" when it has no changelog section.
- `[profile.release]` gets only `strip = true`. Measured on the musl build:
  18.5 MB stripped; fat LTO with `codegen-units = 1` gave 16.6 MB but took 4×
  as long to build (2m19s vs 35s) and didn't make generating `vados_bass`
  faster, and the profile also applies to everyone running `cargo install`.
- musl's allocator was no slower here: generating `vados_bass` took ~3.4 s for
  both the musl and the glibc builds. Measure again for #57's parallel
  generation.

## Progress for #58 and #65

- [x] `.github/workflows/release.yml`: tag check, musl builds, packaging with
  checksum, a smoke test of each archive (checksum, static linking, `--help`,
  `--version`, generating `vados_bass`), release notes from `CHANGELOG.md`.
- [x] `[package.metadata.binstall]` and `strip = true` in `Cargo.toml`.
- [x] `init`: `netlify.toml` downloads and verifies the pinned binary;
  scaffolded README updated; unit test for the build command.
- [x] README (Installation with the platform statement, Hosting, releasing),
  `vados.allium` (Linux/WSL assumption, pinned guarantee), `.gitattributes`
  comment, CHANGELOG.
- [x] Locally: the x86_64 musl build (with Ubuntu's musl-gcc unpacked in a
  scratch directory), the workflow's package/test and release-notes steps,
  and the scaffolded Netlify command against that archive with `curl` and
  `npm` stubbed. Formatting, Clippy (default and no default features), full
  suite and the 1.88.0 check pass.
- [x] Merged as PR #71; build, browser and minimum-Rust-version checks pass
  in GitHub CI.
- [x] #65 complete: README installation guidance and the scaffolded README
  state Linux/WSL support; the spec records the platform assumption;
  `.gitattributes` keeps LF normalization for Windows-side WSL checkouts;
  release targets are Linux only. The optional native-Windows note was
  deliberately omitted (documentation only, as decided above).
- [x] `v0.6.0-rc.1` release workflow passed for both architectures, including
  native aarch64 archive execution; downloaded checksums and notices verified.
- [x] Fresh RC scaffold built with Netlify CLI and deployed as a draft on the
  existing blog project; HTTPS homepage/CSS pass, live blog unchanged. Build
  command downloaded and verified the released binary; hosted build workers
  were not exercised. Details in `docs/rc1-release.md`.

## Decisions for #59

- Dependabot rather than Renovate: no app to install. Three ecosystems (`cargo`
  at the root, `npm` in `/tests/browser`, `github-actions`), weekly, with minor
  and patch updates grouped per ecosystem and each major on its own.
- `cargo deny` rather than `cargo audit`, so one tool checks advisories and
  licences: `cargo deny check advisories licenses` in `audit.yml`, weekly and on
  changes to `Cargo.lock`, `Cargo.toml` or `deny.toml`. Bans and sources are
  left out.
- Licences: yes, now that release binaries bundle every dependency. Allow-list
  of permissive licences plus MPL-2.0 (cssparser/selectors via scraper). Data
  inside crates (tzdb, syntect dumps) falls under that crate's licence; the
  Material Design Icons in `assets/mdi` aren't a crate and keep their own
  LICENSE file.
- Audit findings on `main` today: RUSTSEC-2026-0433 (pulldown-cmark wikilinks;
  vados doesn't enable them) fixed by updating to 0.13.6 in `Cargo.lock`. The
  two unmaintained transitive crates, `basic-toml` (askama, compile time only)
  and `bincode` (syntect's bundled dumps), are ignored in `deny.toml` with
  reasons, rather than turned into issues: there's nothing to do until askama
  and syntect move on.
- `Swatinem/rust-cache` in all three CI jobs, saved only from `main`; npm cache
  for the browser job. The release workflow stays uncached.
- Bulma bumps: the browser job already compiles the README's module list against
  the bumped Bulma; the Dependabot config and README say a minor or major may
  need the list (and init's `^1.0.4`) updated.

## Progress for #59

- [x] `.github/dependabot.yml`, `deny.toml`, `.github/workflows/audit.yml`,
  caching in `ci.yml`; README "Developing vados" and CHANGELOG.
- [x] Locally: `cargo deny check advisories licenses` passes; library tests,
  the `vados_bass` integration test, formatting and the 1.88.0 check pass
  after the pulldown-cmark update. Workflow YAML parses; actionlint isn't
  installed.
- [ ] Maintainer commits, pushes, PR; audit job green in CI.
- [ ] CI time before and after the cache (the second run on `main` after merge
  is the first to restore), noted in the PR.
- [ ] Dependabot's first pull requests open after merge and pass CI.
- [x] RC preparation adds the bundled icon licences and provenance to release
  archives, with archive smoke-test comparisons.

## Decisions for #60

- Land menu editing first, then feature removal, then page deletion with its
  own link and child-page safeguards, as specified in the order above.
- `menu remove-item` and `menu update-item` use URL-substring `--match` and
  zero-based `--index` among matches, like the social commands.
- Updates keep omitted fields. `--clear-title` and `--clear-icon` explicitly
  clear them; external links must still have a title. `--position` is the
  zero-based final position in the full menu. Duplicate URLs, invalid
  positions, missing/ambiguous matches and requests with no changes reject
  before writing. Internal forward references remain allowed.

## Progress for #60

- [x] Menu remove/update commands, partial field updates and reordering;
  README, CHANGELOG and `vados.allium` updated.
- [x] Focused CLI integration test and seven menu unit tests pass. Coverage
  includes ambiguous/indexed selection, invalid edits leaving bytes unchanged,
  moving in both directions, clearing fields, add/remove restoration,
  preservation of socials and `$schema`, and unknown-key rewrite protection.
- [x] Formatting and Clippy with default and no default features.
- [ ] Maintainer commit and push, focused PR; full suite, browser and
  minimum-Rust-version checks in CI.
- [ ] Feature removal: Luma events, feeds, agendas, search, page event and
  image attachments.
- [ ] Page deletion with child-page and incoming-link safeguards.
- [ ] Follow-up methods in vados-swamp (separate repository).

## Decisions for #63

- Include all 19 candidates: Bluesky, Instagram, Threads, TikTok, Twitch,
  Discord, Reddit, GitLab, Codeberg, Stack Overflow, Medium, Spotify,
  SoundCloud, Vimeo, Pinterest, Telegram, WhatsApp, Signal and email.
- Recognise exact HTTP(S) hosts, optionally prefixed by `www.`, and nonempty
  `mailto:` addresses. Shared `/@user` paths do not identify providers.
  Handle expansion uses user IDs for Discord/Stack Overflow/Spotify,
  international digits for WhatsApp, a share-link token for Signal and an
  address for email. Threads writes threads.com and also accepts threads.net.
- Existing custom links to newly recognised providers keep explicit icons,
  colours and labels; missing metadata gets defaults. The original five
  providers keep their canonical-icon/label precedence. All providers keep
  explicit colour overrides. Mastodon/fediverse creator inference is unchanged.
- Eight missing logos come from Simple Icons 16.0.0 (CC0), with pinned source
  and licence in `assets/mdi`. Use `signal-messenger` so MDI's signal-strength
  icon remains intact. Brand colours come from the same pinned release.
- Contrast uses the existing explicit-colour mechanism. All 19 defaults were
  compared against all ten stock Bulma navbar colours (3:1 for icons); every
  default needs an override on some backgrounds. White on Black/Dark/Link
  and black on the other stock navbars gives at least 5.14:1. README explains
  this; browser tests cover those overrides in both colour schemes. Custom
  stylesheets still need their own contrast check.

## Progress for #63

- [x] Shared provider table, host recognition, CLI values and init wizard list;
  custom-link compatibility and check's effective-icon diagnostics.
- [x] Bundled logos and provenance, README, schema descriptions, CHANGELOG and
  provider rules in `vados.allium`.
- [x] Local social/icon/check tests, all-provider CLI integration test, init
  tests and schema integration tests pass. Brand palette calculations pass.
- [x] Formatting and Clippy (default and no default features), existing
  real-site generation regression tests; browser JavaScript syntax check.
- [ ] Maintainer commit and push, focused PR; full suite, browser contrast
  checks and minimum-Rust-version checks in GitHub CI.
- [ ] Follow-up in vados-swamp: `vados.ts` has the old provider list in its
  provider schema description and `social_add` description. Its input is a
  string, so the new names work once the installed vados includes #63;
  update those descriptions separately.

## Progress for #61

- [x] Rewrote the introduction and feature links, shortened the name story and
  removed the externally hosted wiki image. Updated package description/keywords.
- [x] Added a table per configuration file, including nested keys, types, defaults
  and explanatory section links. A test compares each table against schemas
  generated from the accepted configuration structs.
- [x] Added the four current swamp_sites examples alongside the bass site.
- [x] Kept Unreleased open and documented Markdown alternates.
- [x] Schema/reference unit tests, README/schema integration tests, formatting
  and Clippy (`--all-targets -- -D warnings`) pass locally.
- [ ] Maintainer commit and push, focused PR; full suite, browser and minimum-Rust
  checks pending in CI.

## Decisions for #57

- Scoped standard-library workers, bounded by available CPUs by default;
  `generate --jobs N` and library `generate_with_jobs(NonZeroUsize)` allow
  limits. `--jobs 1` uses the same pipeline without spawning workers.
- One image task owns its processor/resizer; image metadata and page structure
  are merged in input order. Page rendering, highlighting, minification and
  writes run after `structure.sort()`. Static files still precede pages;
  shared assets, feeds, search and manifest cleanup follow successful tasks.
- Duplicate image output stems use a serial image stage; `/index` uses a serial
  page stage because it shares root's HTML/Markdown output paths. This retains
  existing last-writer precedence.
- Renderer messages are buffered per task and replayed in input order;
  preflight generation findings sort by location and message. Failed tasks
  return the first input-order failure and never advance the output manifest.
- Dev-profile optimization for image, fast_image_resize, webp and libwebp-sys.
- Release profiling identified WebP encoding and HTML minification as the
  dominant costs. Measurements and a prepared PR are in `docs/issue-57-pr.md`;
  `scripts/benchmark-generation.py` reproduces the three workloads and checks
  every output file, including cache metadata and manifests.

## Progress for #57

- [x] Parallel images, page-content preparation and rendering; worker limit,
  deterministic diagnostics and collision precedence; README, spec, changelog.
- [x] Regression coverage for serial/parallel/cached trees and messages,
  colliding outputs, ordered decode failures and manifest preservation.
- [x] Focused tests, formatting and Clippy (default and no default features).
- [x] Release before/after timings and byte comparisons of the real fixture
  and 2,000 Markdown pages recorded in the prepared PR.
- [ ] Maintainer commit and push, focused PR; full suite, browser and minimum
  Rust version checks in GitHub CI.

## Decisions for #93

Confirmed by the maintainer (2026-12-09): all three backends, Cloudflare
included (needed for a real site); a fixed field list is enough; no privacy
consent checkbox; `init` offers the form.

- Follow the site-search pattern: `contact` in `main.json` publishes one form
  on a fixed page, `/contact` by default (`page` changes it). A
  `root/contact/page.json` of your own gives the title and text, with the form
  below them; without one vados makes the page. One form per site.
- `backend` (`netlify`, `cloudflare` or `custom`) is required, with no default:
  a form posted to the wrong host just fails. `vados contact enable --backend
  ...` and `contact disable` set it, like `search`.
- Fields from a fixed list, in the order given: `name`, `firstName`,
  `lastName`, `email`, `phone`, `subject`, `message`. Default `["name",
  "email", "message"]`. The maintainer's reference form uses `["firstName",
  "lastName", "email", "phone", "message"]`, which the README shows as its
  example. Labels and the single submit button come from `UiText` in all five
  languages. Dutch follows the reference form: Voornaam, Achternaam,
  E-mailadres, Telefoon, Vraag of opmerking, button Versturen (plus Naam and
  Onderwerp). `email` uses `type="email"` and `phone` `type="tel"`; `email` and
  `message` are `required`; `autocomplete` is set for each (`name`,
  `given-name`, `family-name`, `email`, `tel`). `check` warns when `name` is
  combined with `firstName`/`lastName`.
- The form is real HTML with `method="post"`. A honeypot field, hidden with
  Bulma's `is-hidden` (also from screen readers), is always present for
  `netlify` and `cloudflare`, and for `custom` only when `honeypotField` is set.
- `successPage` (default `/contact/thanks` for `netlify` and `cloudflare`):
  vados makes it, unlisted and noindex with localized thank-you text, unless the
  site has its own page there.
- `netlify`: form `name` (default `contact`), `data-netlify="true"`,
  `netlify-honeypot="bot-field"` and the hidden `form-name` field; the success
  page is the form's `action`. No script, no outside requests.
- `custom`: `endpoint` (absolute `https://`) becomes the `action`. The
  provider decides where the browser lands after the POST, so vados never
  points the `action` at a local page. `honeypotField` is optional and names
  the trap (Formspree `_gotcha`, FormSubmit `_honey`, Web3Forms `botcheck`).
  `hiddenFields`, a name-to-value object, covers redirects and public access
  keys (FormSubmit `_next`, Web3Forms `access_key`, `redirect`). Redirects
  take a full URL, which also works for sites under a subpath such as GitHub
  Pages project sites. `successPage` has no default here: when set, vados
  makes that page so a provider redirect has somewhere to land, and the README
  says to put its full URL in the provider's redirect field. Some providers
  allow redirects only on paid plans and show their own confirmation page
  otherwise. README examples for each; nothing secret belongs in
  `hiddenFields`, since it ends up in public HTML.
  (From a comment on #93, 2026-12-09, by someone who works on FormVoxo.)
- `cloudflare` targets **Workers static assets**, not Pages Functions:
  Pages Functions support only a subset of bindings, without `send_email` and
  `ratelimits`, and Cloudflare now points new projects at Workers. The
  maintainer's own Cloudflare site (proneurodiversiteit.nl) already runs as a
  static-assets Worker. The README says how a Pages project can move.
  - The form posts to `/api/contact` (`endpoint` can change the path). The
    Worker runs only for that path (`assets.run_worker_first`); every other
    request is served as a static file, as today.
  - Turnstile: `turnstileSiteKey` in `main.json` (public). The widget script
    from `challenges.cloudflare.com` loads only on the form page
    (`ThirdPartyCodeOnlyWhereUsed`), in the site's language; the page says when
    JavaScript is needed, like the search. The secret is a Worker secret
    (`wrangler secret put TURNSTILE_SECRET_KEY`), never in vados config.
  - The Worker accepts only `POST` with form data. It checks the honeypot,
    rate-limits per client IP with a `ratelimits` binding (per location and
    approximate, so a brake rather than a guarantee), verifies the Turnstile
    token with Siteverify, accepts only the known field names, requires
    `email` and `message`, caps lengths, then sends one plain-text email with
    the `send_email` binding: to the binding's `destination_address`, from an
    address on the site's domain, with `replyTo` set to the sender. Success
    and failure both answer `303` to a page: `successPage`, or an error page
    vados makes (`/contact/error`, unlisted and noindex, localized, with "try
    again" text).
  - No D1 storage: the email is the record. It can be added later if asked for.
  - The Worker is TypeScript without dependencies (Wrangler bundles it),
    embedded in the vados binary and written by `init` or `contact enable`.
    vados never rewrites an existing Worker file or `wrangler.jsonc`; it
    prints the lines to add instead.
- `init` asks where the site will be hosted (Netlify, Cloudflare, elsewhere)
  and whether to add a contact form. Netlify keeps today's `netlify.toml`.
  Cloudflare writes a `wrangler.jsonc` like proneurodiversiteit.nl's
  (`assets.directory`, `html_handling`, `not_found_handling: "404-page"`),
  plus, with a contact form, `main`, `run_worker_first`, the `send_email` and
  `ratelimits` bindings and the Worker file. Elsewhere writes neither. A
  contact form on Netlify uses `netlify`, on Cloudflare `cloudflare`, and
  elsewhere asks for a `custom` endpoint. The scaffolded README gets the setup
  steps.
- `check`: errors for a missing/invalid `backend`, keys used with the wrong
  backend, a `custom` without a valid `endpoint`, a `cloudflare` without
  `turnstileSiteKey`, an unknown or duplicate field and a `successPage` that
  isn't a site path. Warnings when the form page is noindex or unlisted, when
  `hiddenFields` holds a relative redirect URL, and for `cloudflare` when the
  Worker file or a `wrangler.jsonc` naming it is missing next to the source.
- The Markdown alternate and the search index leave the form out; the form
  page's Markdown alternate says the form is on the HTML page.
- Bulma: `form/tools` and `form/input-textarea` are already in the module list;
  the "only for the site search" comment changes, and the existing test keeps
  the list in step with the new template.
- README: a "Contact form" section per backend; configuration reference rows
  (checked by the existing test); Content-Security-Policy notes (`form-action
  'self'`; for Cloudflare also `script-src`/`frame-src
  https://challenges.cloudflare.com`; the endpoint's origin for `custom`);
  enabling Netlify's form detection in its dashboard; for Cloudflare, Email
  Routing with a verified destination address and the Turnstile widget setup.
  Schema, `vados.allium`, CHANGELOG.

## Cloudflare costs for #93

- Checked in Cloudflare's docs on 2026-12-10: sending to verified destination
  addresses is free on all plans, including Workers Free with only Email
  Routing set up, and doesn't count toward the paid quota. Workers Paid
  (from $5 a month) is only needed to send to arbitrary recipients, so a
  contact form that mails the site owner works on the free plan.
- The README's Cloudflare contact form section says so: the free plan is
  enough, the destination address must be verified in Email Routing, and
  Workers Paid starts at $5 a month for anyone who outgrows it. It adds the
  date the pricing was checked, since prices change.
- Still to confirm when implementing: that the `ratelimits` binding is
  available on Workers Free; if it isn't, the README says so and the Worker
  skips rate limiting when the binding is missing.

## Progress for #93

Implemented on branch `contact-form` (uncommitted), 2026-12-10.

- [x] Plan drafted; scope, init and field decisions confirmed; Dutch labels
  from the reference form; the custom-backend comment on #93 folded in.
- [x] `ContactConfig` in `main.json` (`src/config_files.rs`), regenerated
  schema, unknown-key inspection, configuration reference rows.
- [x] `src/contact.rs`: form template (`templates/contact_form.html`), UiText
  in en/nl/de/fr/es, vados-made form, thank-you and (Cloudflare) error pages,
  main menu entry, Markdown-alternate note, Turnstile script on the form page
  only.
- [x] Netlify (`name`, `data-netlify`, `netlify-honeypot`, `form-name`),
  Cloudflare (`/api/contact`, Turnstile widget) and custom (`endpoint`,
  optional `honeypotField`, `hiddenFields`) markup. Integration tests read the
  minified output for each backend.
- [x] `check` findings in `src/check/contact.rs`; `--check-links` no longer
  follows a posting form's `action`.
- [x] `vados contact enable|disable` (`src/authoring/contact.rs`,
  `src/cli/contact.rs`): keeps `$schema`, refuses unknown keys and invalid
  input without writing, drops the old backend's settings on a switch, writes
  the Worker once and prints the `wrangler.jsonc` settings when missing.
- [x] Worker `assets/cloudflare/contact-worker.js` with 16 Node tests
  (`tests/worker/contact.test.mjs`, stubbed bindings and Siteverify), added as
  a step in the CI browser job.
- [x] `init` asks for hosting (Netlify, Cloudflare, elsewhere) and a contact
  form; writes `netlify.toml`, or `wrangler.jsonc` plus the Worker, or
  neither; the scaffolded README covers deployment, the contact form setup
  and Cloudflare costs. A scaffolded Cloudflare project passes `check` apart
  from the Turnstile key that comes later.
- [x] Browser checks: labels, required fields, honeypot out of the
  accessibility tree, keyboard order, label contrast in both colour schemes,
  an empty form not sent, a filled one posting to the thank-you page.
- [x] README (Getting started, authoring commands, Contact form section,
  Hosting, Bulma comment), CHANGELOG, `vados.allium` (`allium check`: no
  errors, the same four warnings as before).
- [x] Locally: formatting, Clippy with default and no default features
  (`-D warnings`), the full test suite, `cargo +1.88.0 check --all-targets
  --locked`, the Worker tests and all 974 browser checks (with the system
  Chromium).
- [x] [PR #94](https://github.com/gklijs/vados/pull/94) merged as `5202606`;
  build, browser (with the Worker tests) and minimum-Rust-version checks passed in CI.
- [ ] Maintainer: one test submission through a `custom` provider; a draft
  Netlify deploy with form detection on receives a submission;
  proneurodiversiteit.nl (or a test Worker) sends a real email and redirects,
  with Turnstile and the rate limit active.
- [ ] Confirm the `ratelimits` binding is available on Workers Free (docs
  search gave no answer); the Worker skips rate limiting without it.
- [ ] Follow-up: a `contact` method in vados-swamp.

Deviations from the decisions above:

- The Worker is plain JavaScript with JSDoc types, not TypeScript: it needs no
  build step, and the local Node has no TypeScript support.
- Settings for another backend are warnings (they are ignored), not errors.
  A missing or unknown `backend` or field fails reading `main.json` as a whole,
  like any other enum, rather than having a finding of its own.
- `turnstileSiteKey` is optional (a warning without it), so `init` can
  scaffold before a widget exists; the Worker verifies tokens only when
  `TURNSTILE_SECRET_KEY` is set.
- The page vados makes for the form is unlisted, so it stays out of the
  sitemap; the main menu entry links it and it isn't noindexed.
- The init conflict check now also covers `wrangler.jsonc` and
  `worker/contact.js`, whichever host is chosen.
