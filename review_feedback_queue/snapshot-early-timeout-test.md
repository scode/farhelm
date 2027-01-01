# Deadline tests accept early expiry with the right timeout message

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Tests would miss a change that gives up on a temporary outage too soon.

## Details

### Source from `sandbox-build/f1`

Change under review: 5901256ab20c553db043404dacb02c0a8b5cfa08

Location: `crates/farhelm-helm/src/tensorlake/hosts_tests.rs:2739`

Relative to crates/farhelm-helm/src/tensorlake/. hosts_tests.rs:2723-50 claims 60/120 seconds but asserts only text.
Several failed reads followed by the expected timeout text would pass even if the clock had advanced only seconds. The
one-failure recovery test at 2686-2721 cannot catch this. Same issue for ef460aac15bcb5c0dab26ed090502594c6d4ea25
build_tests.rs:1859-80 and prepared_tests.rs:1023-49 (also l1). Check virtual time at the first and last poll or control
a reply near the deadline. For starts hosts_tests.rs:642 checks only the lower bound. Separate cleanup time from the
polling interval.

Suggested bucket: other, test coverage

Confidence: confirmed by source

Possible cover: none

Proposed drop: none

## Review through e9b79ca5 (provision-2/f1)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

The checks can pass even if Farhelm abandons a billed startup early during an outage.

Review report provision-2/f1 on 33d4dd79d463c78c8000cdfbb2b84495d5f077ac

In crates/farhelm-helm/src/tensorlake/, build_tests.rs:2045–2075 and prepared_tests.rs:1089–1128 claim to verify expiry
at the deadline. They queue many failed reads and compare the step and text only. api.rs:269–280 prints the configured
limit irrespective of elapsed time. The new recovery cases at build_tests.rs:2103–2135 and prepared_tests.rs:1189–1223
have the same blind spot. An early timeout after a few failures with the same wording passes. The original deadline
assertions already had this gap. Measure paused time from the first ID read to the onset of cleanup, excluding cleanup
itself, or check the corresponding number of polls under the fixture’s immediate replies. Compare hosts_tests.rs:988.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
