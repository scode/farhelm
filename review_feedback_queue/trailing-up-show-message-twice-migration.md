# Up can show a message twice after migration renames an outstanding write but leaves its original echo unchanged

Reviewed commit: 5d8f9419e147966fd1994f6f55130ea92e91b1eb

## TLDR

After an upgrade with more than 64 messages still awaiting writes, the first message can appear again as the newest
recall choice if the agent exits without answering.

## Details

Review messages-5/l9 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb

In crates/farhelm-supervisor/src/direct_agent, the parent runtime.rs:967,1674 onward allows 65 short sends behind a
blocked write. Parent acp.rs:3516–3549,3563–3572 issues each split request with an identified echo. With distinct IDs
and texts retained in format 9, acp.rs:6379–6394 now assigns the first a compact ID regardless of its valid original ID.
It leaves the transcript ID unchanged. At exit runtime.rs:1860–1885,1911–1934 retrieves that text by turn and places its
new ID after the last echo. Under crates/gui/farhelm-gui/src/direct_agent, transcript.rs:1950–1990 only skips entries
matching a surviving echo by ID. Thus 64 others match but the first is appended again. view.rs:6042–6047,6079–6095
collapses adjacent repeats only. Keep compact IDs but also update the corresponding retained echo by turn during
migration. checkpoint/tests.rs:2039–2059 clears the transcript, missing this case.

Suggested bucket: other, rare duplicated history. Confidence: confirmed by static source for the supported format, no
execution.

Possible coverage: R-F8PMQ (GUI INTERNALS.md:1307–1316) permits duplication on replay without IDs. Here the checkpoint
has IDs and the run needs no session/load. R-ACCKR requires one ID for the message. Distinct from l8, which involves two
different prompts sharing an ID.

Possible overlap with review_feedback_queue/FILTER.md — Upgrades from older releases combined with another rare
condition. Migration from format 9 requires over 64 outstanding writes and exit without answers. Only the recall order
and duplication are affected. The upgrade filter requires a prior release. An older checkpoint writer is identified, but
its release status is not established here.
