# Trash does not show the size of large checkouts, or that it is missing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user short of disk space opens Trash to see what is worth deleting. The checkouts with large dependency or build
folders, which would free the most, show no size, and nothing on the row says that it is missing. If only such a
checkout is there, the card and the delete question say "0 B measured", as if deleting it freed nothing. Opening Trash
again usually gives the same result.

## Details

`list` (`crates/farhelm-supervisor/src/checkout_trash.rs:437-500`) gives all checkouts of a host one two-second limit
and one allowance of 100,000 entries (`:31-32`). When either runs out, or a tree is more than 32 folders deep,
`disk_usage_dir` (`:1049-1100`) returns no size. Checkouts are measured oldest first, so the newest, which the dialog
lists first, lose out. Nothing is remembered between reads.

The row draws a size only when there is one (`crates/gui/farhelm-gui/src/trash/dialog.rs:1078-1083`), and the total
starts at zero (`trash/listing.rs:142-162`). The bell does say "size unknown" for the same checkout.

A fix says "Size unknown" on the row, never shows 0 B when nothing was measured, and keeps sizes already measured so
that later reads can go on with the rest.

Confidence: confirmed from source. How often ordinary trash exceeds the limits was not measured.

Suggested bucket: `other`. The checkout can still be deleted.

Possible cover: `R-VE242` specifies the limits and that an incomplete measurement is unknown, `R-DNR1S` the partial
total. Neither covers the silent row or the 0 B figure.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
