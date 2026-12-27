# One device pixel of answer movement skips the pause on a 2× display

Reviewed commit: 015086f96078832e9a9c257523b1b71974ffcbc1

## TLDR

A small resize can move the buttons without restarting the promised 700 ms wait.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-2/l8` at `crates/gui/farhelm-gui/src/approvals/region.rs:238`.

crates/gui/farhelm-gui/src/main_view.rs:311 supplies the pane. In approvals/region.rs:126-127 a one-point width increase
above the cap shifts the fixed-width card by 0.5 logical pixels. At 2×, GPUI preserves that full physical pixel
(vendor/gpui/src/taffy.rs:578-579,670). With unchanged height and no scrolling, region.rs:235-238,267-269,287-295
accepts both new edges as equal, so the answers remain armed. R-6DGH0 and R-4VRJV exempt scrolling only. Compare snapped
device coordinates or use a tolerance below one physical pixel. Check a centered capped card at 2× across adjacent
integral pane widths.

Suggested bucket: other, a real but minimal displacement. No evidence of a different answer replacing another across the
8px gap from this shift.

Confidence: confirmed by source geometry.

Possible cover: none

Proposed drop: none
