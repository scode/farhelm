# Hide notice can accept Enter on a new recording warning that was entirely offscreen

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

With several notices, Enter can hide a new warning about an unsaved recording while that warning is offscreen.

## Details

Review report warnings-1/l3 on 7e780533722b2abeccb76625233ed3f17ccae61b

Under crates/gui/farhelm-gui/src/, main_view.rs:717-741 draws every banner in a half-height scrolling area. Focus Hide
notice on an early saved recording, then scroll it completely out of view with End or the wheel. A first write failure
updates that notice in place without changing its sequence (notices.rs:1061-1079). RecordingBanner at
main_view.rs:751-764 captures the new saved flag even while clipped. prompt.rs:1541-1543,1571-1574,1600-1621 marks
presentation at the next frame without a visibility test. components/mod.rs:614-625,1027-1038 lets the still-focused
button take Enter or Space. voice/notice.rs:224-229 and voice/recordings.rs:666-671 then hide it because the status
matches. This misses R-3J7J9's requirement to show the current save status before the press and R-G9KB0's out-of-view
rule. Verify by tracing focus and presentation through the above sequence. Consume activation while clipped, reveal the
warning and require fresh input after visible presentation, as for session outcomes. Both new tests keep one notice in a
large window.

Suggested bucket: other. A hidden warning, with the recording retained and its bar still available. No direct loss
established.

Confidence: confirmed by source only. Updated after checking actions.rs:705-748 and
components/button.rs:1249-1257,1592-1626 for a guard. vendor/gpui/src/elements/div.rs:2203-2210,2792 paints children and
registers key handlers regardless of the scroll mask. This visibility gap predates #7496 and remains in its new explicit
save-status contract.

Possible cover: none

Proposed drop: none
