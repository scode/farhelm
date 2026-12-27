# The wrapping comparison discards emphasis when building the GPUI reference layout

Reviewed commit: b9fd283d3a8ecbf317d573267ad12f93eba16118

## TLDR

The test can miss line breaks caused by the font runs used to draw a styled table cell.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/f6` at `crates/gui/farhelm-gui/src/direct_agent/columns.rs:736`.

In crates/gui/farhelm-gui/src/direct_agent/columns.rs:713-747 Shaping::cell makes the first two characters bold,
measures the styled sentence, but takes only the marked string and reshapes it with one plain run for the wrapped
reference. Lines 1172-1200 compare against that result. A difference arising only when GPUI wraps across styled runs
would be invisible. Retain the marked sentence's actual style ranges or measure the rendered element with those styles.

Suggested bucket: other, test fidelity only.

Confidence: confirmed source mismatch, no actual wrapping error asserted.

Possible cover: none

Proposed drop: none
