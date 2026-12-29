# The disconnect test checks a container actor it never starts

Reviewed commit: 635570c77df3dcb808811e04e69a8a364dd20fd6

## TLDR

The test can pass even if disconnecting during Forget leaves the container connection running.

## Details

Review hosts-15/l8 at 635570c77df3dcb808811e04e69a8a364dd20fd6

crates/farhelm-helm/src/environment/forget_host/tests.rs:302-350 starts the fleet before inserting the container and
never syncs it. Compare :847-865 where the existing teardown test finishes setup and syncs the registry. The disconnect
test at :1276-1298 asserts child actor absence without first establishing presence. It does test committed row deletion
and parent disappearance. Even after adding the actor, wait_for_result at :386-395 observes only the parent.
forget_host.rs:292-319 removes actors in ascending ID order and manager.rs:4335-4368 signals each stop independently.
Establish both actors first and wait for both to leave, bounded by the test deadline. Check that omitting only child
teardown would fail the assertion.

Suggested bucket: other, test coverage only. Confidence: confirmed. rest_harness.rs:1600-1621 starts the manager before
container registration. manager.rs:1998,2323-2330,4024 and the absence of any sync in the check or Forget path confirm
that registration here does not start an actor. This revises the earlier provisional assessment. Source only.

Possible coverage: none
