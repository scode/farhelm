# Deleted-session Send stays enabled when the open agent has ended or its stream is disconnected

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

A saved recording offers to send to an unavailable agent. Clicking can switch the user away from their shell before
refusing.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/f1` at `crates/gui/farhelm-gui/src/voice/controller.rs:125-136`.

Under crates/gui/farhelm-gui/src/, voice/controller.rs:125-136 checks the session row and set inertness only. A terminal
exit or a failed stream can precede a row change. Compare terminal/attached.rs:1801-1814 and
direct_agent/view.rs:5705-5712. voice/notice.rs:206-244 enables the button whenever that row check succeeds.
voice/controller.rs:785-821 changes tabs before checking the actual surface. R-3J7J9 requires disabled Send with
guidance. Trace an orphan recording while the open terminal emits an exit as in session_pane/tests.rs
voice_agent_exit_keeps_the_speech_for_a_restart, keeping the session row unchanged. Observe main surface availability
from the presenter, show the relevant disabled reason and recheck before switching.

Suggested bucket: other, failed action and unexpected navigation, recording retained.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
