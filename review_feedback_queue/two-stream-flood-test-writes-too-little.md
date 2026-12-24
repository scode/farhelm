# The two-stream flood test writes too little to catch one stream blocking the other

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test says it proves that a command flooding one output stream cannot hide the other. It writes so little that a
command runner with exactly that fault would still pass. Nothing is wrong today.

## Details

Bucket: `other`. A test gap in test tooling; the current runner is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `common-teststate-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-teststate/src/process.rs:764-781`, `bounds_stdout_and_stderr_floods`.

The test says neither stream can let "stdout hide stderr", but its child writes only 20000 bytes to each. A Linux pipe
holds 65536 bytes by default, so the child never blocks. A runner that read stdout to its end before touching stderr
would still see the child exit and then read all of stderr from the pipe, and every assertion (prefix lengths, observed
and omitted counts, success) would hold.

The property is a stated design rule at `drain_once` (`process.rs:436-441`, "One read per stream per turn is the
fairness boundary"). `post_exit_flood_stops_at_the_explicit_read_budget` (`961-989`) pins alternation only in the drain
after the child has exited, through fake readers. Nothing pins it while the child runs. The test does check the retained
prefixes and the accounting.

Verify: compare 20000 with the pipe capacity. Fix: write more than a pipe's capacity to stderr while stdout stays open
and busy.

Confidence: confirmed from source, not executed.
