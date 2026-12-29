# Retry now disappearance test stops checking for deletion before the listing removes the checkout

Reviewed commit: 5e79128d8ba00e41acbca9c422d261e51e204e1c

## TLDR

The test could pass if receiving the empty list caused the question to send a delete as it closed.

## Details

Review navigation-6/f1 at 5e79128d8ba00e41acbca9c422d261e51e204e1c

crates/gui/farhelm-gui/src/rail_notices/tests.rs:1091-1114 promises no delete. The only command scan at 1104-1109
precedes processing the empty reply. After settling, 1113 checks only that no layer remains. Check the remaining fake
commands for a delete after settle as the host-loss case does at 1125-1133. This concerns the test's coverage only.

Suggested bucket: other, test gap with no production deletion shown Confidence: confirmed by source

Possible coverage: none

Verified the fake is a drain since the last call (crates/farhelm-helm-client/src/fake.rs:161-170), with no final drop
assertion on commands. test_support.rs:309-312 only pumps work and checks GUI invariants. A command generated while
processing the final reply is outside the checked batch.
