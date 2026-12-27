# The late-suspension test for saved speech bypasses the stream-first recovery path

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

A disconnect followed by host suspension can regress to the wrong explanation for saved speech without failing the test
that describes this sequence.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/f4` at `crates/gui/farhelm-gui/src/session_pane/tests.rs:3877-3896`.

The test pushes a stale row rather than detaching the stream. That takes voice/controller.rs:960-962, bypassing deferred
recovery subscription at :963-981. The adjacent stream test at session_pane/tests.rs:4032-4050 detaches without ever
supplying audio. Dropping the recording ID only from the deferred call at controller.rs:980 would pass both tests.
Retain the stale-row case and also detach after samples with the row still fresh, then confirm suspension and check the
kept reason and dismissal.

Suggested bucket: other, test coverage gap.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
