# Output arriving during a scrollbar drag can keep the bottom of the track from reaching the latest reply

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When a reply grows while the reader drags the chat scrollbar, the thumb can slip above the pointer. Dragging all the way
down the track then leaves newer lines out of view and following off.

## Details

Review report selection-1/l8 on 7181362cbe08ea84a2d131ab3e28e50d117463e4

CONTRACT/direct-agents.md:367–376 (R-P2FZ3) describes scrolling through the last line.
crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:462–472 (R-Q76YA) specifies following at the bottom. Under
crates/gui/farhelm-gui/src/, direct_agent/view.rs:14309–14331 gives the pixel bar a stable identity and only applies a
new offset on Scroll. components/scrollbar.rs:265–270,289–298 saves the press distance g from the thumb top in pixels.
Lines 66–73,94–106,402–413 recompute the thumb length h after streamed output increases content height. Lines 460–479
reuse g with that new geometry. Verify by substitution at :239–245,117–121. For track height H and g > h, even at H the
requested fraction is (H−g)/(H−h) < 1. A substantial shrink easily leaves more than 2 px unseen. Release at :497–509
does not correct the offset, so direct_agent/view.rs:14365–14374 leaves a reader who scrolled up detached. Store a
fractional grab and scale it to the painted thumb length each move. Cover growth between press and move and check the
final offset and following.

Suggested bucket: other, recoverable by a fresh drag or Latest.

Confidence: confirmed by source arithmetic, no runtime observation.

Possible cover: R-Q76YA covers a selection press, with no exception for the scrollbar losing travel.

Proposed drop: none
