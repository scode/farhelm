# Format 10 split adoption checks consistency but never asserts recovery of the prior lost prompt or the final unread count

Reviewed commit: 5d8f9419e147966fd1994f6f55130ea92e91b1eb

## TLDR

A regression that forgets an older session's undelivered message could pass the upgrade tests.

## Details

Review messages-3/l2 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb

Narrowed after checking restoration validation. In crates/farhelm-supervisor/src/direct_agent,
checkpoint/tests.rs:746–773 makes split with two unread prompts and an earlier loss named lost.
checkpoint/tests.rs:1346–1360 and 956–970 decode and restore it. acp.rs:6466–6480 does reject saved outstanding requests
missing their matching unread entries. That indirect check cannot establish that the old loss survives, or that the two
prompts remain unread after adoption. runtime.rs:894–921 validates before building the core. Its snapshot at 3253–3272
omits the separate prompt record and list per R-6A50T, as does the status compared in checkpoint/tests.rs:1126–1149. For
example dropping just the restored list when constructing the core leaves the compared fields intact.
runtime/tests.rs:12690–12695 omits split in the v10 runtime test. Compare 12719–12731, where later formats check both
values after adoption. Call adopts_acp_goldens(10) for that same check. R-AE47K covers these fields.

Suggested bucket: other, test coverage only. Confidence: confirmed by source. No observed message loss.

Possible coverage: none

### Related report from focus-2/l11

Upgrade tests could miss an older chat losing track of messages still awaiting evidence of delivery or kept for
recovery.

Review focus-2/l11 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb

Refined after tracing the implicit assertions. In crates/farhelm-supervisor,
tests/fixtures/direct-agent-checkpoint/v10/split.blob has two sent unread prompts and undelivered lost with text edit
this and /uploads/notes. Under src/direct_agent, checkpoint/tests.rs:1346-1360,956-969,1066-1147 does restore split,
checking transcript IDs and text, active second turn and status. checkpoint.rs:618-636 validates both structures.
runtime.rs:894 and acp.rs:6466-6479 require every surviving request to match a sent unread ID, so dropping only its
record could fail. This does not independently pin the two records after restore or the lost entry in the separate list.
runtime/tests.rs:12687-12695 exercises other format 10 host fixtures including form answers. Only 11–13 use lines
12697-12731 to check unread count two and presence of lost on the host path. Use adopts_acp_goldens(10) too. Explicitly
compare IDs, split linkage and recovered content if claiming those, or drive replies to test settlement. The newer
predicate alone verifies neither exact contents nor subsequent settlement. Verify by comparing helper calls with
split.view.json and the saved fields. No demonstrated product loss.

Suggested bucket: other, test coverage. Confidence: confirmed by source.

Possible coverage: Messages-3 l2 per user, consolidate as one gap.

### Related report from messages-5/l3

An upgrade regression affecting two unanswered messages and a previous loss could escape the host compatibility test for
the first version that saved them.

Review messages-5/l3 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb

crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:921–925 (R-AE47K) requires real runtime adoption against a real
host. In that directory checkpoint/tests.rs:1349–1359 includes split in the decoded views, but
runtime/tests.rs:12690–12695 invokes only the four older helpers. Compare runtime/tests.rs:12700–12731, where only
formats 11–13 exercise split on a host and check two unread prompts and the retained loss. Use adopts_acp_goldens(10)
for format 10 too. Static inspection only.

Suggested bucket: other, missing regression coverage without demonstrated runtime failure. Confidence: confirmed.

Possible coverage: messages-3 l2 describes the same fixture gap. Consolidate with that record.

Synthesis revision: checkpoint/tests.rs:743–772,956–980,1066–1082,1346–1360 and v10/split.view.json establish that split
is present, decodes, passes Core::restore consistency checks and shows two echoes, the first turn end and the second
active turn plus status. The test would catch rejection or changed visible history. The writer comparison at
introduction also pinned the serialized record. Neither snapshot nor status asserts two unread entries or the prior
loss, which travel separately on attachment. runtime/tests.rs:12724–12729 checks unread count and membership of lost
only on 11–13, not exact identities, split RPC linkage or loss contents. Route 10 through that helper and assert those
values if testing semantics. This is one missing real-host case, not missing coverage of every format 10 state.
