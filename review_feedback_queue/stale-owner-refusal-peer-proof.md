# Setup can count an old ownership refusal as evidence that the new sessions connection reached the checked peer

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Setup that finds Farhelm already running can report success even when the fresh sessions connection failed.

## Details

### Source from `ssh/l3`

Change under review: 5d00c45d6e339ba501c4e76c2f8e60f2dbce6476

Location: `crates/farhelm-helm/src/provisioning/service.rs:4212`

The retained refusal case resolves the lead. Under crates/farhelm-helm/src/, manager.rs:5161-5169,5186-5216 keeps
OwnedElsewhere and stamps it with the current attempt even if the retry failed or needed sign-in. The peer is retained
until a transport opens, then overwritten before a supervisor answers (6413-6418). If ownership was refused on the
checked peer while setup ran, then the attach retry fails before opening transport, provisioning/service.rs:4698-4715
returns failure but :4209-4222 converts it to success based on the retained state and peer. Further caller check: the
last known-owner gate is :3616 before the asynchronous probe, registration and sessions nudge at :3620-3659 and
:1752-1772. A different helm taking ownership after the probe can therefore cause a refusal before attach. This
contradicts :4197-4199 and cannot establish R-HG9BC (CONTRACT/hosts-connection.md:559-561). Return fresh refusal
evidence tied to the answering attempt from attach, distinct from a retained refusal or timeout.

Suggested bucket: other, narrow timing and host state. Confidence: confirmed by source, including timing. Synthesis: the
setup probe can return an unowned supervisor and a competing helm can acquire it while registration awaits the store at
:1736-1750. The independent sessions actor can publish OwnedElsewhere for the same identity
(manager.rs:6545-6565,5384-5407) before attach. Registration also nudges that actor. There is no ownership gate between
successful registration and :3504-3507. On the attach nudge :3938 precedes :5725-5728, so the retry draws a higher
ticket. A cancelled sign-in returns immediately without exhausting the ladder (:5773). OwnedElsewhere suppresses the
waiting stage (:5950), survives this failure with the new ticket (:5216-5234), and passes :1299-1301. The retained state
remains stable during the freeze. See also the prior failed-retry assertion :13089-13108. provisioning.rs:10010-10080
varies skew and movement but never retries from an ownership refusal. This is a reachable ordering, not a runtime
observation.

Possible cover: none

Proposed drop: none
