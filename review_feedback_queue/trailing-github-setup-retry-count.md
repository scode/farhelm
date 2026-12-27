# The failed GitHub setup retry test no longer checks that setup runs only once

Reviewed commit: 0ab74c6e02be591a010cabcb47a4da8c058b348a

## TLDR

A retry that runs GitHub setup twice on the host could pass the test intended to catch it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l10` at `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs:1605`.

crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs:1591-1611 slices the operations for this reconnect but
excludes only endpoint work and checks just the final pair. Earlier duplicate setup attempts in that slice would satisfy
both assertions and leave the same file and stamp. Restore the count of configure-github-helper within retried alongside
the order check. The count at 1552-1558 applies to another scenario.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source. No runtime behavior alleged.

Possible cover: none

Proposed drop: none
