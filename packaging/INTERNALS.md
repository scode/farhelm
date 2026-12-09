# Packaging: changing how the desktop artifact is built

Rules for changing how `farhelm-desktop` reaches a release: the cargo-dist descriptions in
`packaging/farhelm-desktop/dist.toml` and `dist-workspace.toml`, and the build script `scripts/build-desktop-binary.sh`.
The installer that turns the archives into `Farhelm.app` is `packaging/installer`.

## Summary

**The artifact pair**

- R-PMV86: The desktop app `farhelm-desktop` (GPUI, helm embedded) is released as a bare binary archive built by
  cargo-dist; the installer assembles the `.app`.
- R-2FTFZ: `farhelm-desktop` and `farhelm` are one artifact pair of one workspace version; the app runs its local
  supervisor through that CLI, reusing one that answers or spawning one.
- R-X3N6Y: The release `farhelm-desktop` is an ordinary `cargo build --release --locked -p farhelm-desktop`, with no web
  bundle, asset handler or dx.

**Two cargo-dist descriptions**

- R-G02WQ: cargo-dist describes the app twice and exactly one ships: the crate with `dist = false`, and a generic
  package in `packaging/farhelm-desktop/dist.toml`.
- R-YS310: The generic package carries the icon in its archive through its `binaries` list (dist 0.32 ignores a generic
  `include`), so `install.sh` assembles from checksummed files.
- R-83XFN: Neither cargo-dist description is redundant: dropping either breaks the desktop archive (consequences in
  detail).
- R-EX39N: The version duplicated into `packaging/farhelm-desktop/dist.toml` must track the workspace version; a unit
  test holds it.
- R-0FY2W: Replacing the generic dist package (for example by the cargo package with an icon `include`) changes release
  machinery and is the maintainer's decision.
- R-0P29T: `scripts/build-desktop-binary.sh` refuses to start without `FARHELM_RELEASE_BUILD`, before any compiling.

## Rules

### R-PMV86: The desktop app ships as a bare binary

The desktop app is `farhelm-desktop` (`crates/farhelm-desktop`), the GPUI app with the helm embedded in its process. It
is released as a bare binary rather than a `.app` bundle: cargo-dist builds it alongside `farhelm` and publishes it as
its own archive, and the installer assembles the bundle.

enforced_by: review

### R-2FTFZ: One artifact pair

The desktop app and the CLI come from one workspace version. The app embeds `farhelm-helm` and runs its supervisor
through the CLI: it uses a local supervisor that already answers, or spawns `farhelm supervisor run` when none does. It
finds the CLI as its sibling, except in the side-by-side layout (R-KG9RG).

enforced_by: review

### R-X3N6Y: An ordinary cargo build

The GPUI app draws its own window, so there is no web bundle, no asset handler and no dx anywhere in the app's build.

enforced_by: review

### R-G02WQ: Two descriptions, one shipped

`crates/farhelm-desktop` (the Cargo package) carries `[package.metadata.dist] dist = false`.
`packaging/farhelm-desktop/dist.toml` declares a generic (non-Cargo) dist package of the same name in the hybrid
workspace `dist-workspace.toml` defines. Its `build-command` is `scripts/build-desktop-binary.sh`, which builds the
crate with cargo, checks the binary and stages it with `Farhelm.icns` for archiving.

enforced_by: review

### R-YS310: The icon travels in the binaries list

The generic package stays because it carries the icon, which the archive needs beside the binary so `install.sh` can
assemble the bundle from files the release's checksums cover. It carries it through its `binaries` list, since dist 0.32
silently ignores a generic package's `include` (`packaging/farhelm-desktop/dist.toml` explains).

Why: `install.sh` must assemble the bundle only from files the release's checksums cover.

enforced_by: review

### R-83XFN: Both descriptions are needed

Without the generic package the release has no desktop archive the installer accepts. Without the `dist = false` it
grows a second `farhelm-desktop` archive with no icon in it.

enforced_by: review

### R-EX39N: The duplicated version

This is the cost of the two descriptions. The test reads `packaging/farhelm-desktop/dist.toml` and compares its version
with `[workspace.package].version`.

enforced_by: test:crates/farhelm-helm/src/provisioning/assets.rs::desktop_dist_package_version_matches_the_workspace

### R-0FY2W: Replacing the generic package

The likely simpler replacement is the cargo package itself with an `include` for the icon, which does reach dist's plan.
But replacing the generic package changes release machinery (`dist-workspace.toml` lists it), which is the maintainer's,
and nobody has checked that the replacement gives the archive the same layout and the icon the same file mode.

enforced_by: review

### R-0P29T: The build script refuses an unmarked build

Why: an unmarked app embeds a helm that refuses to add or update a remote host unless it is given a payload directory
(R-DT3KE), and nothing else would notice until a user tried.

enforced_by: check:scripts/build-desktop-binary.sh --self-test
