+++
summary = "How shipped artifacts are assembled: the desktop generic package, icons and marks, the release build mark."
depends = ["crates/farhelm","crates/farhelm-desktop","crates/farhelm-helm"]
implements = ["install-local","app-updates"]

[[owns]]
path = "scripts/build-desktop-binary.sh"
tag = "move"
reason = "build-command of the desktop generic package (dist.toml); belongs beside packaging/farhelm-desktop/"
+++

# Packaging: what the shipped artifacts promise

How Farhelm's release artifacts are put together, as far as the installer, the release pipeline and provisioning rely on
it. The installer itself is the child module `packaging/installer`.

## Summary

- R-DT3KE: `FARHELM_RELEASE_BUILD` (set, non-empty) marks a release build and does two things: helms default to
  downloading host payloads from their own release, and `farhelm internal build-info` reports `release-build=yes` for
  release validation.
- R-AKDGJ: Beyond R-A2BX8, replacing the desktop app and CLI pair never re-issues what running sessions hold, so newer
  binaries keep accepting those values.

## Rules

### R-DT3KE: The release build mark

A release build is marked by `FARHELM_RELEASE_BUILD`, set and not empty while the crates compile. The mark does exactly
two things: `crates/farhelm-helm/build.rs` turns it into `cfg(farhelm_release_build)` (exposed as
`farhelm_helm::RELEASE_BUILD`), which both makes a helm (the desktop app's embedded one included) default to downloading
its host payloads from its own version's release instead of having none (the provisioning rules say what follows from
that), and makes `farhelm internal build-info` report `release-build=yes` for `sign-sums.yml`'s pre-signing check
(R-AT403, R-Q0D7T). The release workflow exports it for every build job.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::production_payloads_selects_by_payload_selection_and_release_build, review

### R-AKDGJ: Replacing the pair leaves running sessions alone

Beyond R-A2BX8: an update replaces the desktop app and the CLI together, and that replacement never re-issues what
running sessions already hold. That is why newer binaries keep accepting those values.

enforced_by: review
