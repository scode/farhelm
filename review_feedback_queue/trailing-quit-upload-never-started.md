# Quit can report that a recording never started uploading after the host received it

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

After restarting, Farhelm can say it closed before the upload started and omit the warning that Send may make a
duplicate.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l4` at `crates/gui/farhelm-gui/src/voice/recordings.rs:390`.

In crates/gui/farhelm-gui/src/voice/recordings.rs:306-309 sending queues CLOSED_FIRST. At 386-396 start hands bytes to
the transfer independently of the UploadUnknown description at 417-425. Lines 665-671,728-761 show that writing either
description only queues work. For a recording waiting behind a file, CLOSED_FIRST can already be on disk. If publication
proceeds and the process ends before the second write, 781-799 restores that definite refusal. This needs no disk error.
R-37E83 requires a restart reason matching dispatch and R-MC1DX requires the duplicate warning. The last-second audio
allowance does not resolve false certainty about upload. session_pane/tests.rs:3746 reopens after settling, missing this
ordering. Check with a delayed writer by inspection. Gate dispatch on recording the uncertainty, keeping quit prompt and
preserving memory-only operation on write failure.

Suggested bucket: other, misleading retry advice and duplicate copy.

Confidence: confirmed by source, no execution.

Possible cover: R-3J7J9 allows loss of about the last second of speech.

Proposed drop: none

Synthesis: crates/farhelm-helm-client/src/transfers.rs:247-258,315-319 immediately sends the request independently of
polling its answer. In session_pane/tests.rs:3746-3762 the simulated quit replaces the holder only after hand_off at
5635-5655 settles both writer and worker. It can catch a missing description update, but cannot catch the
dispatch-before-persistence interval. The queued-close test at terminal/attachments/tests.rs:952-975 guards only
shutdown before dispatch.
