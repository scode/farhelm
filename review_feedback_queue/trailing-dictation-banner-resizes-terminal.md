# Starting another dictation can resize the terminal and PTY by posting a banner for the previous take

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

The terminal shrinks when dictation starts and grows again on cancellation if a kept recording was visible.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/l4` at `crates/gui/farhelm-gui/src/voice/notice.rs:354-395`.

Under crates/gui/farhelm-gui/src/, session_pane/tests.rs:5441-5460 already asserts that beginning another take posts the
first recording as a notice and cancelling removes it. voice/controller.rs:109-117 and voice/notice.rs:354-395 cause
this. main_view.rs:314-349,591-616 places it above the workspace in normal flow. terminal/attached.rs:2740,1012-1035
fits a different row count and resizes the live PTY when a banner takes rows from an ordinary uncapped pane. R-EF4P7
says neither grid nor PTY changes size. Check resize events across the existing test with a tall viewport and no other
notices. Keep these transient notices out of terminal sizing or explicitly reconcile R-3J7J9 with the sizing promise.

Suggested bucket: other, visible layout churn and terminal reflow in a specific workflow.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
