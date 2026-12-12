# Adoption abandons a clear that the host has not yet written

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Recovery can abandon a clear the host has yet to write and send held prompts into the old conversation.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

I used the higher of the two recommendations. Subsequent prompts can go to the previous conversation despite the agent
eventually opening a fresh one.

### Adoption abandons a clear that the host has not yet written

Reviewer `restore/r8`, log line 40, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:571-579,942-969`

TLDR After a supervisor interruption, a prompt typed for a fresh conversation can go to the old one even though the
agent subsequently opens the fresh one.

Details at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. crates/agent-host/CONTRACT.md:680-690,697-710 R-2EFTN allows an
accepted message to remain unwritten under pipe backpressure through a disconnect. The journal can trim earlier output
independently (R-G7KCV:409-427), including stderr. With a stored clear opening and adoption Info showing an already
existing gap and input_written still at or below that request’s start, the answer could not be in that gap.
crates/farhelm-supervisor/src/direct_agent/runtime.rs:2191-2192,1134-1163 classifies the request inherited.
on_gap:636-644 excludes inherited messages from the unsent list. acp.rs:2407-2413,1452-1506 forgets the opening, sends
held prompts to the prior ID, then ignores the eventual answer. The host remains committed to writing the original
opening. Distinguish journal gaps proven to precede delivery using the original Info output and input offsets, without
resending the inherited request.

Check adopted state with a blocked stdin and gap already in the journal, unlike runtime/tests.rs:1726-1763 which treats
a locally marked sent request as delivered.

Bucket high, confidence confirmed from source for this allowed host state, no execution. Caveat depends on backpressure
and enough output to trim, no established cross-principal disclosure.

possible_cover R-BWGME CONTRACT.md:543-548 explicitly excludes “unless the request the clear waits for had not yet been
handed to the agent, whose answer the lost output cannot have held”. proposed_drop false. The never-accepted variant
differs since reassignment forces checkpoint processing first (runtime.rs:2397-2404). At the reviewed commit
direct_agent/runtime.rs:1972-1973,942-969,571-579 and acp.rs:2221-2227,1321-1380,1470-1477 contain the inherited-message
and output gap branches. Synthesis: same source defect as clear/l15. Different from clear/l8, which needs a written
opening and loss of the reply after exposing success. Here the first adoption Info proves the request still unwritten
and the gap already present, and no success need have been visible.

R-650Q4 crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:342-345 requires waiting on accepted but unwritten
messages. R-BWGME:543-548 gives the reason the undelivered request survives. Keep high for directing subsequent user
prompts to a different context despite the host continuing to deliver the opening. Caveat clear/l15 assessed other given
the warning and timing. No claim of losing an established Restart ID or of a cross-principal disclosure. No proposed
drop.

### A gap that predates delivery can still abandon an inherited clear

Reviewer `clear/l15`, log line 57, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:568-578,938-966,1972-1973`

TLDR: A gap that predates delivery can still abandon an inherited clear. Split from l8. At adoption an accepted but
unwritten session/new is marked inherited (965). It cannot have been answered in a gap ending at or before that Info.end
(crates/agent-host/CONTRACT.md:649-655 input_written measures bytes delivered to stdin). But the unsent predicate
excludes inherited messages, so acp.rs:2223-2227 abandons the clear and can send held prompts to the old conversation,
even though the agent still gets the request and its later answer is ignored (:1530-1536). Use the adoption input and
output watermarks to preserve a request known not to have been written before that gap.

R-BWGME excludes a request not yet handed to the agent because its reply cannot be lost. Caveat: test
a_gap_before_the_clear_reaches_the_agent_keeps_the_clear calls a handoff to the connection sent. A live unacknowledged
write is ambiguous, but Info proves non-delivery for this replay prefix. Narrow timing, warning visible.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false. Reconciled f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Same
inherited-input case as restore r8. Strongest premise is input_written <= start < end <= input_accepted with stdin open
and gap.to <= adoption Info.end. No byte of that request was written before that journal prefix
(crates/agent-host/CONTRACT.md:645-655). runtime.rs:1134-1164,2191-2192 retains it as inherited but :636-644 excludes it
from the unsent set. acp.rs:2399-2413 therefore ends the clear in conflict with R-BWGME CONTRACT.md:543-548. This
excludes live writes, partial writes and gaps beyond the sampled prefix. No wrong-conversation Restart or security
consequence established. Retain bucket other.
