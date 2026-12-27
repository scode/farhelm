# Dragging upward into the new blank space can leave the first lines out of the copy

Reviewed commit: 34ec0856988587e8970d6cb69a357847edb2abb0

## TLDR

A quick drag from the bottom of a short reply to above its first line can copy only the lower part or leave the old
clipboard untouched.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/l13` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:9874`.

crates/gui/farhelm-gui/src/direct_agent/view.rs:256-257 describes a drag across rows selecting them. R-NZ6AQ defines
whole-row copy. R-Q76YA excludes presses begun in the gap. Trace three rows with a press on the last, a move on the
second and the next move and release in the new spacer at :9904. Only :7483-7489 calls select_over (:6146-6176). The
spacer has no row handler, the parent at :9874-9879 only tracks pan and hover, and :9889-9904 ignores the release point.
Lines 6182-6195 therefore copy rows two and three. Without the intermediate move they copy nothing. Additional
validation: vendor/gpui/src/elements/div.rs:303-313 restricts movement to hovered hitboxes and window.rs:7169-7201
dispatches using the current position. tests.rs:17366-17375 sends a single move to the endpoint. This is a pre-existing
endpoint limitation newly exposed inside the pane by the spacer. tests/bottom.rs:290-314 starts and ends either in the
gap or on rows. Check a drag across that boundary as well. For an existing drag only, clamp an endpoint in the leading
gap to the first selectable row, including at release.

Suggested bucket: other, recoverable incomplete copy.

Confidence: confirmed conditional on sampled pointer positions by source, no execution.

Possible cover: R-Q76YA says “a press in it selects nothing” which does not govern a press on a row.

Proposed drop: none
