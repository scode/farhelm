#!/bin/bash
# Build the workspace's Rust tests in two steps, so that the build fits a `large` boat's 16 GB: every test binary but
# the helm's own unit tests first, then those alone. Compiling them is the largest single step of the build, and one
# `cargo test --workspace` runs it beside the supervisor's and the GUI's unit tests, the next largest
# (efforts/compile-memory.md has the measurements, and this script goes away once that effort splits the helm).
#
# The second step is the whole selection again rather than `-p farhelm-helm`, so Cargo picks the same dependency
# features in both and reuses everything the first step built. A later `cargo nextest run` of the workspace reuses it
# too.
#
# Usage: build-workspace-tests.sh [cargo argument...], from the checkout root. Extra arguments go to both steps.
set -u
cargo test --locked --no-run --workspace --exclude farhelm-desktop --exclude farhelm-helm "$@" || exit
exec cargo test --locked --no-run --workspace --exclude farhelm-desktop "$@"
