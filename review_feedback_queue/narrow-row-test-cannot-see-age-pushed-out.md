# The narrowest-sidebar row test cannot fail when a long title pushes the age out of the row

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test is meant to guarantee that a session's age stays visible beside a long title in the narrowest sidebar. It would
still pass if the age were pushed off the edge, so that regression could ship unnoticed.

## Details

Bucket: `other`. Test gap; for an ordinary row the shipped layout reads correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-core-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/session_list/row_tests.rs:690`

`row_tests.rs` `a_long_title_directory_and_error_stay_inside_the_row_at_the_narrowest_sidebar`. Its doc promises "a long
title cut short rather than pushing the age out". (1) The containment loop compares `text.visible_bounds` with the item.
`visible_bounds` is the text's bounds intersected with the content mask (`vendor/gpui/src/window/driver.rs:79-87`), and
the GPUI list paints its items under a mask of its own bounds (`vendor/gpui/src/elements/list.rs:1293`, 1626). The item
is `w_full` in that list (`row.rs`), so the mask's edges are the item's edges and the horizontal comparison holds for
any overflow. (2) `title.visible_bounds.right() <= track.left()` follows from flex order, since the track is laid out
after the title even when the title does not shrink. (3) The age tracks and ages are compared only between the two rows,
which use the same long title, so both would move out by the same amount. No assertion places the track or the age
inside the item, or requires the title to be cut.

The other parts of the test do work: the error's wrapped height and the directory's kept end.

The goldens: the session list columns I found are drawn at the default 396 (`goldens/session_list.rs:325`,
`goldens/mod.rs:556`, `goldens/desktop.rs:186`), and no golden source mentions the narrowest width. A golden with a long
title at 396 could still catch an unshrinking title; I did not look for one.

Verify by reading: remove `min_w_0`/truncate from `title_element`'s host text and walk the assertions; none refers to an
unclipped edge against the item.

Fix: assert the age track's (unclipped) bounds.right() <= item.right(), and compare text.bounds for text that is not
deliberately clipped, or assert the painted title ends in an ellipsis. The same assertion on a retired row and a
suspending row would cover the overflow that retired and suspending rows are computed to have at that width
(`row.rs:663`), a separate finding of this review.

Reviewer's suggested bucket: other (test only; for an ordinary row the shipped layout reads correct).

Confidence: confirmed from source; the mutation was not run.

Possible cover: none known.
