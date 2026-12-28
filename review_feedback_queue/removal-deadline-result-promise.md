# The new removal timeout promises Hosts will show a result even for log-only failures

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Users waiting for a removal that subsequently fails can be told to expect a result that will never appear in Hosts.

## Details

Independent check. Main ui_channel.rs:1416-1421 supplies neutral SSH progress, and sandbox.rs:568-572 directs machine
failures to Notifications or Hosts. Neither cited implementation establishes that the original hosts.rs:1855-1870
removal handler now uses those helpers or that the provider-specific timeout prefix omits the unconditional promise.
Full coverage of the original response remains unverified.

### Source from `transport/f1`

Change under review: 55a017c88026a3e48e9fe40d77dce3b2f42e625a

Location: `crates/farhelm-helm/src/hosts.rs:1865`

Synthesis distinguishes the new explicit promise from c1’s accepted lack of a state.
crates/farhelm-helm/src/hosts.rs:1855-1870 unconditionally says “Hosts will show the result.”
crates/gui/farhelm-gui/src/hosts/remove/tests.rs:574-612 pins these words even for SSH.
crates/gui/farhelm-gui/src/prompt/CONTRACT.md:445-450 R-TRBNN says the row continues saying in progress on failure, with
the reason only logged. The same limitation affects unsealed machines under R-0Z07M and R-AJ1SR. Keep the progress
statement but remove the unconditional promise or qualify it and align the exact text assertions including
provisioning/session_launch_failure_tests.rs:1244-1249.

Suggested bucket: other, misleading guidance after a slow removal. Confidence: confirmed by source and contract.

Possible cover: R-TRBNN accepts the stale row, not a guarantee of eventual reporting.

Proposed drop: none
