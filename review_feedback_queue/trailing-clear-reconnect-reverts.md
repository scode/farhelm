# A clear already shown as successful can revert to the old conversation on reconnect

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A reconnect with missing output can undo a successful clear and restore the previous conversation as the Restart target.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

I kept the higher priority because the older conversation can become the durable Restart target. If the new target is
independently recoverable, this is a disruption to recovery.

Reviewer `clear/l8`, log line 58, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:867-875,1972-2012,2031-2045`

Reviewed commit 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f, reconciled at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
A clear that viewers saw succeed can roll back on a host reconnect. Later prompts and Restart can use the previous
conversation indefinitely. Reviewed runtime.rs:867-875,1972-2012,2031-2045.

At tip crates/farhelm-supervisor/src/direct_agent/acp.rs:1397-1434 assigns the new identity and orders a replacement
snapshot. runtime.rs:994-1001,1055-1058,1895-1906 publishes that change without requiring an accepted checkpoint. With
no further setup messages or held prompts, :2392-2404,2232-2245 can wait for the next due checkpoint. If the link fails
meanwhile and enough subsequent output evicts that response (crates/agent-host/CONTRACT.md R-G7KCV:409-427), :2191-2209
restores the pending clear. :1146-1148,636-644 and acp.rs:2407-2412,1495-1506 retain the old ID with a warning that
clear failed. After replay runtime.rs:1305-1307 exposes that old ID, :1722-1733 deduplicates only the last attempted
value, and service/core/direct_agents.rs:1550-1585,1620-1637,1716-1724 can keep or recapture it and Restart it. This
needs a live disconnect and journal pressure, not an OS crash, concurrent Restart (l17), an unwritten request (l15 /
restore r8), or out-of-order updates (restore r9). Require a stored switch before publishing success or fence the older
core against an already published identity.

Bucket highest per R-RW2D3 CONTRACT/agent-integration.md:208-210 for wrong-conversation resume, no claim of disclosure
or erased vendor data.

Confidence confirmed for source ordering, conditional on eviction and no intervening successful checkpoint, no
execution.

possible_cover R-BWGME CONTRACT.md:543-548 (“before the agent named a conversation, the old one goes on”) does not
address an already shown success. CONTRACT/sessions-restart.md R-GC9N8:75-76,344-348 covers OS crash or power loss,
R-BPTZ2:69-70,322-327 a brief Restart window. R-J0AV3:73-74,337-342 treats resuming a stale capture as a consequence of
the underlying tracking bug. This is the underlying live rollback. proposed_drop false.
