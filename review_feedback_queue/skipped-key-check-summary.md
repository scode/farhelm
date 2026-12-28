# The key-check summary promises a reachability result even when the check is skipped

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A caller can read an empty result as confirmation that the saved key still sees all resources, even after that key has
stopped working.

## Details

### Source from `sandbox-keys/f2`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/CONTRACT.md:187`

Paths relative to crates/farhelm-helm/src/tensorlake/. R-VT9RJ at CONTRACT.md:187-189 promises the unconfirmed list and
recording saved-key reach. Lines 373-374 and key_check.rs:70-78 skip a repeated saved key entirely. With a revoked saved
key and existing hosts this returns an empty list, unlike a real check. Even on replacement, key_check.rs:132-149 only
checks the saved key for unknown fingerprints with IDs. Qualify the summary with both limits and specify that a no-op
answer establishes no reachability. build_key_tests.rs:862-881 expects the skip.

Suggested bucket: other because current use is a pre-save warning

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
