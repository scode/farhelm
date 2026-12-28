# The relay test can pass if admitting a new connection prematurely fails the old pending stop

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The relay test can pass if admitting a new connection prematurely fails the old pending stop

## Details

### Source from `host-status/f2`

Change under review: f6995163e3ae864d40f9cdf8c1bad102a835fed6

Location: `crates/farhelm-supervisor/src/service/agent_relay.rs:929-944`

After registering the new link, the test checks the spawned task’s is_finished() and immediately unregisters the old
link. If registration called fail_all (479-489), the reply would already be sent but the spawned receiver need not have
run. The timeout outcome and remedy checked after unregister would be identical. Trace that ordering with an uncontended
registration on one executor thread. Assert the old pending entry is still present after registration, before
unregister, or directly poll a pinned request for Pending at that boundary.

Suggested bucket: other, diagnostic or test accuracy in a narrow case. Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
