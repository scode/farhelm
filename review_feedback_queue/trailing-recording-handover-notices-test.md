# A detached recording could produce a spurious interruption notice unnoticed

Reviewed commit: 4bf393c9e39aa2d8d7bb916d33008e971e5d7f50

## TLDR

The test for leaving a terminal while uploading a recording would pass even if Farhelm wrongly reported the recording as
interrupted.

## Details

Later change now expects the file to continue on detaching the view, not an interruption. That removes the premise for
one file warning on this path. The test still does not check for spurious recording notices. See
`crates/gui/farhelm-gui/src/terminal/attachments/tests.rs` (a_recording_waits_its_turn_and_outlives_the_terminal).

### Evidence at the reviewed revision

Later change now expects the file to continue on detaching the view, not an interruption. That removes the premise for
one file warning on this path. The test still does not check for spurious recording notices. See
`crates/gui/farhelm-gui/src/terminal/attachments/tests.rs` (a_recording_waits_its_turn_and_outlives_the_terminal).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/f2` at `crates/gui/farhelm-gui/src/terminal/attachments/tests.rs:924-947`.

crates/gui/farhelm-gui/src/terminal/attachments/tests.rs:924-947 promises only the file is reported as interrupted.
Assertions check the strip before handover and the recording's upload, lack of typing and retained ID afterward. None
examines carried interruptions from terminal/attachments.rs:1262 onward. Check the receiving terminal or promoted
notices for exactly one interrupted file, Cargo.toml, without a WAV. The reset test at session_pane/tests.rs:3769-3804
has no file ahead of the recording.

Suggested bucket: other, incomplete regression check.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
