# Narrow-line regression test can pass with the turn time, count or plan absent

Reviewed commit: 97f67fec0b0d81622eb380211ff6b3b0b007f144

## TLDR

The check credited with protecting the narrow activity line can miss losing its key information.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-3/l5` at `crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:723`.

crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:723-778 checks geometry only for returned text nodes,
returning status, tool presence and cell size. :843-855 compares status, tool absence, height and parent name. That name
excludes times and is built independently of visible tail (view.rs:8257-8276). If the shortened hour-long working layout
omitted the turn label or the tail at draw time, the remaining adjacent pieces would still satisfy these checks. The
waiting assertion at :859 covers only the next frame. Compare tests.rs:28774 for a separate zero-second case. Assert
each expected painted time and exact count/plan suffix before checking geometry, including hours.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.
