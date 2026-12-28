# The no-retries summary leaves out required behavior on failed status checks

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the summary alone would let a single temporary failure end a billed build.

## Details

### Source from `sandbox-build/l2`

Change under review: ef460aac15bcb5c0dab26ed090502594c6d4ea25

Location: `crates/farhelm-helm/src/tensorlake/INTERNALS.md:13`

R-1T7K3 at crates/farhelm-helm/src/tensorlake/INTERNALS.md:13-14 says requests are never retried. Lines 243-249 require
continuing particular waits after transport, 5xx, 429 and decode errors and reporting the last failed read at expiry. A
builder stopping on the first 503 follows the summary while violating the detail, as would an accepted Resume after
5901256ab20c553db043404dacb02c0a8b5cfa08. Distinguish individual requests from continued polling in the summary and name
the differing waits and deadline diagnostic. This is a spec defect, the classifier itself distinguishes the cases.

Suggested bucket: other, misleading maintenance contract

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
