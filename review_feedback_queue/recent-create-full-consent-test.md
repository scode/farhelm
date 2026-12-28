# Recent-create refusal test cannot demonstrate that full consent still retains the recipe

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The test can miss a regression that forgets a still-starting machine when consent covers its record.

## Details

### Source from `sandbox-keys/f4`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/build_key_tests.rs:766`

Relative to crates/farhelm-helm/src/tensorlake/. build_key_tests.rs:497-552,766-799 captures consent before adding a
recent build create. It also leaves the builder ID in that same slot, unlike records.rs:129-134. Even if the
recent-create guard failed only with complete consent, build.rs:1740-1763 would still reject this mismatched list. The
no-offer assertion tests the ordinary refusal but cannot establish the separate claim about consent. Use a pending-only
role and pass entries derived after planting it. Check the pending record itself survives. Synthesis qualification: the
GUI ordinarily cannot supply complete consent for a recent create (CONTRACT.md:582-583). This is a test of the route's
stated behavior even with consent, not an established GUI loss. Even with the existing partial consent, the test would
pass if the pending marker alone vanished on refusal, since it only checks that the recipe exists.

Suggested bucket: other, limited to test or contract coverage unless noted.

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
