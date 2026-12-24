# No test checks that cancelling Add host during its check installs nothing when asking is off

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With 'Set up new hosts without asking' on, closing Add host while it checks a machine is the user's only way to stop
Farhelm being installed there. It works today, but no test would notice if it stopped working.

## Details

Bucket: `other`. Test coverage of a consent boundary (`R-KTTYS`); no present misbehavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/add/tests.rs:868`.

In `AddHostDialog::settled` the `Reply::Setup` arm submits the plan when both the pressed frame and the current
preference allow skipping (`hosts/add.rs:1311-1318`). It checks neither that the dialog's layer is still open nor
`focus::has_moved_on`. Cancel stops the install only because closing the layer drops the last strong handle to the
dialog, so the completion's weak handle fails to update (`add.rs` request: 'let updated = dialog.update'). The
neighboring sign-in path does check the layer (`wait_for_setup`: 'if `self.layer.is_none()`'). No strong handle that
outlives the layer was found: the store's completion, the takeover question, the sign-in wait and the Tensorlake form
all hold weak ones, and `layers.rs` `close_taking` drops the closed layers at once. So this is a coverage gap, not a
present bug. The tests: `an_answer_after_the_user_moved_on_opens_nothing_and_moves_no_focus` (`add/tests.rs:868`) closes
the dialog and then replies with a plan, but with no preferences loaded, so `asks_first` is true; and Escape itself
counts as moving on. If the dialog did outlive its layer, that test would still see nothing open, so it cannot fail for
the lifetime rule it describes ('a reply after the dialog closed must not bring anything back'). It also never asserts
that no command was sent. `escape_and_cancel_close_the_dialog_while_a_probe_is_out` replies only 'discovered'. In
`setup/tests.rs` all six tests of a new host with the preference on (lines 290, 572, 655, 680, 1119, 1196) keep the
dialog open until the plan arrives. How to verify: read those tests; or keep a strong handle in the completion and see
that the suite still passes (not run). Fix: a test with preferences(true): Add, then Escape and in a second round
Cancel, while the check is out, reply with a plan, assert helm.commands() is empty. A layer check in the submit branch
would make the rule explicit.

Confidence: confirmed from source.
