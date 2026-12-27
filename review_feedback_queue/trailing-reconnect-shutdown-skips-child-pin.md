# A failed direct create can reconnect to a responsive host and shut it down without pinning its agent

Reviewed commit: 8b4059722f723401e054df8caf4b50e230f2dc5b

## TLDR

Likely, based on source inspection. A delayed host that recovers during cleanup can leave a failed session whose Delete
cannot reach the agent.

## Details

The MayRemain route in create-2/l1 belongs here. It loses the opportunity to pin the child after an initial failure to
connect, independently of the early shutdown described in history-1/l4.

### Evidence at the reviewed revision

The MayRemain route in create-2/l1 belongs here. It loses the opportunity to pin the child after an initial failure to
connect, independently of the early shutdown described in history-1/l4.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-1/l9` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:2023`.

crates/farhelm-supervisor/src/service/core/direct_agents.rs:3260–3272 returns two errors even if the first connection
merely timed out before reading any child. At 2022–2029 the new fallback calls end_agent_host, which at
3136–3142,3172–3174 and 3203–3232 verifies a fresh Info then shuts down without pinning on that connection. A single
delayed start can span first-stage reap timeout (hosts/spawn.rs:626–634) and initial connection, then recover. Even with
a now-readable child, core.rs:17073–17096 receives the original error, and 12809,12855–12864 keep no root for Delete. On
an unscoped launch an unmarked hangup survivor can run on. R-KQHJK requires pinning over the connection used to end the
answering host. Make the final reachable attempt pin before shutdown, still ending on unreadable child and preserving
any uncertainty.

Suggested bucket: high, leftover agent beyond Delete.

Confidence: likely, source only, requires delayed host recovery and an unmarked hangup survivor.

Possible cover: R-XJFA6 if caused by independent rare faults, R-KQHJK allows a genuinely unreadable child, but this path
never checks on the responding connection. Distinct from l4, which never reaches MayRemain.

Proposed drop: none.

Synthesis: Separate from the shared spawn shutdown (l4 and delete-1/l6). Even if spawn hands every answering host to the
caller, the MayRemain retry at 2022–2029 still needs a fresh pin. Distinct from create-2/l6 which obtains a pin at
core.rs:17026 then loses it at 13155–13165 after unconfirmed end. Here there was no pin to retain. create-2/l4 races
background adoption at direct_agents.rs:1608–1634, absent here.

### create-2/l14 — A failed confirmation can shut down a now-responsive agent host without recovering the missing child pin

`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2196`

Commit `5e205d6e7f36279112bf3c00f8369996956f95ec`

Cleanup warns and keeps the session, but a later Delete may still leave the agent running.

After a successful start, a transient adoption failure at 1612–1630 causes an unconfirmed sweep without the child in
service/core.rs:17016–17025. The runtime closes before the fresh verified connection at
direct_agents.rs:2196–2204,3172–3174, which can now succeed but sends Shutdown without Info. Even an available running
child then supplies no root to the retained session. Compare service/core/tests/failed_creates.rs:780–844, which uses a
permanently unpinnable child. Try to pin over the shutdown connection when the runtime has no pin, then sweep and retain
that root. Distinct from l4 (false clean result), l6 (existing pin), and history-1/l9 (failed start, same fallback).
R-E9QT5 in service/sweep/INTERNALS.md:96–100 explicitly includes a pin over the ending connection.
spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md:92–95 describes this for a create whose runtime never
adopted. The later fix implemented it for failed starts but not this post-start path.

Suggested bucket: other, missed cleanup opportunity with a visible warning

Confidence: likely, requires an unmarked hangup survivor outside a scope and host recovery before shutdown

Possible cover: R-KQHJK says a runtime that never adopted gives no root, but does not explain accepting omission of the
fresh connection. R-XJFA6 may cover coincident failures.

Proposed drop: none
