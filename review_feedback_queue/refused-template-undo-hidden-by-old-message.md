# A refused Undo of a template deletion shows no reason while an older editor message is up

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user deletes a template, opens another one, has a save of it refused, and then presses Undo. If that Undo is refused
too, the dialog keeps showing the old message about the other template. Nothing says the deleted template was not
restored, and the Undo offer runs out after about ten seconds.

## Details

Bucket: `other`. A failed Undo goes unreported in a rare sequence. The template is lost because of the refusal, not the
display, but without the message the user does not know to act before the offer ends.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-templates-2/f1`, `gui-templates-3/f3`, `gui-templates-4/f4`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: `FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics", covers a lost
error message, but here the lost message is about a deleted template that then cannot be restored, so not every
condition clearly holds.

Location: `crates/gui/farhelm-gui/src/templates/dialog.rs:1477`

The dialog has one status line drawn as editor.status().or(self.status) (dialog.rs:1473-1478), so the editor's line
always wins. restore() writes its refusals only to self.status (dialog.rs:755-764 before sending, dialog.rs:799 when the
helm refuses) and never clears the editor's status. Editor::status is cleared only by the editor's next accepted save
attempt or delete, or by opening another template (editor.rs:260-261, 823, 859). The dialog field's doc
(dialog.rs:216-218) says the line is cleared 'when the next Save, Delete or Undo starts, as the old dialog cleared its
one line': Undo clears only the dialog's half. Route with shipped controls: select A, Delete (Undo notice up), open B,
change its name to a taken or spaced one, press Save (editor.status set, editor.rs:803), press Undo on A's notice while
A's name is taken or the write fails. A's name can be taken by an agent or CLI create, or by the user having saved a
template under it within the ten seconds. R-0GZCQ (CONTRACT/global.md) requires every failed operation to surface an
error; R-F116A and R-95N90 have Undo refuse a taken name, and that refusal is silent here.

Tests: leave_tests.rs:1060 a_later_save_clears_an_undo_refusal pins only the opposite order (a later save clears an Undo
refusal), and leave_tests.rs undo_refuses_a_taken_name_and_keeps_a_spaced_one runs with no editor refusal on screen, so
nothing covers this order.

Fix: keep one status slot, or clear the editor's status when an Undo starts.

Confidence: confirmed by source (not executed).

`show_editor` (`dialog.rs:847`) keeps the Undo offer, so the notice survives opening another template. The other writes
avoid the problem: `save_editor` and `delete_editor` clear the dialog's status, and `Editor::save` and `Editor::delete`
clear the editor's. `leave_tests.rs:724-762` checks a refused Undo only with no editor open; extend it with an open
editor that holds a refusal of its own.
