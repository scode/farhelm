# Nothing outside the Trash dialog says how much disk space Trash uses

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Over some months a user deletes many sessions. Each time, a whole checkout with its dependencies and build output moves
to Trash, which never empties itself. The Trash button shows a number such as 14 and no size. When a clone or a build on
that host fails because the disk is full, nothing connects it to the space Trash holds.

## Details

`help` and `summary` (`crates/gui/farhelm-gui/src/trash/listing.rs:551-625`) contain a count only. Sizes are read only
while the dialog is open (`trash.rs:278-309`). No text for a failed launch or clone mentions Trash.

A fix puts the last known size in the button's help, and mentions Trash when a launch fails for lack of disk space.

Confidence: confirmed from source. That no disk-full message mentions Trash rests on a search.

Suggested bucket: `other`. It builds up slowly, and the dialog solves it once found.

Possible cover: `R-XFFVE` says that Trash has no automatic cleanup, without a reason. It does not say that the space
need not be shown.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
