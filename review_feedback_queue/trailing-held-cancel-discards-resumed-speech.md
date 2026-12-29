# Holding Cancel across a microphone change can discard new speech

Reviewed commit: ea7a5a8b70dd8f163d843dd73ece56d7b7120936

## TLDR

Holding Cancel while a microphone change reopens a recording could discard speech added after the switch. This requires
the button to stay visible throughout the hold.

## Details

This concerns newly spoken audio lost on Cancel. The earlier decision on a one-frame Send after microphone failure
stands. That path is included below only to explain the control shared with Cancel. The original recording survives.

Review voice-2/l1 at ea7a5a8b70dd8f163d843dd73ece56d7b7120936 (cap path, controls also changed by
e03dbe8571260e28887528caa27e4c544ac8dd8d, generic handlers predate both)

Revised after tracing GPUI. A keyboard restart forces a dirty frame (vendor/gpui/src/window.rs:7254-7257), but an
asynchronous reopen need not. In crates/gui/farhelm-gui/src/voice/overlay.rs:669-678,888-893,932-940 a microphone choice
on interrupted A closes its menu with a save pending. Continue directly on A or tap to record B while waiting. For
distinct recordings use B. Hold down Send or Cancel on hands-free B. If B fills before save completion,
controller.rs:1313-1321 keeps B, then :718-748,761-815 can reopen still-waiting A on the same surface before another
draw. No intervening key needed. Both draws use the same button IDs (overlay.rs:249-270,403-433,444-454).
vendor/gpui/src/elements/div.rs:3130-3156,3272-3309 and window.rs:8645-8657 carry the pending press by global ID and
invoke the current listener on hovered release, including across subsequent presentations. components/mod.rs:559-570
adds no capture check. controller.rs:645-655,703-709 acts on A. Holding through further dictation can discard that new
audio on release. An intervening frame without the buttons breaks this route. Bind parent ID and handlers to a unique
capture generation stable across device switches, validate at dispatch per R-DT3YT. Further dispatch check:
terminal/attached.rs:2838-2858 actually assigns the same voice-pill ID to both live renders.
components/button.rs:1530-1545 only intercepts click_count > 1.
vendor/gpui/src/window.rs:1174-1175,1250-1256,6965-6968,7174-7208 uses the rendered frame for mouse-up without forcing a
key-style redraw. Losing the element for a frame drops its state. Correction to the timing argument: a fresh B must run
ten minutes for the cap case. A itself hitting the limit would preclude its reopening under controller.rs:742-748. The
separate microphone failure path (controller.rs:1126-1139) allows a short delay and does not require a second recording
ID. Even on one ID, a manually continued take can fail while an earlier picker save for that ID waits, and be reopened
by the reply before redraw. No route established across UI connection retirement: session.rs:267-275,574-586,644-647
retires the capture and operations.rs:1965-1971 drops the pending save. This requires the same mounted surface and
active connection. The strongest consequence requires the user to keep the mouse down while speaking after the change.

Suggested bucket: highest. Cancel can discard substantial new speech if held through the replacement. The timing is
narrow and severity depends on the duration of the new speech. Send alone is high. Confidence: likely by static
analysis. Requires overlapping save, active capture filling on B or failing on A or B and reply before redraw, then a
hovered release. No runtime observation.

Possible coverage: R-5NHH8 concerns early input, not a release after extended presentation of the replacement. R-G9KB0.

Possible overlap with TRIAGE_OUTCOMES.md at 6551db14 — trailing-delayed-cancel-new-recording.md (removed). The discard
addressed the failure and wrong Send. A full separate take or a failed continuation even on the same recording ID can
reopen a capture before redraw. The added evidence carries Cancel through subsequent presentations. With the live
control continuously mounted and release over it, speech added after reopening can be lost. This is the narrow remainder
beyond the decision, not loss of the original audio. R-5NHH8 does not settle an extended hold. Timing is unobserved. No
live extension target.

### Related report from voice-1/l5

Clicking Send for a new dictation can send an older kept recording instead if a delayed microphone change resumes it
between press and release.

Review voice-1/l5 at 9f83f75772f902baad87aae0b503fe9065e4d19a (kept-picker handoff, interacting with pre-existing
handlers touched in 3d235e74f61b37a0942fac9351782f96e5d23557)

Source route in crates/gui/farhelm-gui/src/voice. Select a replacement microphone on A's failed bar
(overlay.rs:671-678,888-892,937-939). While saving, shortcut starts hands-free B (controller.rs:519-565,616-630). Press
Send on B. A microphone failure on B (:1134-1140) followed by the save reply before the next draw leaves A live
(:742-747,775-815). The first mouse-up over Send hits the old frame or the same control in a subsequent live frame.
vendor/gpui/src/window.rs:7174-7202 uses rendered listeners and vendor/gpui/src/elements/div.rs:3130-3155,3280-3307
retains the press by element. Unlike the kept bar at overlay.rs:628-631, the live pill :321,403-438 has fixed IDs, and
the handlers use whatever capture is current (controller.rs:645-655,703-708). The click-count filter
components/button.rs:1530-1542 does nothing for that first press. Check the capture generation at dispatch and key the
live controls by take. Check a held first press across a replacement, beyond the existing double-click test. R-DT3YT and
R-3J7J9 require the confirmed target. Synthesis clarification for voice-2 l1. div.rs:2350-2369 clears the pending press
for an active drag. Otherwise the same element state survives consecutive frames containing that ID. The route requires
no intervening frame without the live button and release inside the hovered hitbox, or release on the old rendered
frame. A redraw showing just the kept bar breaks this route. session_pane/tests.rs:7611-7689 checks a distinct second
press with a click count, not this first release. Discovery 1 correction after cross-checking voice-2/l1. The same path
works with Cancel (overlay.rs:403-420). As long as the button stays mounted and the user keeps holding through
additional speech, release reverts those new samples (controller.rs:650-655, recordings.rs:588-605). The trigger can be
a prompt microphone failure, without waiting for the cap. Consolidate with voice-2/l1.

Suggested bucket: highest for loss of additional speech. Amount depends on duration of held click across replacement.
Send alone remains high. Confidence: likely. The event ordering is permitted by source, actual scheduling unobserved.

Possible coverage: R-5NHH8 allows early input, but this changes the recording under an already started click. Overlaps
l4 in the pending save.

Possible overlap with TRIAGE_OUTCOMES.md at 6551db14 — trailing-delayed-cancel-new-recording.md (removed). The discard
addressed failure followed by unasked Send. The former item mentioned new audio too, but its evidence stopped at release
before redraw. The added route keeps Cancel held through presentation of the resumed take. With the live control
continuously mounted and release over it, speech added after reopening can be lost. This is the narrow remainder beyond
the decision, not loss of the original audio. R-5NHH8 does not settle an extended hold. Timing is unobserved. No live
extension target.
