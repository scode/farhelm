# Trash has no way to put a checkout back or open a session in it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user deletes the wrong session. The question said that its folder moves to the trash and no files are deleted, so they
open Trash expecting to put it back. There is only a Delete button and a sentence saying that files can be copied out on
the host.

## Details

`entry` (`crates/gui/farhelm-gui/src/trash/dialog.rs:1026-1045`) offers Delete, Retry or a removal in progress. The
introduction (`:607-611`) describes copying by hand. The session Delete question (`session_list/delete.rs:208-210`) does
not say that there is no way back.

A fix offers Put back, which moves the folder to its original place when that is free, or New session here. A smaller
one says in the dialog and in the Delete question that a checkout cannot be restored, with the steps for getting files
out.

Confidence: confirmed from source.

Suggested bucket: `other`. The files can still be copied by hand.

Possible cover: `R-XFFVE` says "Trash has no restore action and no automatic cleanup", without a reason. `TODO.md` has
"Restore deleted sessions" under Maybe later, so a maintainer may want to merge this into it.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
