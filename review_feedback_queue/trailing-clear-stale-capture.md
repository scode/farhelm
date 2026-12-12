# Out-of-order status updates can undo a captured conversation change

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A late status update can temporarily restore an obsolete Restart target and cause a refusal.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `restore/r9`, log line 41, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1800-1822`

TLDR A successful /clear may temporarily switch the session's saved restart target back to the old conversation even
after saving the new one.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 under crates/farhelm-supervisor/src/, direct_agent/runtime.rs:2019-2041
releases the core lock between reading status and publishing. A concurrent viewer input refresh (1795-1804) can read the
old ID while the clear is pending, pause before publishing, then publish after the independent host task (2260-2268) has
processed success and published the new ID and the service has captured it. service/core/direct_agents.rs:1554-1584
takes a claim but samples that same watch again. The generation is unchanged, and runtime.rs:1722-1731 checks only the
last ID, so the old ID can be persisted again at service/core/direct_agents.rs:1611-1637. Publish under the same lock or
reject obsolete samples by sequence number.

Check delayed input publication over two capture attempts.

Bucket other.

Confidence source confirmed for this scheduling window, not observed. Caveats the host task refreshes again and
service/core/direct_agents.rs:1756-1761 checks the real ID at carry so an ordinary unnamed Restart while the agent is
still live is refused rather than silently resuming the old ID.

possible_cover R-BPTZ2 CONTRACT/sessions-restart.md:322-325 accepts a brief previous-ID window.

R-K32D7 direct_agent/INTERNALS.md:207-214 “The conversation is read again once the claim is held” addresses preventing
regression. No explicit acceptance of overwriting a newer capture in the same generation. proposed_drop false. At the
reviewed commit compare direct_agent/runtime.rs:1500-1509,1570-1583,1800-1822 with
service/core/direct_agents.rs:1552,1571-1583,1620. Synthesis at tip: distinct from clear/l8 (reconstructed core has
actually reverted) and clear/l17 (successful opening after carry). In this ordering the real core already has the new
ID. service/core/direct_agents.rs:389-409,1756-1761 refuses a mismatching unnamed Restart. Keep other for stale
persistence and temporary refusal. CONTRACT/agent-integration.md:208-210 R-RW2D3 would make a wrong resume highest, but
this would require losing the core before it corrects the stale value and no subsequent recovery of the new ID. That
additional outcome is not established. proposed_drop false.
