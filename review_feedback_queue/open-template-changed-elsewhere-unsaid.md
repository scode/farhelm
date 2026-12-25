# Nothing says that the open template was changed elsewhere, and clicking its row does not reload it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has a template open, with no edits, and approves an agent's request to change it. The summary in the list
updates. The form beside it keeps the old values, and nothing says they are old.

Clicking the template's row, the natural way to refresh it, does nothing. The user has to open another template and come
back. If they instead change one field and save, the change they just approved is undone without a word.

## Details

Confidence: confirmed from source.

The editor copies the template when it opens and never follows a later change. `open_template`
(`crates/gui/farhelm-gui/src/templates/dialog.rs:454-468`) returns early when the clicked template is the open one, even
when there are no unsaved edits. Nothing compares the copy with what the store now holds.

To verify: open a template, change it through the store, and click its row. The fields do not change.

Fix: let the row click reload the template when there are no unsaved edits, and show a line such as "This template was
changed elsewhere since you opened it."

Bucket: `other`. It needs a change from outside while the dialog is open.

Coverage: `R-Z9S77` in `crates/gui/farhelm-gui/src/store/CONTRACT.md` accepts the old values: "in a whole-object editor
an untouched field can show a stale value while the editor is open". `R-TSDZ2` and `R-RDBA3` accept the overwriting.
This item is only what they leave: the silence, and the row click that does nothing.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
