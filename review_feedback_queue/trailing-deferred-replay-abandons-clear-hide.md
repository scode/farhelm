# A deferred replay that abandons a clear can still hide the continuing chat and let Restart resume an older one

Reviewed commit: 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

## TLDR

A later host loss might suppress the last chat ID after an interrupted clear.

## Details

Review chat-3/l1 at 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

Static only. In crates/farhelm-supervisor/src/direct_agent/runtime.rs:6445 an interrupted private replay can set
pending_clear. If the next adoption loses that answer to a journal gap (acp.rs:6037–6044), returns to the old chat and
then defers on subsequent output, runtime.rs:6464 skips resetting the marker. resume_output at 1202 and retry_begin at
6663 don't reset it. At retirement (5700), observe at 4158–4164 only clears it for an equal or larger conversation
count. service/status.rs:717–718 suppresses the old ID. Retire the marker when replay catches up to the original
boundary, respecting any newer clear.

Suggested bucket: high, a silent wrong conversation, no evidence that the agent's work is destroyed. Confidence: likely
from source under interrupted replay with a trimmed answer, further requests and unsuccessful capture.

Possible coverage: R-BWGME, R-K32D7, R-BQ832.

Revision: the published report need not be capturable. With saved A, B can be a conversation whose ID the agent can name
but the supervisor cannot record (service/core/tests/direct_agents.rs:12922–12935, R-BQ832), or capture writes can fail
(13042–13074). After a private replay sees B's clear open C but disconnects, a subsequent journal gap can remove C's
answer (agent host R-00SKY). acp.rs:6037–6044,3368–3398 now tells the user B continues. No fresh transcript increments
runtime.rs:2634. Later automatic replies can fill the intent bound in that replay (runtime.rs:1152–1165,
runtime/tests.rs:14118–14145). Even after draining, no reset occurs. At host loss runtime.rs:5693–5714,5198–5213 retains
B with the obsolete flag, suppressing refusal. service/core/direct_agents.rs:4148–4162 prefers A to B and
runtime.rs:5222–5233 yields no decision ID. A distinct route for valid B is failed Delete after host shutdown
(service/teardown.rs:808–821,352–353), which reopens without a published report but with this same marker
(service/core/direct_agents.rs:5014–5025, runtime.rs:4785–4799). R-BWGME distinguishes replay that already abandoned the
clear from loss of the host during the switch.
