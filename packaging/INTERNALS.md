# Packaging: changing how the desktop artifact is built

The installer assembles the app from the two Mac archives.

## Summary

**The artifact pair**

- R-PMV86: The desktop app `farhelm-desktop` (GPUI, helm embedded) ships as an executable and icon. The installer
  assembles the bundle.

- R-2FTFZ: The desktop app and local CLI belong to the same workspace version.
- R-X3N6Y: Build the native app with `cargo build --release --locked -p farhelm-desktop`.
- R-YS310: The desktop archive carries the icon beside the executable.
- R-EX39N: Both packages resolve to the same tagged version.
- R-0P29T: The desktop builder refuses to start without the release mark.

## Rules

### R-PMV86: The installer assembles the Mac bundle

The build ships the bare binary with its data files.

enforced_by: review

### R-2FTFZ: One artifact pair

The desktop app and the CLI come from one workspace version. The app embeds `farhelm-helm` and runs its supervisor
through the CLI: it uses a local supervisor that already answers, or spawns `farhelm supervisor run` when none does. It
finds the CLI as its sibling, except in the side-by-side layout (R-KG9RG).

enforced_by: review

### R-X3N6Y: An ordinary cargo build

The GPUI app draws its own window, so there is no web bundle, no asset handler and no dx anywhere in the app's build.

enforced_by: review

### R-YS310: The icon travels inside the archive

The build script stages `Farhelm.icns` with the executable so the installer needs no additional download. After editing
`packaging/farhelm-desktop/icon.svg`, render it to the adjacent `icon.png` at 1024×1024, keeping the margin transparent.
Wrap the PNG verbatim in one `ic10` chunk after the eight-byte ICNS header to regenerate `Farhelm.icns`. macOS scales it
for the other sizes.

enforced_by: check:releasing/test-payloads.py, review

### R-EX39N: Both packages inherit the workspace version

The preflight checks locked Cargo metadata for both binaries before the build. A missing package must fail the release
before any assets reach GitHub.

enforced_by: review

### R-0P29T: The build script refuses an unmarked build

Why: an unmarked app embeds a helm that refuses to add or update a remote host unless it is given a payload directory
(R-DT3KE), and nothing else would notice until a user tried.

enforced_by: check:scripts/build-desktop-binary.sh --self-test
