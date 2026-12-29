# The panic test cited for abandoned agent launches runs a non-agent launch with its waiter still present

Reviewed commit: c90d102832c95ea77a8ab146f4843ce64501a589

## TLDR

The test cited for a crashed agent launch leaving no notice can pass even if a crash posts one for an agent whose wait
ended.

## Details

Review launch-5/f1 at c90d102832c95ea77a8ab146f4843ce64501a589

CONTRACT/agent-cli-environments.md:377-392 R-6Y7V6 cites
crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs:881-939. Its new empty-bell check follows f.start()
at :887, which passes EnvironmentConsent::Unconfirmed at :313 and retains the result receiver through :935. Both
independently exclude a normal agent failure notice under provisioning/tensorlake_add.rs:472-490,1486-1509. An erroneous
panic handler that posts only for abandoned agent requests would pass. Keep the useful run and receiver assertions, and
separately exercise an allowed agent launch after its waiter has left, synchronizing with completion of panic handling
before reading notices.

Suggested bucket: other, a gap in stated test coverage only. Confidence: confirmed by source.

Possible coverage: none.
