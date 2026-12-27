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
