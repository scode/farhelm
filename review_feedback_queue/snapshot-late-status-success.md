# Build and preparation can start another status check after their deadline and accept late success

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A billed snapshot job can continue beyond its stated wait and proceed on a late answer.

## Details

### Source from `sandbox-build/l1`

Change under review: ef460aac15bcb5c0dab26ed090502594c6d4ea25

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1343`

In crates/farhelm-helm/src/tensorlake/build.rs:1336-75,1457-81,2286-2315,2347-75, a passing failure just before expiry
leads to a full poll sleep and another GET. Success is handled before checking the clock. Helpers at 814-829 and 2139-49
race only cancellation. See R-B0VDK and R-1T7K3. Earlier loops already allowed overruns on pending answers, this commit
extends them to failed reads. Bound both waits and reads by timeout_at with the same deadline, keeping the last failed
read outside it. Tests in tensorlake/build_tests.rs:1859 and tensorlake/prepared_tests.rs:1023 check error strings and
step, not elapsed time or delayed success.

Suggested bucket: other, bounded overrun on a slow last read

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
