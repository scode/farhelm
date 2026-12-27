# Dismissing a saved recording notice hides a later failure to save its audio

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

Farhelm can tell someone their interrupted recording is saved, learn that the save failed after they dismiss the notice,
and let them quit without warning that the speech will be lost.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/l7` at `crates/gui/farhelm-gui/src/voice/notice.rs:385-387`.

Under crates/gui/farhelm-gui/src, trace switching sessions after audio while the writer still has the first append
outstanding. voice/recordings.rs:221-227,735-761 marks the take saved on queueing. voice/notice.rs:125-132,197-204
offers Dismiss on the saved message. voice/recordings.rs:541-543,768-776,802-806 retains dismissal when the append fails
and only notifies observers. The writer skips subsequent audio at 754-755. voice/notice.rs:385-387 suppresses the
updated notice, and voice/overlay.rs:471-477 is on the other session. No warning reaches the user who remains away
before quitting. R-3J7J9 requires saying that quitting loses the recording. Respect dismissal of the original notice but
post a separate save failure warning on a late failure. Verify the dismissed then failed ordering with the original
session off screen. Distinct from failure to finish startup recovery before quit, here the app knows the write failed.

Suggested bucket: highest, the only audio can be in memory when the user quits after explicit saved feedback.

Confidence: confirmed by source for this ordering, no execution.

Possible cover: R-3J7J9 permits losing about the last second and requires honoring Dismiss. Neither covers silently
losing the entire take after a known write failure.

Proposed drop: none Additional checks: voice/recordings.rs:724-731 reports channel acceptance only,
voice/CONTRACT.md:116-119 (R-37E83) requires reporting failed saves. bootstrap.rs:423 enters recording shutdown with no
save check. The same warning gap can persist on return if an older saved recording waits: notice.rs:385-387 suppresses
all that session's notices, recordings.rs:578-590 returns first.saved and overlay.rs:466-479 gives only the count and
first item's storage result. Include a warning for any failed hidden take.
