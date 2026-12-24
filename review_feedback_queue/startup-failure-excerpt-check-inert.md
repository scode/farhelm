# The check that a startup-failure explanation outlives its terminal cannot fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a login shell fails before the agent starts, Farhelm keeps an explanation that quotes the shell's last output, and
it should stay after the terminal is gone. The last step of the test for this rereads a stored value that nothing could
have changed, so it adds no protection.

## Details

Bucket: `other`. One inert assertion; no product defect is shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/session_lifecycle.rs:5106`.

At 4e37eb7df. `an_unscoped_login_shell_startup_failure_classifies_as_error` (`session_lifecycle.rs:5021`) reconciles,
asserts the stored outcome (:5099-5105), then calls `end_agent_terminal` and asserts the same stored outcome again
(:5106-5113), with the message 'removing the terminal must leave its bounded startup explanation intact'. Outcomes are
recorded by the background timer, by Stop or by a reload. This harness starts no timer (`Supervisor::reconcile_for_test`
docs, `crates/farhelm-supervisor/src/service/core.rs:17230`), `end_agent_terminal` only waits for the runtime to see its
host gone (`crates/farhelm/tests/e2e/harness.rs:2014`), and the test neither reconciles, lists, nor restarts afterwards.
So no code that could rewrite the row runs between the two reads. The first store read does prove that the quote is
durable.

Coverage elsewhere: `unexecutable_invocation_lists_as_error_and_outranks_a_reboot`
(`launch_sentinel_error_status.rs:91`) reloads a recorded launch error with its terminals ended and checks the full
detail, though for the shim's own error, not a quoted excerpt. `observe_entry` returns early for a recorded Error
(`service/status.rs:868-875`).

How to verify: read the lines after `end_agent_terminal`.

Fix: call `reconcile_for_test` after it and assert the listed status as well as the row, or restart the supervisor.

Reviewer's suggested bucket: other, at the low end. One inert assertion; no product defect shown.

Confidence: confirmed by source; nothing was executed.

Possible cover: none. R-J7NRA (`crates/farhelm-supervisor/src/launch/INTERNALS.md`) cites the test, for the
classification, which it does check.
