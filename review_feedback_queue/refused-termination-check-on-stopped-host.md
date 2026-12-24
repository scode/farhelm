# The check that a refused termination sends no signal runs on a stopped process

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test that says it proves Farhelm never signals the wrong process cannot see such a signal in the state it checks.
There is no user-visible defect today, and other tests cover the behavior.

## Details

Bucket: `other`. Test quality only; the no-signal behavior is covered by two other tests.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-3/l3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/terminal_host_client.rs:350`,
`a_stopped_host_times_out_and_is_terminated_after_its_identity_is_checked`.

The test stops the host with SIGSTOP (line 323), asks for two terminations that must be refused (341-349), then asserts
`host.is_ours()` (350) with the message "a refused termination signalled the host". A handled SIGTERM sent to a stopped
process stays pending until SIGCONT, as `terminate_verified`'s own doc says
(`crates/farhelm-supervisor/src/hosts/process.rs`, "SIGCONT right after it"), so `is_ours()` stays true. The real
termination that follows (352-355) delivers any pending SIGTERM and hides it. If SIGCONT were sent too, the check would
race the host's exit.

`R-BY6RJ` (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`) names this test among its enforcement. The returned values
(`AlreadyGone`, `NotThisHost`) are really checked. The rule's other two tests,
`a_process_naming_another_socket_is_not_signalled` and `another_start_identity_is_already_gone` in `process.rs`, cover
the no-signal claim on running stand-ins. The shipped code is correct by source: `terminate_within` verifies before its
first signal.

Fix: read the stopped host's pending signals (`SigPnd`/`ShdPnd` on Linux), as the symlink test in
`terminal_host_stop.rs` partly does by requiring state T, or do the refusals on a running host, or drop the claim.

Confidence: confirmed from source, not run.
