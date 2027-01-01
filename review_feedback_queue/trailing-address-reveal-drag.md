# A press between address reveal and repaint can anchor a drag in the wrong text

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Starting a drag on words after a link just as its address appears can copy part of the address instead of starting at
the word pressed.

## Details

Review report selection-2/l19 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

CONTRACT/direct-agents.md:1093-1097,1114-1118,1125-1126 (R-85GG7) requires anchoring to displayed text and rejecting
stale ranges. Under crates/gui/farhelm-gui/src/direct_agent/, view.rs:10664-10676 expands the cached sentence in place
and marks its row edited. links.rs:1418-1425 leaves the frame Drawn (:899-901). A fresh single press on trailing prose
before repaint thus bypasses the edit guard at view.rs:11180-11190. The painted probe still yields the old offset
(:9150-9152,9175-9180,9253-9263). If the next frame arrives before the first movement, :14783-14787 resets the edits.
The move now passes :9311-9318 and :9474-9513 applies the old offset to the expanded text. Compare with moving before
repaint, which cancels. Remove the changed row’s painted text probes on reveal or require edit eligibility for selection
starts independently of link handling. Additional source checks: links.rs:1694-1701 clears the previous label series on
a fresh single press. view.rs:10199-10212,10241-10263 inserts the address before trailing prose. The correction tests at
tests.rs:20581-20605 exercise replacement and replay, not an in-place reveal with a repaint between down and movement.
No frequency or runtime timing has been measured.

Suggested bucket: other, tight interaction timing and incorrect clipboard contents

Confidence: confirmed by source for this event ordering

Possible cover: R-5NHH8 permits early input but the anchor changes its referent across frames. No explicit exception in
R-85GG7.

Proposed drop: none
