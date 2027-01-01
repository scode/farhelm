# The shorter resend test accepts a stale view or reuse of physical row 35

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reader could stay on an obsolete screen until the next frame and still pass the test for restoring history
immediately.

## Details

Review report scrollback-1/l8 on 5d759ad673cd71d24b0c97b2c14d7298b5cd7253

In crates/gui/farhelm-gui/src/terminal/attached/tests.rs:1612-1624 every observation is the same first line h35. The
helper at 1057-1066 assigns the label number as the physical number, so h35 is still row 35. Deferring the reset and
rows until another frame would also satisfy every assertion. Use distinct replacement numbering, assert the retained
range after the first delivery and verify the visible transition from h36 to the screen before h37 arrives. This proves
the new history was actually shown without a frame.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
