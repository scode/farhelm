# Terminal host: changing the crate

Rules for changing `crates/terminal-host/` itself and how tests start its hosts. Its own specification,
`crates/terminal-host/SPEC.md`, has the change policy every change follows; `crates/terminal-host/TESTING.md` has the
test bar in detail.

## Summary

- R-65S99: The terminal-host crate is self-contained: no dependency on any other Farhelm crate, no Farhelm concepts in
  its code, `libc` its only runtime dependency.
- R-ZKG1R: The terminal host crate has a higher test bar than the rest of the workspace (real ptys, golden frames per
  protocol version, property tests, at least 95% line coverage, mutation testing).
- R-JDG82: Tests start terminal hosts in separate processes because a host forks: the e2e suite from the built
  `farhelm`, the supervisor's unit tests (glibc Linux and macOS) from a fresh invocation of their own test binary.

## Rules

### R-65S99: A self-contained crate

The workspace's layering rule R-3P6FJ already forbids the dependency on other Farhelm crates; this rule adds that no
Farhelm concept appears in the crate's code and that `libc` is its only runtime dependency.

Why: running hosts outlive every update.

enforced_by: review

### R-ZKG1R: The host's own test bar

Terminal hosts are tested against real hosts on real ptys. The crate's test bar is in `crates/terminal-host/TESTING.md`:
real-pty tests of the built binary, golden fixtures of every frame of every protocol version, property tests, at least
95% line coverage and mutation testing. The suite also runs in the focused macOS CI job. The bar is higher than the rest
of the workspace's.

Why: a running host outlives every release that could fix it.

enforced_by:
test:crates/terminal-host/tests/protocol_codec.rs::every_message_has_a_golden_fixture_and_every_fixture_a_message,
review

### R-JDG82: Tests start hosts in separate processes

The Rust e2e suite starts hosts from the built `farhelm`. On glibc Linux and macOS, the supervisor crate's unit tests
start them from a fresh invocation of their own test binary, before its test runner starts.

Why: a host forks.

enforced_by: review
