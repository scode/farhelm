# A successful session Delete or Replace can leave files uploading when the helm still lists the removed session

Reviewed commit: ac55bc0b7850c91bf83f3fb46c7b9c13a66f73c3

## TLDR

If Farhelm deletes a session but cannot update its cached list, remaining files can still be sent and reported as
ordinary failures instead of being stopped and identified as unsent.

## Details

Review hosts-12/l7 at ac55bc0b7850c91bf83f3fb46c7b9c13a66f73c3

Source only at range end. crates/farhelm-helm/src/sessions.rs:5487-5490,1844-1856 treats forgetting the deleted source
as best effort for both commands. A failed cache write at crates/farhelm-helm/src/manager.rs:3265-3270 exits before the
change notification. R-6XCCZ pushes available changes before the reply but cannot remove that stale row. Under
crates/gui/farhelm-gui/src/, session_list/delete.rs:595-598,641-648 and session_list/replace.rs:620-624 record the
success. terminal/attachments.rs:1158-1171 consults it only for absent rows. An ordinary nonretired row therefore leaves
the queue running. Trace a batch during a successful Delete with the cache update failing and no intervening refresh. At
:1609-1637 even a failed first transfer advances the batch. R-DYVZK requires cutoff on deletion or replacement.
Interrupt existing queues on command confirmation independently of row absence, leaving inferred omissions subject to
R-269TH. terminal/set/tests.rs:2930-2988 removes the row before success and misses this case.

Suggested bucket: other, extra attempts and incorrect reporting on a rare stale listing, originals intact. Confidence:
confirmed by source.

Possible coverage: chat-2/l1 concerns a sibling with no command evidence. This case has evidence for the exact source.
