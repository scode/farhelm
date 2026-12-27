# A visible Replace with answer can authorize a newly added tab while the changed warning is scrolled out of sight

Reviewed commit: fe504f56c94e04fedd429c15c7c6de336fc5fcb7

## TLDR

Enter can close a shell the user never saw mentioned, even after waiting for the screen to settle.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `keys-1/l17` at `crates/gui/farhelm-gui/src/prompt.rs:1376`.

Commit `fe504f56c94e04fedd429c15c7c6de336fc5fcb7` (incomplete coverage of the existing inline layout)

Under crates/gui/farhelm-gui/src, launcher/view.rs:3228-3274 puts the live source warning above the question in one
scroller. components/dialog.rs:71,642-655 caps it at 24% of height. A tall YOLO question (prompt.rs:1395-1424, including
wrapped lines or a refusal) can leave the warning fully above the viewport when scrolled to the answers. While focused
there, a source gaining its first tab changes the Delete guard at launcher/view.rs:1480-1495,2728-2741.
launcher/view/yolo_question.rs:183-197 and prompt.rs:1491-1500,1063-1072 count that wording as shown on presentation
without checking warning bounds. prompt.rs:1375-1382 checks only the focused button. The answer carries the new guard
(yolo_question.rs:534-556). Trace a fully settled frame with warning above the scroll region and answer visible. Pin the
warning outside the question scroller or require a visibility witness for each changed warning.

Suggested bucket: highest, unannounced shell termination.

Confidence: confirmed by source for overflow with the answer visible. No runtime observations.

Possible cover: R-6DWQA allows updates to what the user sees. R-SK9D8 requires presentation of the warning itself.
Unlike l4 there is no early input.

Proposed drop: none Geometry check: at 560 px height the notices cap is at most 134.4 px. prompt.rs:195,1395-1424 and
launcher/view/yolo_question.rs:610-635 give a title, summary and two lines before the answers, 20 px line height plus
gaps and padding. A wrapped summary and refusal can exceed the cap even before the buttons. focus.rs:1691-1712 reveals
the control's rectangle alone. A user can scroll down again after the listing changes and see the answer without ever
seeing the changed warning. session_list/replace.rs:141-153 and farhelm-proto/src/lib.rs:3562-3570 confirm the
zero-to-one change relaxes the actual guard. R-2PHC8's known gap concerns refusal when deleting the source, not a newly
relaxed guard.
