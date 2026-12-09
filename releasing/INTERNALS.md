# Releasing: changing the release machinery

Rules for changing how releases are built and published: the build targets and the runners they need, cargo-dist's own
metadata, and the Homebrew decision. Published release notes stay as published (R-T9XA9). `dist-workspace.toml`'s header
explains the machinery itself; `releasing/AGENTS.md` is the procedure.

## Summary

**Build targets and runners**

- R-VR36A: Linux supervisor artifacts are static `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, built by
  cargo-dist on a native runner per architecture with `musl-tools`.
- R-MMY0M: Linux artifacts are static musl so that binaries provisioning drops on machines Farhelm does not control are
  free of glibc version skew.
- R-37ZW7: Mac artifacts (`aarch64-apple-darwin`: `farhelm` and `farhelm-desktop`) are built natively on a macOS runner;
  the Darwin `farhelm` doubles as the remote Mac supervisor payload.
- R-SZXJV: Mac artifacts are not cross-built from Linux, and the macOS runner stays: zig cannot link Apple frameworks
  without a licensed macOS SDK, and cross ships no darwin images.
- R-YQ3RV: Mac signing and notarization are deferred (D11) and artifacts ship unsigned; if that changes, signing becomes
  another reason for the macOS runner.
- R-JJPMT: zig remains the toolchain for devbuild's Linux cross-builds on a Mac.

**Checksums and metadata**

- R-BG01Y: cargo-dist's own release metadata on GitHub (dist-manifest.json, per-archive `.sha256`, lowercase
  `sha256.sum`) is unsigned and Farhelm never reads it.
- R-XK6S0: The helm, the updater and `install.sh` check downloads against the uppercase `SHA256SUMS` on get.farhelm.io,
  never dist's lowercase `sha256.sum`; the helm and the updater authenticate it with `SHA256SUMS.minisig`, while a
  hand-run `install.sh` does not verify the signature (R-3SHMM).

**Decisions about the release record**

- R-CV80N: Homebrew distribution remains deferred, with no publishing model selected.

## Rules

### R-VR36A: Linux targets

`musl-tools` provides the C half of the link. Audited: rusqlite-bundled static musl builds work for both targets.

enforced_by: check:scripts/check-static-elf.sh, review

### R-MMY0M: Why static musl

Static musl sidesteps glibc version skew across Ubuntu releases.

Why: provisioning drops binaries on machines Farhelm does not control.

enforced_by: check:scripts/check-static-elf.sh, review

### R-37ZW7: Mac targets

The Mac artifacts are built on a macOS runner with the native toolchain. `farhelm-desktop` stays local to the desktop
installation; it is not a provisioning payload.

enforced_by: review

### R-SZXJV: No cross-built Mac artifacts

Cross-building the Mac artifacts from Linux was audited and rejected. The GPUI app links Apple frameworks of its own
(AppKit, Metal, Core Text, among others), so the reason holds.

Why: zig cannot link Apple frameworks without a licensed macOS SDK, and cross ships no darwin images.

enforced_by: review

### R-YQ3RV: Mac artifacts ship unsigned

Signing and notarization of the Mac artifacts are deferred (decision D11 of the release setup, which
`dist-workspace.toml`'s header cites), so signing is not among today's reasons for the macOS runner. It would become one
if that changes.

enforced_by: review

### R-JJPMT: zig for devbuild

devbuild's Linux cross-builds, run on a Mac, use zig through cargo-zigbuild (`scripts/devbuild-mac.sh`).

enforced_by: review

### R-BG01Y: cargo-dist's metadata is never read

A release also carries cargo-dist's own metadata on GitHub: dist-manifest.json, a `<archive>.tar.gz.sha256` beside each
of the four archives, and a lowercase `sha256.sum` over what dist built. None of it is signed, and Farhelm reads none of
it. What the validation job requires of it is R-46SJX.

enforced_by: review

### R-XK6S0: The checksum file that matters

`SHA256SUMS` (uppercase, served on get.farhelm.io, the file `SHA256SUMS.minisig` authenticates) is what the helm, the
updater and `install.sh` verify against. Dist's lowercase `sha256.sum` looks like it but is not that file. The helm and
the updater verify the signature, and the updater hands the verified checksums to the `install.sh` it runs; a hand-run
`install.sh` trusts get.farhelm.io over HTTPS and does not verify the signature (R-3SHMM).

enforced_by: review

### R-CV80N: Homebrew is deferred

enforced_by: review
