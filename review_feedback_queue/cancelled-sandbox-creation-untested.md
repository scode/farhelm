# No test checks that cancelling Add host stops a billed sandbox when asking is off

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With 'Create Tensorlake sandboxes without asking' on, a user who presses Continue and then Cancel relies on Cancel to
stop a sandbox that bills. The app does that today, but no test would notice if it stopped doing so.

## Details

Bucket: `other`. Missing coverage of correct behavior; no harm to users exists today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-2/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-HRGRZ lists 'review' among its enforcement.

Location: `crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs:1528`.

The product code is correct by source reading. `TensorlakeForm::planned` submits at once when the skip applies
(`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs`, planned, the `if skips` branch), with no question and
deliberately no moved-on check. The only thing between Cancel and that submission is that closing the layer releases the
dialog and its form, so the completion's weak update finds nothing (`layers.rs` `close_taking` takes the Layer, which
owns the view, out of the stack and drops it). The form has no explicit check that Add host is still open. A later
change that keeps the form alive past the close (a strong handle in a completion or a click handler) would make a
cancelled Continue create a billed sandbox.

R-HRGRZ (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`) says the confirmation is bound to its opening and an automatic
submission consumes only the opening it just created. It cites `cancel_and_escape_on_the_question_create_nothing` and
`a_plan_after_the_user_moved_on_opens_no_question`. Both run with the skip off; the first closes the question, not Add
host, and the second closes nothing. The skip-on tests in `add/tensorlake_tests.rs`
(`without_asking_a_plan_during_a_launch_is_refused_as_create_sandbox_is`,
`without_asking_the_plan_goes_out_after_the_user_moved_on`, `only_the_tensorlake_setting_sends_the_plan_without_asking`,
`a_revoked_skip_on_the_offer_requires_an_answer`) all leave Add host open until the plan arrives.

Verify: search `add/tensorlake_tests.rs` for a test that closes Add host between `continue_to_probe` and the reply;
there is none.

Fix: with `filled_form`(cx, true, ..), press Continue, close with Escape and then with Cancel, reply with plan(..), and
assert that no command is sent and nothing opens. An explicit check that the dialog's layer is still open would state
the rule in code.

Confidence: confirmed by source; nothing was run.

Possible cover: R-HRGRZ lists 'review' among its enforcement.
