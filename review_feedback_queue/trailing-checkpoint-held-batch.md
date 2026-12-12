# A batch of held prompts can exceed the checkpoint byte limit

Reviewed commit: e8c8f0ae711a54939abeca3e16fd4453f046b658

## TLDR

A long conversation ID repeated across held prompts can leave a checkpoint too large to read on reconnect.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

I used high because a supervisor that cannot read the latest checkpoint can strand the session. A later, smaller save
before reconnect can avoid this.

Reviewer `send/s10`, log line 60, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1047-1049,1550-1555`

TLDR If several waiting prompts go out together with an unusually long agent-supplied conversation ID, reconnecting
before the backlog drains can leave Farhelm unable to reattach. acp.rs:495-496,855-860 accepts the opening session ID as
a string without a length limit (:1292 checks only clears). :687-692,1502-1506 and driver.rs:185-188 copy it into every
encoded prompt. :1047-1049,1550-55,2248-50 now release multiple prompts together. runtime.rs:747-751 checks only
preceding bytes on user input. :915-926,2211-2224,2274-2285 checkpoint all generated messages before writing even one.
The individual messages can each fit agent-host/src/protocol.rs:74 while together exceeding checkpoint.rs:396-398 (3
MiB), still fitting encode :264-272. Adoption then gives Unusable runtime.rs:1959-1973. Contradicts R-PS4ZX
direct_agent/CONTRACT.md:303-309 “so no checkpoint records more than a later runtime can read”. Bound the opening ID
before reuse, budget aggregate encoded bytes on release, and check a batch with long IDs against decode.

Bucket other, confirmed for supported stream inputs as a defensive bound, severe if triggered but no evidence ordinary
UI queues multiple at supervisor or supported agent chooses such IDs.

R-JWP00 other-agent prompt delivery dormant, modern desktop limits one in flight.

possible_cover R-S4PS3 CONTRACT/global.md:72,289-294 accepts hostile host denial of service to helm or app, not
unreadable supervisor-written checkpoints. proposed_drop false. Separate byte path from s1. Synthesis
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. The ID originates in the agent's successful ACP open/load/resume reply,
acp.rs:498,893-898,1731,1749-1751,1766, within runtime.rs:557-569 and checkpoint.rs:85 (4 MiB line). The validation at
acp.rs:1379 protects /clear only. Prompts originate in a viewer's SendPrompt, accepted one by one via
service/direct_stream.rs:241-249,270-276, runtime.rs:797-816, acp.rs:2260-2289, not the disabled R-JWP00 other-agent
path. During cancel_sent the server can hold multiple such frames. Desktop view.rs:1369-1377,1407-1437 normally
serializes them by echo, so ordinary typing alone does not demonstrate the batch. Conditional interaction with s7
(ready/r8): while cancel is outstanding a matching unsolicited live user_message_chunk clears sending in
view.rs:1088-1102, allowing the next local prompt through before the server has released the prior one. Requires unusual
agent output in addition to the long ID, no evidence of routine vendor behavior. Turn completion drains all in
acp.rs:1674-1676,1633-1645,1592-1596. Checkpoint read fails :396-398 before reconciliation, even if the host has since
written some inputs. Only an adoption while that oversized record is still latest is affected. If the connection stays
up and pending writes drain, a subsequent smaller checkpoint can replace it. Otherwise runtime.rs:2165-2179,1953-1964
stops adoption and waits, R-HADPJ direct_agent/CONTRACT.md:304-310 leaves the live host alone and Unknown until a
compatible reader takes over. This is a conditional availability issue, no demonstrated destruction of work. Other
retained, possible_cover R-S4PS3 as above. proposed_drop false.
