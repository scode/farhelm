# R-QGTVP summary allows a scrollable strip to forward the same wheel turn to the program

Reviewed commit: 9f9821bbf192ceaf5eb75d2958ed029890ee7557

## TLDR

A terminal following the short rule could send a scroll intended to read messages to the program underneath.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/f2` at `crates/gui/farhelm-gui/src/terminal/CONTRACT.md:85`.

Commit `9f9821bbf192ceaf5eb75d2958ed029890ee7557` (summary subsequently edited in
0453899382f7cfe1bcecb03e20dda8b3d715eb0b)

crates/gui/farhelm-gui/src/terminal/CONTRACT.md:85-87 requires reachable lines and covers clicks and drags. Only
:230-231 assigns the wheel exclusively according to overflow. GPUI scrolling with the terminal wheel handler still
active would satisfy the summary yet fail crates/gui/farhelm-gui/src/terminal/attached/tests.rs:11370-11404, including
at the scroll limit. Add the overflow split to the summary and point to the geometry and gesture limits in detail. This
concerns the contract independently of the live-frame race.

Suggested bucket: other, concrete rule gap.

Confidence: confirmed from source.

Possible cover: R-QGTVP detail.

Proposed drop: none.
