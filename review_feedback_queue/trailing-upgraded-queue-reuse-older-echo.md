# An upgraded queue can reuse an older echo’s ID and hide the undelivered message from Up

Reviewed commit: 5d8f9419e147966fd1994f6f55130ea92e91b1eb

## TLDR

After an upgrade, a waiting message that never gets sent can be missing from recall because a different earlier message
appears in the chat under the same ID.

## Details

Review messages-5/l8 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb

Formats 7–9 allowed repeated IDs (parent crates/farhelm-proto/src/direct_agent/CONTRACT.md R-QEZRK). In
crates/farhelm-supervisor/src/direct_agent/acp.rs:6354–6394,6430–6453 an already written turn with a retained echo but
no outstanding write is absent from the migrated record. Its ID can be reused unchanged by a queued prompt, contrary to
R-ACCKR's replacement of repeated old IDs. runtime.rs:4876–4879 and acp.rs:6319–6325 can even associate this waiting
entry with the old open turn. If the agent exits before release, runtime.rs:1895–1935 takes the queued text but records
the colliding ID. crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1950–1982 then skips the loss because the
earlier echo already has that ID. Reserve retained echo IDs when deriving IDs for waiting prompts, including when
checking generated replacements. Extend checkpoint/tests.rs:1929–1971 beyond duplicates among waiting or outstanding
entries to cover a written prompt and a different waiting one.

Suggested bucket: other, rare recovery defect with the text still in the host list. Confidence: confirmed by source for
this supported old checkpoint shape. No observed collision in a shipped client.

Possible coverage: R-AE47K treats old written messages as read, but R-ACCKR still requires replacement IDs on repeated
waiting prompts.

Verification: acp.rs:6139,1971–1991 drops the held prompt on exit and runtime.rs:2717–2729 reports it. A fresh viewer
uses recall_prompts directly at crates/gui/farhelm-gui/src/direct_agent/view.rs:6030–6050. R-ACCKR at
CONTRACT.md:2980–2983 explicitly covers repeated waiting IDs. The parent GUI at view.rs:4527 generated UUIDs, so this is
a legacy compatibility edge, not a common desktop sequence.

Possible overlap with review_feedback_queue/FILTER.md — Upgrades from older releases combined with another rare
condition. Migration of formats 7–9 combines reused IDs with exit before the waiting entry is released. Recall omits
that entry while the host retains its text. The upgrade filter requires a prior release. An older checkpoint writer is
identified, but its release status is not established here.
