# A live count change can turn a drag to copy the work heading into a click that opens it

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

## TLDR

Dragging across a busy work heading can unexpectedly expand it and stop automatic scrolling when another call starts
before release.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-2/l13` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:6294`.

Source confirms the gesture survives selection loss. Under crates/gui/farhelm-gui/src/direct_agent/, view.rs:6129–6176
records a horizontal selection drag. On a new call in that closed group the summary changes without moving the row.
R-NZ6AQ correctly drops its selection at :6285–6294, but this also removes the drag veto at :7370–7401. The heading
retains its occurrence and control ID (:1312–1330). links.rs:975–987,1393–1395 distinguishes layout movement from
dropping a link press. Neither marks a stationary header disturbed on selection loss.
vendor/gpui/src/elements/div.rs:3157–3163,3268–3297 retains the press without a GPUI drag listener and fires on release
over the same control. components/mod.rs:479–490 adds no travel check. Compare tests/work.rs:1189–1215 with the drag on
the heading itself and a redraw before release. Remember a crossed drag threshold independently of selected rows until
the next press and veto the toggle even when the selected text is invalidated.

Suggested bucket: other, accidental disclosure and loss of following, recoverable.

Confidence: confirmed by source for a stationary, reworded header with release inside it. No execution.

Possible cover: R-NZ6AQ requires discarding the selection but does not authorize treating the drag as a click.

Proposed drop: none
