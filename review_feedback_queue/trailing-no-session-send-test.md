# The no-session test passes even if Send looks enabled and offers no recovery guidance

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

The regression check would miss the loss of the instruction to open a running session.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/f2` at `crates/gui/farhelm-gui/src/session_pane/tests.rs:3989-4007`.

voice_recording_without_any_session_waits_for_one claims the notice must say how to get an agent under R-3J7J9.
notice_buttons at :3208-3217 records only IDs and roles. With no selection, even an enabled Send calling
voice/controller.rs:785-788 does nothing. Removing both the disabled state and help in voice/notice.rs:235-244 leaves
all assertions satisfied. Check disabled semantics and the actual hover help as in the terminal exit test at :3275-3278.

Suggested bucket: other, test coverage gap.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
