# The Claude restart condition and hidden-line count can run off the right edge of the approval card

Reviewed commit: ea40885878d75c4cad8e6046f924c19d4c465a9e

## TLDR

Likely, based on source inspection. In a narrow pane, the explanation of when a restart runs the start command can end
mid-sentence and the count of unseen lines can disappear.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-2/l13` at `crates/gui/farhelm-gui/src/approvals/card.rs:891`.

Commit `ea40885878d75c4cad8e6046f924c19d4c465a9e` (warnings-2 cross-group follow-up)

crates/gui/farhelm-gui/src/approvals/model.rs:383-390,920-927 supplies the full condition. sidebar.rs:98 permits 320px.
approvals/region.rs:60,126 and card.rs:200-207 leave 268px inside a 296px clipped card. The bundled Inter Regular
advances for this label total about 456px at 16px (font metadata via hb-shape only). card.rs:884-892 places bare
SharedString then count in a flex row. vendor/gpui/src/elements/text.rs:326-335,905-909, style.rs:776-789 give auto
minimum and visible overflow. Taffy 0.16.1 src/compute/flexbox.rs:1042,1224-1248,1949-1956 takes min-content width with
unknown main dimension, which vendor/gpui/src/taffy.rs:532-550 and elements/text.rs:738-745,841-859 measure unwrapped.
Compare that floor with card width, then check R-NXJE0 for multiline commands. Wrap in a min_w_0 container and include
actual label height in both box limits, or move condition to separate wrapping prose. Otherwise wrapping alone would
introduce the vertical risk warnings-2 l4 describes.

Suggested bucket: other, narrow-pane loss of context and scroll cue, no change to command.

Confidence: likely from source and font metrics, exact shipped rendering not observed.

Possible cover: warnings-2 l4 discusses the other axis.

Proposed drop: none

### warnings-2/l4 — Claude Restart clips its fallback condition and hidden-line count horizontally in a narrow pane

`crates/gui/farhelm-gui/src/approvals/card.rs:891`

Commit `ea40885878d75c4cad8e6046f924c19d4c465a9e`

The user may see only part of the explanation for starting fresh and miss the indication that more command lines exist.

Revision after checking approval-2/l12,l13 and approval-1/f1. Retract the vertical clipping theory. The latter requires
wrapping that the current implementation prevents. crates/gui/farhelm-gui/src/approvals/card.rs:884-892 puts the bare
label before the count in a horizontal flex row. vendor/gpui/src/elements/text.rs:326-335,905-909 and style.rs:776-789
give it visible overflow and auto minimum. Locked Taffy 0.16.1 src/compute/flexbox.rs:1042-1044,1224-1248,1949-1956
takes and clamps to min-content with no known width. vendor/gpui/src/taffy.rs:532-550 preserves MinContent and
elements/text.rs:738-745,841-859 therefore measures one unwrapped line. sidebar.rs:98, approvals/region.rs:60,126 and
card.rs:200-207 leave 268px inside a clipped card versus approximately 456px of label per approval-2's font metrics for
model.rs:925. Check right-edge visibility of both label and marker in a minimum pane. Move the condition into separately
wrapping prose or allow shrink and account for measured label height in the box limits, retaining the marker.
model_tests.rs:1090-1155 checks strings only. Source analysis, no GUI execution.

Suggested bucket: other, narrow-pane loss of context and scroll cue.

Confidence: likely, actual rendered width not observed.

Possible cover: duplicate of approval-2/l13. Supersedes the premise of approval-1/f1.

Proposed drop: none.
