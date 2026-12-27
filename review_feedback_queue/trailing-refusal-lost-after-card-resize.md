# A refusal first drawn while switching from a taller card can disappear below the fold as placement settles

Reviewed commit: 96637d6dfe4e97bbbae4e3ee66f79de015f4dca9

## TLDR

When a request gets a refusal while another card is open, returning to it can leave the reason below the visible area
without the user scrolling away.

## Details

The independent check found no way for a keyboard-only user to reach the hidden reason by scrolling to a control.
Pointer scrolling alone falls short of the filter.

### Evidence at the reviewed revision

The independent check found no way for a keyboard-only user to reach the hidden reason by scrolling to a control.
Pointer scrolling alone falls short of the filter.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-2/l17` at `crates/gui/farhelm-gui/src/approvals/region.rs:529`.

Compare a taller card whose fixed parts need more than the pane cap with a shorter one whose fixed parts fit the cap but
whose facts overflow. In crates/gui/farhelm-gui/src/approvals/region.rs:424-446,455-473,555-560 switching cards resets
the body but keeps the previous measurements. The helm failure stays keyed at :502-524. Lines 737-742,126-148 use the
previous taller measurements, initially giving the new card the entire window. Lines 529-531 and card.rs:164-170 spend
the reveal immediately. vendor/gpui/src/elements/div.rs:2614-2621,4558-4570,4587-4591 aligns the last child to the
larger body or leaves it at zero if it fits, then clears the request. region.rs:178-183 corrects the measurements next
frame. With the smaller pane cap restored the body bottom moves up, but div.rs:2644-2657 only clamps the old offset. The
last line can therefore be fully hidden if the cap difference exceeds its height. This also applies if the first frame
scrolls the whole region. Compare region_tests.rs:3020-3054 (empties first) and :2000 onward (same card). Keep reveal
pending until the card's own fixed measurements settle, before user scrolling. R-ZGZWJ.

Suggested bucket: other, narrow layout transition and recoverable by scrolling.

Confidence: confirmed by source for the stated height relationship, no execution.

Possible cover: none

Proposed drop: none
