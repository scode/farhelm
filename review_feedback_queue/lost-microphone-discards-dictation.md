# When a microphone disconnects during dictation, everything said on it is thrown away

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user dictates for several minutes on a wireless microphone, its battery dies, and Farhelm discards all of it. The
message says so, but there is no way to send or keep what was already recorded. If the user had switched microphones
earlier, only the part before that switch survives.

## Details

Bucket: `highest`. Up to ten minutes of dictated speech is lost for good, which a user can't recreate in a moment, and
the route (a device that disconnects) is in shipped code. Uncertain: the speech was never saved or sent, and Farhelm
says that it was discarded, so a triager may see it as unsaved input and choose `high` or `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `desktop-3/f7`, `gui-misc-4/f1`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-PPJJJ says 'If opening a replacement device fails, keep the earlier completed segments'.
That may be read as implying that the current segment is lost, but no rule says so or accepts it.

Location: `crates/farhelm-desktop/src/voice.rs:205`

`record()` (`crates/farhelm-desktop/src/voice.rs`) returns Err when the device is no longer alive, when no samples
arrive for five seconds after audio has flowed, or when the queue reports an error, and also when `queue.close()`? fails
after the user pressed Send. The caller in `start()` turns every Err into `VoiceEvent::Failed`, and takes INPUT only to
see whether samples existed, dropping them and adding 'Audio from the interrupted part of the recording was discarded.'
The accepted samples (up to ten minutes, INPUT.audio.samples) are complete PCM at that point. `Controller::failed`
(`crates/gui/farhelm-gui/src/voice/controller.rs:742-770`) then keeps only capture.samples, which holds segments
completed by an earlier microphone switch. For the usual recording on one microphone it is empty, so the recording ends
with an eight-second error and nothing to resume.

Spec: `CONTRACT/voice-dictation.md` R-2P4J5 ('Discarding a recording') lists the causes that discard: Cancel, Escape,
leaving the target, reset, displacement, Quit, deactivation during a hold, host suspension and the two ten-minute waits.
A lost microphone is not listed. R-PPJJJ says that if the device disconnects, Farhelm reports it and offers the other
microphones 'right there', and that 'If opening a replacement device fails, keep the earlier completed segments'. It
does not say that the segment being recorded is lost on a disconnect. The code comments (`voice.rs` `start()`,
`controller.rs` 'A failed stream supplies no samples') show the choice is deliberate, but no rule that states or accepts
it was found.

Verify: read those lines. Existing tests cover a failed switch with an earlier completed segment, not a loss of the
first segment.

Fix: send the accepted samples with the failure and keep them as a completed segment, so the existing paused state
offers another microphone or Escape; or state the loss and its reason in R-PPJJJ.

Confidence: behavior confirmed from source (not run on a Mac); that it is unintended by the product is a judgment, since
the spec is silent.

Possible cover: R-PPJJJ's 'earlier completed segments' may be read as implying it.

The code comment gives the intent: 'A failed queue cannot contribute a partial prompt.' That is a reason not to send the
audio on its own, not a reason to destroy it. The app already has a paused state that hides Send and waits for the user,
but `Controller::failed` uses it only when an earlier segment exists.

The closest existing test, `voice_failed_switch_waits_for_a_device_before_resuming`
(`crates/gui/farhelm-gui/src/session_pane/tests.rs:4194`), fails the second stream before it is ready. No test says what
should happen to audio that the failing stream itself had captured.
