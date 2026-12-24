# Supervisor launch tests fill most of the trace storage with empty leftovers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Each recorded supervisor test run that passes still fills most of the space set aside for failure traces with empty
leftovers. A bad run then has far less room for real evidence, and once the space is gone, tests that check their logs
fail for no reason of their own. This affects test tooling only.

## Details

Bucket: `other`. Test tooling only: less room for failure traces in recorded runs.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `common-teststate-3/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `docs/test-run-evidence.md` says "abnormal exits retain raw files", which
describes retention but not these deliberate helper exits.

Location: `crates/farhelm-supervisor/src/launch.rs:5435`

`prep_failure_child` (`crates/farhelm-supervisor/src/launch.rs:5661`), `exec_failure_child`, `wrapped_launch_child` and
`protocol_stdio_child` (3575-3905) are `#[farhelm_testtrace::test]` functions run only as re-executed copies of the test
binary. They end by exec into another program or by `libc::_exit`, so the wrapper never reaches session.finish and the
slot keeps its initial metadata (outcome null, incomplete true) and empty event files. Their launchers inherit the
environment and do not remove `FARHELM_TEST_TRACE_DIR`: `run_exec_failure_child`, `wrapped_launch_child_command`,
`run_written_shim_in_child` (5423-5463), `shim_command`, the direct command in
`d3_state_write_failure_fails_closed_before_the_clone`, and the protocol pre-step test. Many preparation tests go
through these launchers, some more than once.

Other re-exec sites already avoid exactly this: `crates/farhelm-common/src/files.rs:1614` ('The measurement process
exits directly instead of completing a test capture. Keep persistence with the parent ... rather than leaving a partial
child slot'), `files.rs:1258` and `crates/farhelm-teststate/src/thread.rs:714`.

Another site: `crates/farhelm-helm/src/tensorlake/tunnel_process_tests.rs:192` re-runs a traced test and ends it with
SIGKILL, leaking one slot. The leftover is unintended elsewhere: the sleeper helper in
`crates/farhelm-supervisor/src/procs.rs:1899` is a plain #[test], and its comment explains that its expected termination
belongs to the parent test and cannot complete an independent capture session. No other site in `crates/` leaks this
way. Terminal and agent host processes do not either: `crates/farhelm-supervisor/src/hosts/test_program.rs` answers a
host start before libtest's main and exits, so no traced wrapper runs there.

Observed in an existing recorder manifest of a passing 'nextest run -p farhelm-supervisor --lib' run (not run by this
review; its commit is not in this checkout's object store): 80 slots; every head.jsonl 0 bytes; metadata sizes 75 x 415,
4 x 417, 1 x 493. The initial record for `launch::tests::prep_failure_child` is 415 bytes by calculation
(`exec_failure_child` has the same name length), and names two characters longer (`wrapped_launch_child`,
`protocol_stdio_child`) give 417. The sizes identify the source by inference; the raw traces of passing runs are
deleted, so the names were not read.

Verify: run one such parent test under the recorder and look at the retained slot, or read the launchers for
`env_remove`. Fix: add `.env_remove("FARHELM_TEST_TRACE_DIR")` in those launchers (one shared helper for re-executing
the test binary would keep new sites from forgetting it), or make the child halves plain #[test].

Reviewer's suggested bucket: other (test tooling). Confidence: confirmed for the leak mechanism; likely that it accounts
for all 79 slots.

Possible cover: `docs/test-run-evidence.md` says 'abnormal exits retain raw files', which describes the retention but
not these deliberate helper exits; the `files.rs` comment treats the same leftover as something to avoid.
