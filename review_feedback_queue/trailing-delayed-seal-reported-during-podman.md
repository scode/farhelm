# A delayed seal reported during Podman inspection can still be followed by Suspend

Reviewed commit: 7b5c8fcfec818b3d6853ec8edfc60e3967048b5c

## TLDR

A pending Suspend can freeze a container after Farhelm has learned it must delete it, delaying deletion until the
operation finishes.

## Details

Review environment-4/l2 at 7b5c8fcfec818b3d6853ec8edfc60e3967048b5c

R-GF2WF and R-865W8. A session Delete whose reply times out can release its lock before the actor receives the sealed
listing (R-Z9MHP, R-R77B1). In crates/farhelm-helm/src/environment/lifecycle.rs:78-108,132 the manual request passes its
only seal check with the provisioning lock held. In crates/farhelm-helm/src/environment/podman.rs:953-960 the provider
awaits inspection before withdrawing the connected actor. That actor can register the late seal at
crates/farhelm-helm/src/manager.rs:7705-7707,3385-3396 without taking the provisioning lock. Change::perform at
environment/lifecycle.rs:213-244 checks only the always-true manual predicate and proceeds through the hold to Podman
pause at environment/podman.rs:974-976. Recheck the seal after validation and after parking, releasing any hold on
refusal. Compare the existing scheduled-start test, which reports the seal before the task ever runs. This route
concerns connected Suspend, not proof of a disconnected automatic restart. Synthesis extension to establish
reachability. sessions/sandbox.rs:274,308–322 returns without moving the lock into the late observer. The finisher at
403–410 cannot act during Suspend. manager.rs:3582–3587 checks ownership only, and 2114–2150 withdraws the actor without
consulting the seal. environment/podman.rs:1975 selects pause on running. The locked eligibility check satisfies the
timing named in R-865W8, but R-GF2WF promises refusal once known and contains no exception for a change still in
validation.

Suggested bucket: other, unnecessary lifecycle operation and potential delay while deletion waits. Confidence: confirmed
by source for the ordering, no execution.

Possible coverage: R-865W8 requires a locked check but does not explicitly accept a seal received during validation.
