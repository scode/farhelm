# The approved-frame test stops checking draft and focus before the turn ends

Reviewed commit: 97f67fec0b0d81622eb380211ff6b3b0b007f144

## TLDR

The test promises that the user can keep typing throughout a turn but could miss their draft disappearing when the agent
finishes.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-3/l11` at `crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:218`.

In crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:153-157 the guarantee spans the whole sequence. Lines
204-230 check focus and draft only at 218-222, after the permission disappears and before both the final tool finish and
Ready. A turn-end change clearing the draft or moving focus while hiding the line would pass. The helper at :116-136
checks painted and accessible activity alone and tests.rs:313-316 only delivers and settles. Assert the editor contents
and focus at each frame after typing, especially at :208 and :230.

Suggested bucket: other, coverage only.

Confidence: confirmed by source.

Possible cover: tests.rs:8458-8471 checks focus while navigating a different request.

Proposed drop: none.
