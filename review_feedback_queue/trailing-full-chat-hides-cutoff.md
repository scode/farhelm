# Send at the recording limit can hide the cutoff

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

If the draft is full when you press Send just as the final buffer fills, you may hear only that the draft is full and
miss the ten-minute cutoff.

## Details

Later fix handles an automatic ten-minute cutoff before attempting any attachment. A simultaneous explicit Send whose
final buffer fills the recording can still reach attachment refusal before the note. Preserve that distinction. See
`CONTRACT/voice-dictation.md` (Summary), `crates/gui/farhelm-gui/src/voice/controller.rs` (event).

### Evidence at the reviewed revision

Later fix handles an automatic ten-minute cutoff before attempting any attachment. A simultaneous explicit Send whose
final buffer fills the recording can still reach attachment refusal before the note. Preserve that distinction. See
`CONTRACT/voice-dictation.md` (Summary), `crates/gui/farhelm-gui/src/voice/controller.rs` (event).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l5` at `crates/gui/farhelm-gui/src/voice/controller.rs:1247-1257`.

crates/gui/farhelm-gui/src/voice/controller.rs:1247-1257 makes the only cap notification conditional on successful
attachment. direct_agent/view.rs:5723-5726 counts chips and outstanding offers, so a paste while recording can take the
last slot. voice/overlay.rs:581 merely hides Continue. R-27FD6 requires keeping the speech, which works, but R-MC1DX
also requires telling the user about the cutoff. Check session_pane/tests.rs:3384-3403, which only covers capped false.
Include the cutoff in the refusal without promising upload.

Suggested bucket: other, missing diagnostic.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none

Discovery: speech-2/l14 needs an independent check. Its separate redirect goes through voice/controller.rs:815-821
during live capture, with :414-421 suppressing feedback. Here capture is finished and :1247-1257 skips the cutoff notice
entirely. Neither fix alone resolves both.
