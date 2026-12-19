# OutOfDescriptors::drop likely panics with EINVAL on macOS when RLIMIT_NOFILE starts at RLIM_INFINITY

Reviewed commit: 292eaa87a97c3814b0793cf918798b8d19dfae3a

## TLDR

Likely (unverified on macOS): the new descriptor-exhaustion unit tests in `crates/agent-host`
(`running_out_of_descriptors_pauses_accepting` and `listen_reports_a_socket_that_cannot_be_created`) also run in the
macOS CI job, and appear set to panic on drop with `EINVAL` on a macOS shell or runner whose soft `RLIMIT_NOFILE` starts
at `RLIM_INFINITY` (`ulimit -n unlimited`), per macOS `setrlimit(2)` documentation.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### OutOfDescriptors::drop fails with EINVAL on macOS when the test process starts with soft RLIMIT_NOFILE at RLIM_INFINITY

Reviewer record `agent-host-and-spec-docs-tooling/f2` (finding, log line 2); location:
`crates/agent-host/src/host.rs:3654-3670`.

- Reviewed commit: `292eaa87a97c3814b0793cf918798b8d19dfae3a` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: likely (unverified premise: not executed on macOS to confirm exact XNU version behavior for `getrlimit` ->
  `setrlimit` round-trip when `ulimit -n unlimited`, though documented by macOS `setrlimit(2)`)
- `proposed_drop`: none
- `possible_cover`: `FILTER.md` ("Harm whose route is not established in shipped code") — kept because macOS
  `setrlimit(2)` COMPATIBILITY explicitly documents rejecting `rlim_cur = RLIM_INFINITY` for `RLIMIT_NOFILE`, though the
  test was not executed on macOS to confirm exact XNU behavior.

- In commit 292eaa87a97c3814b0793cf918798b8d19dfae3a (#5698), `OutOfDescriptors::new`
  (`crates/agent-host/src/host.rs:3616-3642`) saves the process's current `RLIMIT_NOFILE` via `getrlimit`, lowers
  `rlim_cur` to `first + 8` (a small finite number), and then `OutOfDescriptors::drop`
  (`crates/agent-host/src/host.rs:3654-3670`) unconditionally calls `libc::setrlimit(libc::RLIMIT_NOFILE, &self.old)`
  and asserts it returns `0`.
- On macOS (Darwin/XNU strict POSIX `setrlimit(2)`), `getrlimit(RLIMIT_NOFILE)` can report `rlim_cur == RLIM_INFINITY`
  (when inherited from `ulimit -n unlimited` or launchd), whereas `setrlimit(RLIMIT_NOFILE)` rejects
  `rlim_cur == RLIM_INFINITY` (and values above `OPEN_MAX` / `kern.maxfilesperproc`) with `EINVAL` (macOS `setrlimit(2)`
  COMPATIBILITY note: "It no longer accepts `rlim_cur = RLIM_INFINITY` for `RLIMIT_NOFILE`. Use
  `rlim_cur = min(OPEN_MAX, rlim_max)`.").
- Because `lower.rlim_cur` is small (`first + 8`), `OutOfDescriptors::new` succeeds, and the failure only hits during
  `Drop`, panicking with `restoring the descriptor limit: Invalid argument (os error 22)`. Commit
  99244ec72f9695d61ba8f46a94626e1c0771e5dd (#5688) added `cargo nextest run -p agent-host` to the `uninstall-macos` CI
  job, and neither test is gated to Linux.
- Verification: on macOS, run
  `ulimit -n unlimited && cargo nextest run -p agent-host -E 'test(running_out_of_descriptors_pauses_accepting|listen_reports_a_socket_that_cannot_be_created)'`
  (or `cargo test -p agent-host --lib -- --test-threads=1`).
- Fix: in `OutOfDescriptors::drop` on `#[cfg(target_os = "macos")]`, if restoring `self.old` returns `EINVAL` with
  `self.old.rlim_cur == libc::RLIM_INFINITY` (or `> libc::OPEN_MAX`), fall back to restoring
  `rlim_cur = (libc::OPEN_MAX as libc::rlim_t).min(self.old.rlim_max)` (or query `kern.maxfilesperproc`).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `agent-host-and-spec-docs-tooling/f2` (finding), group `agent-host-and-spec-docs-tooling`, findings log line 2
