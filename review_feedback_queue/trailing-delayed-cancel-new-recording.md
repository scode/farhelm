# A recording control can act on a newer take

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

A click intended to cancel or send one recording can act on the recording that replaced it. Cancel during a continuation
can still lose the new audio.

## Details

Later fix narrows Cancel to new audio on continuation. A stale Cancel can still affect that new audio and a stale Send
can still send B, since both live controls use the current capture. R-5NHH8 does not settle substitution by an older
handler. See `crates/gui/farhelm-gui/src/voice/controller.rs` (cancel), `crates/gui/farhelm-gui/src/voice/controller.rs`
(send).

### Evidence at the reviewed revision

Later fix narrows Cancel to new audio on continuation. A stale Cancel can still affect that new audio and a stale Send
can still send B, since both live controls use the current capture. R-5NHH8 does not settle substitution by an older
handler. See `crates/gui/farhelm-gui/src/voice/controller.rs` (cancel), `crates/gui/farhelm-gui/src/voice/controller.rs`
(send).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/l4` at `crates/gui/farhelm-gui/src/voice/overlay.rs:345`.

Trace crates/gui/farhelm-gui/src/voice/overlay.rs:839-847 with a microphone choice for kept B waiting for confirmation.
A fresh hands-free dictation A can start meanwhile (controller.rs:471-524). With Cancel pressed on A, A fails
(1088-1093), then the save completes before the next frame. switch reopens B on the same surface (694-700,724-768), even
though the last displayed buttons were A's. The release handler at overlay.rs:335-357 carries no capture identity.
controller.rs:605-612 takes B, including its earlier samples, and recordings.rs:555-561 deletes its files. Send
similarly takes the current capture at controller.rs:658-665. This differs from the UUID-bound kept bar at
overlay.rs:540-578. Verify by inspecting frame and callback ordering with a delayed preference acknowledgement. Key live
controls by capture identity and recheck it when invoked, per R-G9KB0 and R-DT3YT.

Suggested bucket: highest, permanent loss of previously kept speech

Confidence: likely by source. The ordering requires both completions before redraw with the press still pending. No
timing observed.

Possible cover: none

Proposed drop: none

Synthesis: Keep distinct from speech-3/l7. Live buttons use unqualified controller operations even with the old handler
still installed. The kept bar instead captures an ID but can install a different handler before presentation. Both need
presented identity checks. R-5NHH8 allows early input as delivered, not substitution of the target by an old handler.
Source support for the pending press: vendor/gpui/src/window.rs:7170-7185 uses rendered_frame listeners for mouse input.
The dirty redraw at 7250-7253 is on key dispatch. A release before redraw can still reach the old callback. No timing
observation.
