# 0.7.0-rc.1 handoff

The first 0.7 release candidate: contact forms (#93) with Netlify, Cloudflare
and custom backends, `init` hosting and contact prompts, the dependency
updates of #95 (jiff 1.1, minifier 0.5, walkdir 3) and the verified Luma
support (#50). Its main purpose is a real Cloudflare deployment of the contact
form on proneurodiversiteit.nl with a released binary.

## Preparation (2026-12-10)

Branch `prepare-0.7.0-rc.1`, from `main` at `a0e646b`.

- `Cargo.toml` and `Cargo.lock` set to `0.7.0-rc.1`; the accumulated
  changelog moved into a dated `0.7.0-rc.1` section, leaving `Unreleased`
  empty. The release workflow's notes step extracts that section.
- No code or dependency changes beyond the version.

Passed locally:

- Formatting, Clippy with default and no default features (`-D warnings`),
  the full test suite and `cargo +1.88.0 check --all-targets --locked`.
- Release build reports `vados 0.7.0-rc.1`.
- The release workflow's package and archive steps, replayed with the host
  (glibc) binary: archive, checksum, bundled icon notices, `--version`, and
  generating the `vados_bass` fixture.
- `cargo package --locked --offline` builds the source package, which
  includes the contact form template and the Cloudflare Worker.

Not exercised locally: the static musl builds and aarch64 execution, which
only run in the tag-triggered release workflow.

## Prepared PR

Title: Prepare 0.7.0-rc.1

Description:

Prepare the first 0.7 release candidate, to test the contact form on a real
Cloudflare site with a released binary. Set Cargo.toml and Cargo.lock to
`0.7.0-rc.1` and give the accumulated changelog its own dated section. No
code or dependency changes. Refs #93, #50.

Passed locally: formatting, Clippy (both feature sets), full suite, minimum
Rust version, the release workflow's packaging and archive smoke steps with
the host binary, and the source package build. Pending: CI on the PR, then
the release workflow's musl builds after tagging.

## Release sequence

1. Review, commit and push the preparation; merge after CI passes.
2. Tag the merged commit `v0.7.0-rc.1` and push the tag. The tag must match
   Cargo.toml. The workflow publishes a GitHub **prerelease** with notes from
   the `0.7.0-rc.1` changelog section. It doesn't publish to crates.io.
3. Check both musl jobs and their archive smoke tests; download each archive
   and checksum, verify them and the bundled notices, and run the x86_64
   binary locally.
4. Check the tagged schema URLs, such as
   `https://raw.githubusercontent.com/gklijs/vados/v0.7.0-rc.1/schemas/main.schema.json`,
   and that `main.schema.json` describes `contact`.
5. proneurodiversiteit.nl on Cloudflare (`~/projects/vados_pro_neurodiversity`):
   - set `VADOS_VERSION` in `build.sh` to `0.7.0-rc.1`;
   - `vados contact enable --source root --backend cloudflare --field firstName
     --field lastName --field email --field phone --field message`, and add the
     printed settings to `wrangler.jsonc` with the real addresses;
   - in the Cloudflare dashboard: Email Routing on the domain with the
     destination address verified, a Turnstile widget (site key into
     `main.json`, secret with `npx wrangler secret put TURNSTILE_SECRET_KEY`);
   - deploy, send one real message, and check the email (Reply-To), the
     thank-you page, a refused submission landing on the error page, and the
     rate limit. This also settles whether the `ratelimits` binding works on
     the account's plan.
6. Optionally scaffold a fresh site with the released candidate for each
   host: Netlify (`VADOS_VERSION = "0.7.0-rc.1"`, form detection) and
   Cloudflare (`wrangler.jsonc` and the Worker deploy as scaffolded).
7. If these pass, prepare 0.7.0 with its final changelog and version, and
   publish to crates.io by hand as before.
