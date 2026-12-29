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

## Further evidence through 6551db14

A user who holds the stop shortcut as a hands-free recording fills, then clicks Continue on an older recording before
letting go, sends the older recording on release.

Review voice-2/l5 at ea7a5a8b70dd8f163d843dd73ece56d7b7120936

Source analysis in crates/gui/farhelm-gui/src/. actions.rs:1088-1109 stores StopOnRelease with no target.
voice/controller.rs:1318-1320 keeps the full recording without clearing that gesture. voice/recordings.rs:675-702 shows
the oldest waiting recording, which can be a different short one. voice/overlay.rs:669-689 allows Continue. The click is
outside the grid (terminal/attached.rs:4680-4682, focus.rs:1471-1476), and controller.rs:761-815 starts that
continuation hands-free. actions.rs:881-884 checks only toggle, so release calls controller.rs:521-530 to send that
continuation. This conflicts with R-3J7J9 and R-6VHWT. Bind pending stops to a unique capture and reject a changed one.
Verify ordering across two recordings. The underlying generic stop tracking predates the cap change. Synthesis dispatch
check: use default Right Option with the terminal focused. GPUI dispatches modifiers along the focus path
(vendor/gpui/src/window.rs:7254-7293,7420-7429,7493,7560-7577). actions.rs:701-705 passes a synthesized modifier tap.
The kept Continue button accepts the first left click even with Option (components/button.rs:1530-1545,
components/mod.rs:559-570), in an occluding sibling outside the grid (voice/overlay.rs:454,
terminal/attached.rs:2838-2869). No key or IME event is required. The older bar and then its new live controls can both
be presented before release. controller.rs:301-308 sets toggle true. Use an active noncomposing surface. This survives
target replacement within the same UI connection, not a reset (session.rs:267-275, actions.rs:1229-1235) or blur
(:1125-1129).

Suggested bucket: high. Unasked submission of a different prompt, no demonstrated loss. Confidence: confirmed from
source.

Possible coverage: none

### Related report from voice-1/l6

Press Right Option to finish one recording and its release can send an older one instead.

Review voice-1/l6 at 9f83f75772f902baad87aae0b503fe9065e4d19a (picker handoff interacting with existing stop tracking)

The transient error alone cannot do it because crates/gui/farhelm-gui/src/voice/controller.rs:1179-1182 clears toggle.
But while a kept microphone choice for A waits (voice/overlay.rs:671-678,937-939), start B hands-free and press the lone
shortcut to stop B. actions.rs:1080-1109 remembers only StopOnRelease. If B fails (voice/controller.rs:1134-1140) and
the save resumes A (:742-747,775-815), A is also hands-free (:301-307). No intervening key, grid press or blur is
needed. actions.rs:881-883 accepts A and :1106-1110 calls controller.rs:522-532 to send it. Unlike l5 this can span
arbitrary redraws. Bind the pending stop to a unique capture, preserving it across stream switches only. Check that
releasing after replacement leaves A recording under R-6VHWT. Overlaps voice-2 l5. A second route needs no outstanding
save. On hands-free B's failure with audio while Option is down, click Continue on its bar before release
(voice/overlay.rs:681-692). Only grid presses disarm the gesture in terminal/attached.rs:4679-4682, and a direct
composer has no grid at all. Continue is hands-free even for the same ID and the stale release ends it.
session_pane/tests.rs:6796-6832 checks Started followed by a cancelling chord, which cannot catch a pending
StopOnRelease. This reinforces that capture identity must differ across Continue even for one recording.

Suggested bucket: high for unintended submission, no loss established. Confidence: confirmed by source contingent on
delayed acknowledgement and failure, no execution.

Possible coverage: R-GP73S, R-6VHWT.
