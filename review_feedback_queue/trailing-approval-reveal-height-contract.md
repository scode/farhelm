# Conflicting promises about visible refusal reasons

Reviewed commit: 96637d6dfe4e97bbbae4e3ee66f79de015f4dca9

## TLDR

The summary promises to show why an answer failed even where the detailed rule prevents scrolling to the reason. Whether
the supported window sizes expose this is unclear.

## Details

The supplied condition needs an answer bar taller than the whole window. No example establishes this at the desktop
minimum. R-ZGZWJ does not accept invisible reasons. Retain any independently inconsistent spec promise. See
`review_feedback_queue/FILTER.md` (Harm whose route is not established in shipped code),
`CONTRACT/desktop-chrome-and-ui.md` (R-A373P: The minimum window size).

### Evidence at the reviewed revision

The supplied condition needs an answer bar taller than the whole window. No example establishes this at the desktop
minimum. R-ZGZWJ does not accept invisible reasons. Retain any independently inconsistent spec promise. See
`review_feedback_queue/FILTER.md` (Harm whose route is not established in shipped code),
`CONTRACT/desktop-chrome-and-ui.md` (R-A373P: The minimum window size).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-2/l6` at `crates/gui/farhelm-gui/src/approvals/card.rs:163`.

CONTRACT/agent-cli-approvals.md:96-98 promises as much of the reason as fits. Lines 500-506 instead require no scrolling
when the region scrolls as a whole. In crates/gui/farhelm-gui/src/approvals/region.rs:766-776 the card has its full
height then. card.rs:163-189 scrolls only its body. At the old bottom, the new reason starts at the old body's end plus
8 px. Below that old end were an 8 px gap, 19 px reserved line, and the entire wrapping answer bar
(card.rs:202,224-235,931,995-1001). If the bar alone exceeds the viewport by a line, a one-line reason is fully above
it, with no change to the outer offset (vendor/gpui/src/elements/div.rs:2648-2657). Compare region_tests.rs:2138-2177,
which uses a wide window only just below the fixed height, with a short narrow window and multiple rows of answers.
Reconcile the rule and implementation by revealing the reason once in the outer region only when needed or explicitly
qualifying the promise and documenting the missed-message tradeoff.

Suggested bucket: other, very short viewport, recoverable by scrolling back.

Confidence: confirmed by layout for a wrapped bar taller than viewport, source only.

Possible cover: R-ZGZWJ detail prescribes no scrolling but does not acknowledge that the reason can be completely
invisible or explain accepting that.

Proposed drop: none
