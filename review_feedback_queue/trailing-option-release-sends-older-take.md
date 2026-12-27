# Releasing Option after a microphone failure can send a different kept recording

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

A stop gesture intended for one recording can submit another recording the user only chose to continue.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/l1` at `crates/gui/farhelm-gui/src/actions.rs:969`.

In crates/gui/farhelm-gui/src/ actions.rs:952-972 a modifier press during hands-free capture stores StopOnRelease. Its
only identity check is status.toggle (756-760). If the microphone fails before release, voice/controller.rs:1088-1093
keeps that take but leaves the gesture pending. An older waiting recording now has the bar
(voice/recordings.rs:568-582). With Option still down, clicking Continue above a chat editor (voice/overlay.rs:595)
starts that older recording with toggle true (voice/controller.rs:287-290,741-766). The click is neither an IME key nor
a terminal grid press (focus.rs:1123-1128, terminal/attached.rs:4303). Release invokes press and sends it
(voice/controller.rs:485-493), contrary to R-3J7J9. Verify both StopOnRelease and Started paths across replacement. Bind
pending stop to the initiating capture generation. The original-modifier test covers Started only.

Suggested bucket: high, unintended submission to an agent, no further consequence assumed

Confidence: confirmed by source inspection only

Possible cover: none

Proposed drop: none

Synthesis: components/mod.rs:479-490 admits a modified pointer click. session_pane/tests.rs:4786-4822 starts a held
recording and sends Alt-Backspace before releasing, so it does not exercise an uninterrupted StopOnRelease press across
the replacement.
