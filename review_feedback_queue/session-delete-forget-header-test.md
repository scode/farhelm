# Session Delete test discards the very header it claims must be absent

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A regression offering to forget a sandbox from session Delete could pass the new test.

## Details

### Source from `sandbox-keys/f5`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs:607`

Relative to crates/farhelm-helm/src/tensorlake/. hosts_key_tests.rs:582-611 specifies no marker but checks only status,
text and retained sessions for the session route. hosts_tests.rs:2028-2055 discards headers. The check at
hosts_key_tests.rs:620-628 is for retry-delete, a different route. Return or inspect the session response headers and
assert the forget marker is absent there too (R-XTYXT).

Suggested bucket: other, limited to test or contract coverage unless noted.

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
