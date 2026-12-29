# A failed named restart can still let plain Restart return to an older chat when the prior host was connected

Reviewed commit: 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

## TLDR

If a chat reports its new conversation while a named restart is starting, and that restart fails to open a conversation,
plain Restart can silently resume the older saved one.

## Details

Review chat-3/l7 at 7ed2e742425434ed5f4afe4b07cfb2f18b84060e (incomplete fix, underlying fallback predates this change).

Static trace in crates/farhelm-supervisor/src. Start with saved A and an ACP run still opening B after a named restart.
A second named restart C can take its capture snapshot before B reports (service/core.rs:14420–14436). B can report
before the transcript decision at service/core/direct_agents.rs:4210–4224, with no intervening ticker save. Named C
bypasses the mismatch (1128–1155), closes the connected runtime (4390–4406) and publishes a replacement before ending
the old host (4847–4868). service/core.rs:3931–3950 obtains its only fallback from service/status.rs:720–724, which
returns None for B because the old link is connected or closed, never Gone
(direct_agent/runtime.rs:4031–4033,5583–5598). If C fails before opening, no ID replaces A. The next plain restart takes
A (service/core/direct_agents.rs:4148–4162) and finds neither a current ID nor an inherited mismatch
(4230–4244,4346–4350). R-BPTZ2 requires an already observed mismatch to survive a failed opening. Compare
service/core/tests/direct_agents.rs:12827, which starts with an already gone host. Preserve the last report at
replacement, including a connected run whose host Restart itself retires, excluding uncheckpointed clears. Use it only
for refusal until a newer report.

Suggested bucket: high, wrong conversation and misleading history, no established destruction of the agent’s saved work.
Confidence: confirmed by source, no runtime observation.

Possible coverage: R-BPTZ2 permits a later clear, not a report visible before the decision. R-BQ832.

Synthesis revision: stop consent settles the previous reachability question. service/core/direct_agents.rs:4847–4913
returns after publishing the process and cleaning up its predecessor, without waiting for a conversation.
direct_agent/runtime.rs:3911–3926 treats a connected core with no exit as running, independent of ACP readiness.
service/core/direct_agents.rs:1020–1040,1263–1273 allows it with consent. Even if B must be ready when checked, B can
report during the awaited store read at service/core.rs:14436 before status is checked. No tick has to run during that
interval and direct_agents.rs:3883–3891 rejects later captures from a closed handle. R-K9YVJ's accepted gap names
terminal harnesses only. The existing test at service/core/tests/direct_agents.rs:13026 also models a connected unsaved
B using failed capture writes.
