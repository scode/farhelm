# Deleting a template drops its unsaved edits, and Undo does not bring them back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user rewrites a long prompt in a template and presses Delete by mistake; it shares a row with Save and Duplicate. They
press Undo within ten seconds, as Delete's help promised, and open the template again. The rewritten prompt is missing.

Every other way out of an edited template asks about unsaved changes. Delete does not, and neither the notice nor Undo's
help says that the edits will not return.

## Details

Confidence: confirmed from source and a test.

`delete` (`crates/gui/farhelm-gui/src/templates/editor.rs:836-868`) keeps only the saved template as the copy to
restore. The help is "Delete this template. You can undo this for about 10 seconds." (`editor.rs:1389-1393`). The notice
is at `templates/dialog.rs:1505-1545`. The test `delete_takes_effect_at_once_and_undo_restores_the_loaded_copy` in
`templates/leave_tests.rs` pins that the edit is not restored.

Fix: keep the unsaved edits with the undo copy and reopen the editor on them after Undo. The smaller fix is to say in
the notice that unsaved edits were discarded.

Bucket: `other`. What is lost is unsaved form input, and it needs a mistaken press.

Coverage: `R-F116A` says Delete is immediate. `R-TSDZ2` accepts that Undo restores the copy the dialog had loaded, which
is about a change an agent made meanwhile and does not mention the user's own edits.
`restored-template-loses-its-shortcuts.md` and `template-undo-offer-out-of-view.md` are other problems with the same
Undo.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
