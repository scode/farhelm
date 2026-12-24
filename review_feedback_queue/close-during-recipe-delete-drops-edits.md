# Closing Settings during a recipe Delete drops its unsaved edits, even if the Delete is then refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Edit a saved recipe, press Delete and confirm, then close Settings before the answer comes. Settings closes with no
question about the unsaved changes. If the delete is then refused, the recipe stays but the edits are gone.

## Details

Bucket: `other`. Only form input is lost, the user has just confirmed deleting this recipe, and the window is short.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-NR1D5 (CONTRACT/settings-and-preferences.md) says recipe deletes 'carry on by themselves
and do not hold' a close. That is about waiting, not about skipping the unsaved-changes question of R-NS0X3 and R-H6N07.
docs/gpui/parity/settings-and-hosts.md records the unasked close as a deviation, but it is not a spec rule and does not
mention a refused Delete.

Location: `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:105`.

Editor::asks_before_leaving (crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:105-107) returns
!self.deleting && self.dirty(cx), and edit_state (editor.rs:515-517) builds on it, so a dirty form reads as Clean while
its delete is out and the close question never names it (crates/gui/farhelm-gui/src/settings/editing.rs:691-695). The
helm can refuse after some delay: cleanup failed (R-G6YCY), a capture is unconfirmed (R-KZRQX), or a host started using
the recipe during cleanup. With the editor open the same refusal keeps the draft (leaving.rs, the last branch of
delete's reply). The test a_close_while_the_delete_is_out_closes_at_once
(crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs:955) pins the close with a typed change; no test follows it
with a refusal.

Verify: extend that test with a 409 and reopen the recipe.

Fix: ask the question as usual, or state the exception in R-NS0X3 and R-H6N07.

What R-NR1D5 covers: 'Recipe builds and deletes, leftover cleanup and Create SSH key carry on by themselves and do not
hold it.' That is about waiting: the close need not wait for the delete's answer.

What it does not cover: the unsaved-changes question. R-NS0X3 is the separate next step: 'After any outstanding work
(R-NR1D5), closing with unsaved changes asks once.' R-H6N07 (CONTRACT/environments-recipes.md:485-488) says of this
editor: 'Closing Settings includes the recipe draft in the dialog's unsaved-changes question.' Neither has an exception
for a delete that is out. A close that does not wait could still ask.

Confidence: confirmed from source and the existing test, not run.

Possible cover: docs/gpui/parity/settings-and-hosts.md, Deviations: 'Here Settings closes without asking: the recipe is
going, and the delete goes on in the operation store, its refusal, if any, shown under the recipe's row.' A recorded
decision, not a spec rule, and it does not mention that a refusal then leaves the edits lost.
