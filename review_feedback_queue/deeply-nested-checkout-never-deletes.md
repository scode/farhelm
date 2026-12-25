# A trashed checkout with folders nested more than 32 deep can never be deleted, though Retry is offered

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A checkout contains a very deep folder tree, for example nested dependencies or generated output. The user deletes it
from Trash. Some files go, then the row says "archive nesting exceeds the 32-directory limit; deeper contents were left
untouched" and offers Retry. Retry can never work. The space stays used, the bell keeps the failure, and nothing says
that the folder must be removed by hand or where it is.

## Details

The limit is `MAX_DEPTH` (`crates/farhelm-supervisor/src/checkout_trash.rs:35`) and the refusal is at `:338-342`, pinned
by `traversal_depth_preserves_descriptor_headroom`. The dialog offers Retry for every failed row whatever the reason
(`crates/gui/farhelm-gui/src/trash/dialog.rs:1026-1045`).

A fix removes deep trees with a bounded number of open folders, for example by moving deep subtrees up inside the folder
being removed. Failing that, the message says that Farhelm cannot delete it, names the full path, and says to remove it
by hand and then press Retry.

Confidence: confirmed from source. How common such trees are was not measured.

Suggested bucket: `other`. The depth is uncommon, though the dead end is complete.

Possible cover: `R-93NKP` specifies the limit and gives the number of open files as its reason. It does not accept a
Retry that cannot work. The plan `checkout-spares-never-block` settled the same limit for ready checkouts: such a copy
stays, but no longer blocks the next one (R-RAE6N).

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
