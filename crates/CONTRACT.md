+++
summary = "Workspace-wide crate rules: layering, the crate map, state-directory claims, lints, test-support crates."
exports = ["crates/farhelm","crates/farhelm-desktop","crates/farhelm-helm","crates/farhelm-proto","crates/farhelm-supervisor"]

[[owns]]
path = ".config/nextest.toml"
tag = "permanent"
reason = "workspace test-run configuration; nextest reads it there"

[[owns]]
path = "Cargo.lock"
tag = "permanent"
reason = "workspace lockfile; cargo requires it at the root"

[[owns]]
path = "Cargo.toml"
tag = "permanent"
reason = "workspace manifest; cargo requires it at the root"

[[owns]]
path = "deny.toml"
tag = "permanent"
reason = "cargo-deny dependency policy over the workspace graph"

[[owns]]
path = "rust-toolchain.toml"
tag = "permanent"
reason = "toolchain pin for the workspace; rustup reads it at the root"

[[owns]]
path = "scripts/check-crate-layering.py"
tag = "permanent"
reason = "enforces this module's layering rules; repo tooling stays in scripts/"

[[owns]]
path = "scripts/test-check-crate-layering.py"
tag = "permanent"
reason = "tests of the layering checker"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "fifteen layering, state-directory, test-support and lint rules with short details; their one-line summaries come to about 22% of a small file"
+++

# crates: what the workspace promises its consumers

The consumers of the crate workspace as a whole are the release, packaging and provisioning paths that ship its
binaries. Each crate's own promises are in that crate's CONTRACT; how the crates fit together is in this module's
`INTERNALS.md`.

## Summary

- R-F84Q2: `farhelm` is the single multi-call artifact provisioning ever moves to a host; `farhelm-desktop` is a second
  release binary for the Mac desktop alone, never provisioned to a host.
- R-20YJ5: The `farhelm-fixtures` package is a test-only binary that is never shipped; the product binary carries no
  fixtures.

## Rules

### R-F84Q2: One provisioned artifact

enforced_by: review

### R-20YJ5: Test fixtures never ship

The package opts out of the release (`dist = false` in `crates/farhelm-fixtures/Cargo.toml`). It provides the fake agent
that stands in for Claude Code and Codex in integration and e2e tests; its scripts are listed in
`crates/farhelm-fixtures/src/fake_agent.rs`.

enforced_by: lint:crates/farhelm-fixtures/Cargo.toml::dist = false, review
