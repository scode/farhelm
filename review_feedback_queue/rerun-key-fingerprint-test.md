# Failed setup rerun test would miss losing or replacing the pending create’s key fingerprint

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The new regression test can pass if a failed rerun changes which API key may settle a missing sandbox.

## Details

### Source from `key-storage/l7`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs:4038-4041`

Relative to crates/farhelm-helm/src/. provisioning/tensorlake_add_tests.rs:3976-4010 plants sender evidence but checks
only ID presence as premise. The postcondition at 4039 uses store.rs:1775-1781 same_creation, which deliberately
substitutes the compared key, ignoring any change. A failed rerun that records the wrong key or clears the sender while
preserving name and timestamp passes even though reach.rs:185-199 will use the changed fingerprint on retry. R-ATE0W
tensorlake/INTERNALS.md:474-478. Assert the planted key and its preservation separately for this fixture with no
successful lookup. The failed status, advice and fake create event checks do cover those claims.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
