# A one-character drag starting on a message can be mistaken for a click even beyond the jitter threshold

Reviewed commit: 0453899382f7cfe1bcecb03e20dda8b3d715eb0b

## TLDR

Dragging across one character underneath the messages can leave the clipboard unchanged.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l12` at `crates/gui/farhelm-gui/src/terminal/attached.rs:4343`.

Source only. crates/gui/farhelm-gui/src/terminal/attached.rs:4342-46 treats all moves in the same cell as clicks
irrespective of distance. Compare :1477-91 with :4260-90,4476,4521-23. Local selection uses nearest boundaries, so
opposite halves of a wide cell give distinct endpoints even within one cell, beyond the four pixels at :2805. A normal
drag selects the character, a strip drag never starts. Use selection boundaries for local drags after the jitter check
and preserve cell comparisons for mouse reporting. Check large terminal text with the two endpoints in the same cell.

Suggested bucket: other, limited selection failure.

Confidence: confirmed by source.

Possible cover: R-QGTVP allows small jitter only.

Proposed drop: none.
