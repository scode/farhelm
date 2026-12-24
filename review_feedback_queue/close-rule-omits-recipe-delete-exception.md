# The internal rule for closing Settings omits that a recipe's Delete is not waited for

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Two rules disagree about whether closing Settings waits for a recipe Delete. Someone following the internal one would
change behavior the product rule fixes, and neither says what happens to the recipe's unsaved edits.

## Details

Bucket: `other`. Spec text; the behavior loses only form input.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-NR1D5 is the product rule that the code follows; it does not cover R-4EZSC's missing
exception.

Location: `crates/gui/farhelm-gui/src/settings/INTERNALS.md:60`.

R-4EZSC (settings/INTERNALS.md:60) says a close asked while 'editor Delete' is out 'waits instead of asking', with no
exception. R-NR1D5 (CONTRACT/settings-and-preferences.md) says 'Recipe builds and deletes, leftover cleanup and Create
SSH key carry on by themselves and do not hold it.' The code follows R-NR1D5: Edit::holds_close
(crates/gui/farhelm-gui/src/settings/editing.rs:366-376) counts only the credential and custom agent Deletes, and the
doc there and on close_busy (1135) names the recipe exemption.
crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_close_while_the_delete_is_out_closes_at_once pins it. So
the exemption from waiting is intended; the internal rule omits it. The exemption covers waiting only:
Editor::edit_state reports a dirty recipe as clean while its Delete is out
(crates/gui/farhelm-gui/src/settings/recipes/editor.rs:515,
crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs asks_before_leaving), so the close also drops the edits
unasked, although R-NS0X3 asks about unsaved changes on close. If the helm then refuses the Delete, the recipe stays and
the edits are gone. That user-visible loss is a separate finding; this one is only the rule text.

Verify by reading the two rules.

Fix: name the recipe exception in R-4EZSC and state in R-NR1D5 or R-NS0X3 what happens to a deleting recipe's unsaved
edits.

Confidence: confirmed by source.
