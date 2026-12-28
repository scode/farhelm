# The Delete summary omits cases where the helm must withhold the forget offer

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the summary could invite users to forget a sandbox while it is still starting.

## Details

### Source from `sandbox-keys/f3`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/CONTRACT.md:241`

Paths relative to crates/farhelm-helm/src/tensorlake/. R-V61JM at CONTRACT.md:241-244 calls for a marked 409 when no
saved key can confirm deletion. Lines 582-583 exclude pending creates within 15 minutes and empty host reservations.
hosts.rs:949-966 correctly returns an unmarked refusal with no key for either, as required by R-SQ526 and R-RHMWC.
Include those exclusions in the summary and distinguish a first unconfirmed attempt from an already consented retry in
the late-reply detail.

Suggested bucket: other because the current implementation withholds the offer

Confidence: confirmed by source

Possible cover: none

Proposed drop: none

### Related evidence from `key-storage/f4`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `CONTRACT/tensorlake-hosts.md:142-146`

R-RHMWC lines 145-146 attach 15 minutes only to settling absence. Lines 621-624 also impose it on forgetting. R-ZSN74
lines 195-198 says a missing key leads to an offer without stating the wait. A one-minute-old request with no saved key
would be offered immediately under the summaries alone. State the wait for both outcomes and refer to the reservation
exception R-SQ526. The code in crates/farhelm-helm/src/tensorlake/hosts.rs:949-966 withholds the offer.

Suggested bucket: other, product specification only. Confidence: confirmed by source.

Possible cover: sandbox-keys/f3 covers the same omission in module rule R-V61JM. Consolidate with the product wording.

Proposed drop: none
