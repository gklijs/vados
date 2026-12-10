# 0.7.0 release handoff

## What 0.7.0 is

Contact forms (#93) with Netlify, Cloudflare and custom backends, `init`
hosting and contact prompts, the dependency updates of #95, the verified Luma
support (#50), and, added after the release candidate, social links to the
site's own pages (an envelope for the contact form).

## Release candidate evidence (0.7.0-rc.1)

- Tag `v0.7.0-rc.1` on `971a287`: CI, Audit and the release workflow passed;
  the GitHub prerelease has both Linux musl archives. The tagged schema URLs
  resolve and match source; `main.schema.json` describes `contact`.
- proneurodiversiteit.nl runs the contact form on Cloudflare with the
  downloaded static rc.1 binary (deploy `eb2bd4e`): Email Routing with a
  verified destination, Turnstile, and the Worker with its `send_email`,
  `ratelimit` and secret bindings, all accepted on the account's plan. Before
  deploying, `wrangler dev` checked the bundle (form, 405 on GET, honeypot,
  valid and empty submissions, the rate limit after five, Turnstile failures).
  After deploying, a real message arrived as intended.
- rc.1 was not published to crates.io.

## Preparation (2026-12-10)

Branch `internal-social-links`, from `main` at `971a287`: the social link
change and the release, together.

- Social links to a site path open in the same tab without `rel="me"`, stay
  out of `sameAs`, and are checked against the pages; README, schema, spec.
- `Cargo.toml` and `Cargo.lock` set to `0.7.0`; the changelog's `0.7.0`
  section holds everything since 0.6.0, with a short rc.1 history entry.

Passed locally: formatting, Clippy with default and no default features,
the full suite (with a new integration test for site-path social links),
`cargo +1.88.0 check --all-targets --locked`, all 974 browser checks, the
release workflow's package and archive steps with the host binary (checksum,
notices, `vados 0.7.0`, fixture generation), release-notes extraction, and
`cargo publish --dry-run --locked`.

## Prepared PR

Title: Let social links point at the site's own pages, and release 0.7.0

Description:

A social link to a path on the site, such as an envelope for the contact
form, opens in the same tab without `rel="me"`, stays out of the structured
data's `sameAs`, and `check` warns when it matches no page. Then release
0.7.0: set the version and publish the accumulated changelog under 0.7.0,
keeping a short rc.1 entry. Refs #93.

Passed locally: as above. Pending: CI on the PR, then the release workflow's
musl builds after tagging.

## Release sequence

1. Commit, push and open the PR; merge after CI passes.
2. Tag the merged commit `v0.7.0` and push the tag. The workflow publishes a
   normal GitHub release with notes from the `0.7.0` section.
3. Check both musl jobs; download each archive and checksum, verify them and
   the bundled notices, and run the x86_64 binary.
4. Check the four `v0.7.0` schema URLs.
5. `cargo publish --locked`, then `cargo info vados@0.7.0 --registry crates-io`.
6. proneurodiversiteit.nl: `build.sh` to `0.7.0` and `$schema` addresses to
   `v0.7.0`, on a branch from its pulled `main`; merge to deploy, and check
   the envelope opens `/contact` in the same tab.
