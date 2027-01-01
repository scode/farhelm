# The sleeping-host test would pass if the notice scrolled away with the host field

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The regression test checks that a sleeping host is labeled but misses the case where scrolling hides the warning before
Restart or Replace.

## Details

Review report restart-1/l5 on e99b51821fe613d07a70307cc057bc5599290db1

crates/gui/farhelm-gui/src/launcher/wake_tests.rs:632-665 opens and edits the form. Lines 1699-1734 publish sleep and
check the label in that initial layout. view_tests.rs:7761-7775 checks clipping only where the text currently sits.
Moving launcher-wake-phase from view.rs:4924 to the top of a visible scrolling body could satisfy every assertion.
Establish an overflowing body, scroll its host field out of view, assert that premise and check the phase and action
remain wholly visible together. The current production code does place it in the footer.

Suggested bucket: other, test coverage only. Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
