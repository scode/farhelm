# The relay test samples the handler before queued requests necessarily reach it

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The new assertion can miss a request forwarded before a local refusal, especially for the last verb.

## Details

### Source from `terminal-tests/l2`

Change under review: 1957e24d12f6e8a8707654ac33adff7478fcf90d

Location: `crates/farhelm/tests/e2e/agent_relay.rs:726-729`

agent_relay.rs:172-185 runs the helm on a separate connection, 124-127 records only handler entry, and 323-325 waits
solely for the asking peer’s response. crates/farhelm-supervisor/src/service/agent_relay.rs:337-347 separates enqueue
from answering. A regression that waits for a successful helm reply before refusing is covered, but one that queues then
refuses can pass because the other writer and handler need not run before the assertion. No current wrong forwarding
observed. Use the frame tap at agent_relay.rs:188-199 and order a positive sentinel on that upward queue after the
refusals, then assert the exact forwarded sequence.

Suggested bucket: other, test coverage only. Confidence: confirmed. Source analysis only.

Possible cover: none

Proposed drop: none
