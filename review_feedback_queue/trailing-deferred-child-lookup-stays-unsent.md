# A deferred child lookup stays unsent when request slots free up through unsubscribe timeouts

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

After rapid conversation clears, a worker can remain absent from the list and automatic suspension can stay blocked even
once the agent is idle.

## Details

Review codex-9/l10 at 4202cc9c28b46500c00eb1f7758f80980186f53e

crates/farhelm-supervisor/src/direct_agent/codex/open.rs:219-246,321-327 permits successive clears with earlier
unsubscribe requests unanswered. At 29 pending calls codex.rs:944-956 defers the metadata lookup required by R-ZE9PQ,
leaving children.rs:547-550,706-710 incomplete. codex/tests/switch.rs:840-858 models that load and verifies an
unsubscribe reply wakes the lookup. But codex.rs:1028-1049 removes a timed-out unsubscribe and returns without retrying,
unlike the reply path at :1147. Once all expire, :999-1011 schedules no wake for Needed. A quiet stream can therefore
leave the lookup pending indefinitely. Check the same fixture with timeout rather than successful reply. Reconsider
waiting metadata after nonfatal deadlines that release capacity, retaining R-PS4ZX's three spare slots. The later clear
integration supplies this source of slot pressure.

Suggested bucket: other, rare backlog and delayed idle suspension. Confidence: confirmed by source for the pending-call
state exercised by the existing fixture. No timing or incidence observed.

Possible coverage: none
