# Scrollbar visibility test passes even if chat never paints the thumb on hover or scroll

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The regression test can pass with an invisible scrollbar that still takes clicks.

## Details

Review report selection-1/f1 on 7181362cbe08ea84a2d131ab3e28e50d117463e4

crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs:146-190 checks the track bounds and reads the view's own
visibility predicate (view.rs:14302-14304). Removing .shown(...) at view.rs:14319 would leave these values unchanged.
components/scrollbar.rs:311-328,386,437-458 installs the control and hitbox regardless and gates only the painted quad
on shown or dragging. Thus track clicks and drag assertions would still work. The test also waits out the hold at line
184 without checking that the drag still paints the thumb. Assert the actual painted thumb or paint decision on hover,
just before and at expiry, and during that drag. This test is listed under R-QM4AY and R-P2FZ3.

Suggested bucket: other, test coverage only. Confidence: confirmed by source inspection.

Possible cover: none

Proposed drop: none
