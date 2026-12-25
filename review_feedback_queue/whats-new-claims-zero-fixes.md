# What's new can say '0 fixed' for a release that fixed many things

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who has been waiting for a fix updates and sees What's new open with a line such as `7 new, 2 changed, 0 fixed`.
They conclude that no bugs were fixed. The line counts only the entries chosen as highlights, and nothing says so. The
full list for that release has a long section of fixes.

## Details

The counts for new, changed and fixed are shown even when they are zero
(`crates/gui/farhelm-gui/src/whats_new/view.rs:33-39`). Only the section `Fixes worth highlighting` counts as fixed
(`:45`). `CHANGELOG.md` has no such section for v0.47.0, while its Fixed list is long.

To verify, read `heading` in that file together with that changelog section.

Fix: leave out counts that are zero, or label the line as highlights, for example `Highlights: 7 new, 2 changed`, next
to the link to the full list.

Confidence: confirmed from source for the counting and from the changelog. The exact numbers on screen depend on the
feed, which was not fetched.

Suggested bucket: `other`. A wrong impression at an ordinary update. Nothing breaks.

Possible cover: R-JY252 says that the category marks and counts describe the highlights in the dialog. It specifies the
counting and does not address the misleading zero.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
