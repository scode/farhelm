# A switch after Send can upload despite a microphone failure already reported by the recorder

Reviewed commit: 4bf393c9e39aa2d8d7bb916d33008e971e5d7f50

## TLDR

If the microphone fails while finishing a recording, switching away can send the audio to the host without the required
fresh Send.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l13` at `crates/gui/farhelm-gui/src/voice/controller.rs:947-953`.

CONTRACT/voice-dictation.md:320-323 (R-D30DP) requires keeping the recording on microphone failure after Send. With some
audio already held and no pending samples, the native worker can fail its final input status check or queue closure
after stop (crates/farhelm-desktop/src/voice.rs:884-890,757-773). It queues Failed independently of UI dispatch
(:329-338,159-173). If a switch runs before the receiver handles that event,
crates/gui/farhelm-gui/src/voice/controller.rs:635-637 removes capture and :947-953 starts upload solely from Send
intent and switch reason. The receiver belongs to the dropped stream (:399-405,1195-1198), and :1206-1208 needs the
capture even to reach :1232 and :1088-1093. Respect the already reported failure before starting unattended upload,
preserving the original recording for explicit retry. Check the order with Failed already queued, no samples in flight.
Distinct from speech-1/l8, draining audio alone cannot enforce this decision.

Suggested bucket: other, unexpected host upload and missing microphone failure reason, no automatic prompt or
demonstrated loss.

Confidence: confirmed by source for this event ordering, no execution.

Possible cover: R-2P4J5 requires unattended upload on departure but does not exempt already failed capture from R-D30DP.

Proposed drop: none

## Review through 9fd21953

The earlier case with the failure already queued is now guarded. The remaining window is between the two sends.

Switching sessions after the last microphone samples arrive but before the error arrives can upload a failed recording
without another Send.

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review voice/l3 at `crates/gui/farhelm-gui/src/voice/controller.rs:914`.

Synthesis narrows this to a failure known by the worker before interruption. At range end
crates/farhelm-desktop/src/voice.rs:80-89 distinguishes stop from discard. Ready can precede the first 100 ms handoff
(841-860). Send sets stop, so the loop exits and queue.close() can return an error (828,884-890,757-773). This is a
microphone failure per crates/gui/farhelm-gui/src/voice/controller.rs:1168-1177. On the native thread,
voice.rs:329-338,159-173 sends residual Samples, then Failed separately. The warning at 771 uses a different channel
(GUI voice/mod.rs:53-62). Between those sends, GUI session_pane.rs:725-728 can switch, with the worker sender still
alive. GUI voice/controller.rs:911-926 closes the open channel, creates a recording from queued audio (930-937), sees
neither queued Failed nor a previously closed sender and returns None. The second send fails. On a connected unsuspended
destination, lines 1013-1040 upload unattended via voice/recordings.rs:393-412,432-437. Base 6551db14
controller.rs:977-1003 did not upload in the queued-only case because recording was None. Earlier interruption before
failure is ordinary departure. Later interruption with Failed queued suppresses upload, as does worker disconnection
without Finished. GUI session_pane/tests.rs:8770-8800 drops the sender before interrupt in every Send case, missing the
live sender between the two events. Verify by comparing those orders. Publish failure and residual samples together,
preserving samples on normal and interruption paths, or synchronize publication with collection.

Reviewer priority — other. Rare unnecessary upload to the intended host. Audio remains recoverable. Confidence:
confirmed by source ordering only. No frequency claim.

Possible overlap — CONTRACT/voice-dictation.md:239-247 R-2P4J5 permits upload when leaving during a normal drain.
R-D30DP at 461-462 specifically requires a fresh Send after failure. This order has the error before leaving, not a
failure after interruption.
