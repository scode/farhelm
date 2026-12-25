# Undoing a template deletion does not bring back its shortcuts, and nothing says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user deletes by mistake a template they start with the quick-launch shortcut or a number key. Delete's help says "You
can undo this for about 10 seconds", and Undo's help says "Restore the deleted template". They press Undo and the
template is back in the list.

Its quick-launch mark and its number key are not. No text says so. Later the shortcut opens the Templates dialog instead
of starting their session, with nothing to connect that to the deletion.

## Details

Confidence: confirmed from source and tests.

The helm clears the mark and the key in the same step as the deletion (`crates/farhelm-helm/src/store.rs`, around line
6979). The dialog's `restore` (`crates/gui/farhelm-gui/src/templates/dialog.rs:741-800`) only saves the template again,
and on success removes the notice without a message. The undo copy holds no shortcuts. The promise is in
`templates/editor.rs:1389-1393`. The only trace is that the row's bolt and key button are drawn unset.

Two store tests pin the current behavior: `quick_launch_mark_follows_template_deletion_not_undo` and
`template_shortcuts_follow_both_delete_paths_not_undo`.

Fix: the smallest one is words. When the deleted template held the mark or a key, say in the notice or after Undo that
they were not restored. Restoring them while they are still free would serve the user better, and needs a change to the
two rules below.

Bucket: `other`. The shortcuts can be set again in a moment once the user notices.

Coverage: `R-ERVXQ` ("Undo never restores the mark") and `R-NE523` (the same for the key) in
`CONTRACT/templates-quick-launch.md` specify the behavior. Neither gives a reason or accepts leaving the user untold.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
