# A full chat can silently refuse Send from a deleted session’s notice during dictation

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

While recording in a chat, the user can click Send on an older recording's notice and get no explanation that they must
free an attachment slot.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/l14` at `crates/gui/farhelm-gui/src/voice/controller.rs:815-821`.

Under crates/gui/farhelm-gui/src, start hands-free dictation with one free slot and fill it by paste
(direct_agent/view.rs:5697-5713,5724-5726,5874-5907). A different recording whose session is gone still has an enabled
redirect (voice/notice.rs:379-383,206-231 and voice/controller.rs:125-136). Send fails before queueing at
controller.rs:249 and the only feedback at :815-821 goes to the same status slot as the live microphone. :414-421
returns capture status instead, voice/overlay.rs:32-33 uses only that value, and controller.rs:1098-1110 expires the
error after eight seconds even if the microphone is still listening. Check the banner and status through that interval.
Disable redirect with the slot explanation or show refusal in its own notice. Compare R-3J7J9 and R-27FD6 for refusal
reason and slot handling. Unlike speech-3/l5 this concerns another take's manual redirect, not the automatic cutoff.

Suggested bucket: other, silent failed action, neither recording discarded.

Confidence: confirmed by source for this ordering, no execution.

Possible cover: none

Proposed drop: none
