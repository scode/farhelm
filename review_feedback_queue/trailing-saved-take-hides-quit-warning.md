# A saved first recording hides the quit-loss warning for an unsaved second take

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

If the disk fills after one saved take, the session can show two recordings and only the first one's saved status.
Quitting loses the other without the promised warning.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/l9` at `crates/gui/farhelm-gui/src/voice/recordings.rs:578-590`.

In crates/gui/farhelm-gui/src/voice/, recordings.rs:753-777,802-806 marks only the failed recording unsaved. With the
first waiting and the second refused from the first write, kept at 578-590 exposes the count but only first.saved.
overlay.rs:466-479 therefore renders Saved on this computer. notice.rs:383-389 suppresses all same-session notices while
that bar shows. No quit flush (recordings.rs:468-470). R-3J7J9 and R-37E83 require reporting the memory-only state.
Check two waiting takes in the same open session with different write outcomes. Expose a separate count and warning for
other unsaved recordings or leave their warnings visible.

Suggested bucket: highest, the second take can be lost in full on ordinary quit without warning. Disk refusal itself is
anticipated, silent loss is not.

Confidence: confirmed by source only

Possible cover: R-3J7J9 shows oldest first but also requires warning about quit loss.

Proposed drop: none Search 2: speech-2/l7's addendum overlaps this case. Consolidate warning coverage, preserving two
independent checks. This case needs neither dismissal nor a session switch. The other needs only one take and no visible
bar. The two predicates at notice.rs:385-387 are alternatives, so changing only one leaves the other gap.
