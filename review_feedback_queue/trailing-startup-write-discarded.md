# A discarded handshake can leave the editor queue waiting for an impossible startup

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

When an agent stops reading during setup, prompts can wait indefinitely for a startup that cannot finish.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

I used high because the editor can accept work indefinitely while waiting for an impossible startup. The process has to
remain alive after it stops reading input.

Reviewer `ready/r21`, log line 58, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1121-1132,1191-1194,1250-1255`

TLDR When an agent stops accepting input during setup but keeps running, Farhelm can warn about the failed write yet
continue showing “starting” and accepting prompts that cannot go out.

Details: crates/farhelm-supervisor/src/direct_agent/acp.rs:2080-2088 enters Initializing and sends Initialize as
Protocol. The host can discard the write while output remains open (crates/agent-host/CONTRACT.md R-2EFTN:683-701,
src/host.rs:686-705,743-771). runtime.rs:1191-1194,1121-1132 removes the intent and warns. acp.rs:2395-2412 settles only
Clearing and still projects Starting. The handshake cannot get a normal response (:1623-1640),
runtime.rs:516-518,707-718 has no exit or closed stdout to act on, and the new viewer gate at
crates/gui/farhelm-gui/src/direct_agent/view.rs:1314-1322,1459-1467 holds every accepted editor submission locally. Tip
acp.rs:2170-2178,2479-2497, runtime.rs:1194-1209,1266-1271,1326-1332,2252-2288 unchanged.

R-650Q4 crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:342-345 requires a warning, which occurs. R-N0Z5E:238-245
and CONTRACT/direct-agents.md R-0STE1:118-122 call for error/failed setup when the protocol cannot open. Distinguish
required startup requests from optional protocol replies or fail setup when the host reports permanently closed stdin.

Check discarded initialization with stdout still open.

Bucket other, confirmed source path conditional on a process remaining live with stdout open. No claim of observed
vendor occurrence, automatic loss or need for a generic startup timeout. The unhandled write predates this patch, the
indefinite local queue and amber status follow from the new behavior. Distinct from send s21 (active turn) and clear l24
(fresh conversation).

possible_cover warning requirement only, proposed_drop false.
