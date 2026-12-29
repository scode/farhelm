# A second disconnect before recovery saves can put newer messages before older ones in the record and recall list

Reviewed commit: bd48358c9cc993da752c4446f8fe9bd45ee588b6

## TLDR

When the agent connection drops twice, a message sent between reconnects can appear older than messages already reported
lost. This reverses recall order and can make the newest message age out first.

## Details

Review messages-10/l10 at bd48358c9cc993da752c4446f8fe9bd45ee588b6

Static trace in crates/farhelm-supervisor/src/direct_agent/runtime.rs:6390-6402,6468-6498,5814-5839. Recovery lists
unsaved A from the first connection. The runtime publishes Connected before saving the recovered list. An agent can
submit B via 4926-4928,4977-4988 while the first recovery checkpoint is being encoded outside the lock at 7015-7041. If
that connection also breaks before the host stores the checkpoint, both IDs are absent in the same old checkpoint. At
1942-1957 unsaved_prompts puts open B first, then appends the unsaved loss A. At 2327-2329 and 2010-2022 the next
adoption uses that order. prompts.rs:209-222 accepts and lists B then A, contrary to R-ACCKR acceptance order and
R-6A50T oldest-first list. R-F8PMQ preserves list order for ties. prompts.rs:459-479 also evicts from that order.
Preserve the original acceptance sequence for record reconstruction and put prior losses ahead of newly settled messages
for list reconstruction. Check both sequences on consecutive adoptions with an intervening acceptance and no successful
save.

Suggested bucket: other, incorrect ordering on repeated connection loss. Actual eviction of user work beyond the normal
bounds is not established here. Confidence: confirmed by source, no execution.

Possible coverage: R-650Q4 permits losing unsaved notices on another disconnect but does not permit reversing retained
messages.

Correction after following the caller: use an idle, ready ACP run with no prior prompts. Do not depend on relay delivery
during launch (crates/farhelm-supervisor/src/service/core.rs:14061-14072,2526-2564). For this run the relay can submit A
and B, each on a connected core. Each unsaved local echo is absent from the restored checkpoint. Each loss can retain
After::Prompt(its own ID) from runtime.rs:1863-1879. Both absent anchors map to slot zero at
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1977-1990, where the reversed list order is preserved.
runtime/tests.rs:15198-15221 saves before each rollback, so it never exercises this case.

### Additional evidence from messages-5/l5

Outside the assigned change. git log -S 'fn unsaved_prompts' identifies bd48358c9cc993da752c4446f8fe9bd45ee588b6, while
5d8f9419 runtime.rs:1846–1877 only warns. For the owning review, runtime.rs:6390–6402,6490–6506 publishes the recovered
core before the next checkpoint, 4977–5005 permits a new send and 1942–1957 places that open send ahead of the older
unsaved loss on a second reconnect to the original checkpoint. prompts.rs:216–230 accepts in supplied order. Check
R-ACCKR acceptance order and R-6A50T oldest first. No highest impact established for reordering.
