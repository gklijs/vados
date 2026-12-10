# 0.6.0 release handoff

## Published GitHub release

The maintainer pushed `c347570` and the `v0.6.0` tag. The normal
[GitHub release](https://github.com/gklijs/vados/releases/tag/v0.6.0) is published.
[CI](https://github.com/gklijs/vados/actions/runs/43616569655),
[Audit](https://github.com/gklijs/vados/actions/runs/43616569557) and
[Release](https://github.com/gklijs/vados/actions/runs/43616569561) passed.
Both downloaded Linux archive checksums and icon notices match. The downloaded
x86_64 binary reports `vados 0.6.0`; ARM execution passed in release CI. All four
public stable schema URLs resolve and their JSON matches source.
Downloads are under `/tmp/vados-published-060/`.

The first crates.io upload was rejected because `static-site-generator` exceeds
its keyword length limit. Commit `a763890` replaces it with `static-site`.
All five keywords satisfy the reported length limit and local character checks;
`cargo publish --dry-run --allow-dirty --locked` passed with registry access,
including source-package compilation. It did not upload anything. Log:
`/tmp/vados-060-publish-dry-run.log`. The keyword-only change does not require
a package-version bump after a rejected upload or rebuilding GitHub binaries.
Its [CI](https://github.com/gklijs/vados/actions/runs/43616723849) and
[Audit](https://github.com/gklijs/vados/actions/runs/43616723871) passed.
`cargo info vados@0.6.0 --registry crates-io` subsequently downloaded the
published crate and confirmed version 0.6.0 and its corrected keywords.
The [crates.io release](https://crates.io/crates/vados/0.6.0) is confirmed;
stable release publication is complete.

## Prepared PR

Title: Release vados 0.6.0

Promote the validated 0.6.0-rc.1 candidate to stable. Update the package and
lockfile version and publish the accumulated changelog under 0.6.0, preserving
the RC history. Runtime code and dependency versions are unchanged from the RC.
Include the RC validation record and current plan progress. Refs #58, #65.

RC evidence: full Rust suite, browser tests, minimum Rust version, dependency
audit, both native Linux musl archive smoke tests, downloaded checksums and
licences, published schemas, all four swamp_sites builds, editor language-service
checks, and a real Netlify draft deployment passed. See `docs/rc1-release.md`.
Netlify's build ran through the local CLI; hosted build workers and a graphical
editor session were not tested. Two downstream swamp_sites checks blocked by
the sandbox remain recorded follow-ups, not completed validation.

Stable-version local checks passed: offline release build, 11 focused
schema/scaffold tests, formatting, Clippy with default and no default features,
`cargo package --locked --offline
--allow-dirty` including compilation of the packaged crate, and the release
workflow's host archive/checksum/notice/version/fixture/notes smoke checks.
The notes check selects the 0.6.0 section and classifies it as a normal release.
Logs are `/tmp/vados-060-package.log` and
`/tmp/vados-060-release-smoke.log`.
Full stable-commit CI and tag-triggered Linux release builds subsequently passed
as recorded above.
If pushed on a feature branch, use this text for the focused PR. A direct push
to main needs no PR. Commit, push and tag operations remain with the maintainer.

## Publication

1. Review, commit and push these changes. Wait for CI and Audit on the exact
   stable commit to pass.
2. Tag that reviewed commit `v0.6.0` and push the tag. The release workflow
   builds and tests both static Linux binaries and publishes a normal GitHub
   release using the 0.6.0 changelog section.
3. Check release CI, downloaded checksums, notices and the four stable schema
   URLs. Stable schema URLs do not exist until the tag is pushed.
4. Publishing to crates.io remains a separate manual `cargo publish` step;
   the GitHub workflow does not publish the crate.

The maintainer completed commits, pushes, tagging and publication. The agent
verified the release and updated this record locally.
