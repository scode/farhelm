# The test that closing Add host leaves its check running reads the work before closing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Closing Add host during a check is meant to leave the check running, so that a host already running Farhelm is still
added. The test that says it checks this would not notice if closing started to cancel the check.

## Details

Bucket: `other`. A test that cannot fail for what it claims; the behavior looks right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/add/tests.rs:838`.

`escape_and_cancel_close_the_dialog_while_a_probe_is_out` (`crates/gui/farhelm-gui/src/hosts/add/tests.rs:830`)
specifies 'Escape closes the dialog and focus goes back to Add host while the store still holds the probe'. It calls
`probe_work`(cx) into `in_flight` right after the probe is sent and before Escape or Cancel, then asserts on that saved
value after the close, labeled as the premise. Nothing reads the operation store after the close. `probe_work` finds the
key through the open dialog, which is gone by then, which is probably why the value is read early (an inference). The
later reply does not cover it either: the test asserts only that nothing opens and focus stays.

The behavior itself looks right: the close path in `AddHostDialog::dismissal` cancels only an SSH sign-in, and the
completion holds the dialog weakly.

Verify: read the test; `in_flight` is bound before the `if close == "escape"` branch.

Fix: take `dialog_key`(cx) before closing and, after it, assert that `current_operations`(..).`in_flight`(&key) is still
Some(`Work::Probe`).

Confidence: confirmed.
