+++
participants = ["crates/gui/farhelm-gui","crates/farhelm-desktop","vendor","packaging","packaging/installer","releasing","crates","scripts"]
parts = ["security"]
+++

# The test-automation bridge never ships

The GUI's test-automation bridge (the vendored `gpui-agent`, behind the GUI crate's `agent` cargo feature) lets a
process drive the running app through an unauthenticated socket: the tooling in `scripts/gui-agent.py` uses it to click
and read the app in development runs (`docs/gui-agent.md`). Several modules keep it out of every build a user runs: the
feature's compile guard in the GUI, the vendored bridge, the release build script `scripts/build-desktop-binary.sh`, and
the gui-agent tooling.

## Summary

- R-12NBF: The test automation bridge is a cargo feature that shipped builds and devbuilds never enable.
- R-0WZT4: A check fails the build if a release or devbuild profile contains the bridge feature.
- R-TJG0J: After building, the release build script checks the file to be archived and refuses three kinds of binary: no
  installer marker, test bridge present, or failing `--licenses` (detail).
- R-SY01J: The script reads the installer's marker text and the bridge's socket variable from the files that define
  them, so the checks cannot drift.
- R-M3YFJ: `build-desktop-binary.sh --self-test` exercises each refusal against stand-in files and builds nothing.
- R-SKSR3: Bridge runs use a private 0700 directory.

## Rules

### R-12NBF: Shipped builds never carry the bridge

The bridge is the `agent` feature of `crates/gui/farhelm-gui` (enabled through `crates/farhelm-desktop`'s own `agent`
feature).

Why: its socket is unauthenticated, and local agent sessions run as the same user, so with the bridge in a build any
agent could click Allow on its own approval card.

enforced_by: check:scripts/build-desktop-binary.sh --self-test, review

### R-0WZT4: The build refuses the bridge

Today two checks hold it: `crates/gui/farhelm-gui/src/agent_startup.rs` refuses to compile the `agent` feature into an
optimized build, and the release build script refuses an artifact that carries the bridge (R-TJG0J).

enforced_by: check:scripts/build-desktop-binary.sh --self-test, review

### R-TJG0J: The release build checks the artifact

After the build, `scripts/build-desktop-binary.sh` checks the very file about to be archived rather than trusting
earlier checks, and refuses three kinds of binary:

1. one without the fixed text `scripts/install.sh` looks for, which the installer would turn away;
2. one carrying the test-automation bridge (the GUI's `agent` feature, whose unauthenticated socket lets any process of
   the same user drive the app; `docs/gui-agent.md`, "Why the bridge never ships");
3. one whose `--licenses` fails or does not print the dependency notices that must travel with the binary.

Why: a tag can point at a commit no other check ran on, and each failure would go unnoticed until a Mac user installed
the binary.

enforced_by: check:scripts/build-desktop-binary.sh --self-test

### R-SY01J: The checks read what they guard

The script reads the installer's marker text from `scripts/install.sh` and the bridge's socket variable name
(`SOCKET_ENV` in `vendor/gpui-agent/crates/protocol/src/lib.rs`) from the files that define them, so neither check can
drift from what it guards.

enforced_by: check:scripts/build-desktop-binary.sh --self-test, review

### R-M3YFJ: The script's self-test

enforced_by: check:scripts/build-desktop-binary.sh --self-test

### R-SKSR3: A private directory for the bridge socket

The bridge socket sits in a 0700 directory because it is unauthenticated.

enforced_by: review
