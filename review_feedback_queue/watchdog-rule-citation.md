# New watchdog comments cite the accepted-reply rule for a client timeout it does not specify

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The review trail points readers to the wrong contract for when a stalled command resets the window.

## Details

### Source from `host-check/f1`

Change under review: f6b4f79409a7e1eea4388d34ad9bdb51fee6a38b

Location: `crates/farhelm-helm/src/provisioning.rs:8531`

In crates/farhelm-helm/src/ see provisioning.rs:8531, environment/podman/tests.rs:2473, tensorlake/api.rs:489 and
tensorlake/tests.rs:1234. R-JC44E in crates/farhelm-helm/CONTRACT.md lists accepted replies. The watchdog belongs to
crates/farhelm-helm-client/CONTRACT.md:96-101 R-5SWCC and INTERNALS.md:17 R-MGP5E. Ordered waiting time differs from
unordered. Cite those owners and keep the local reason for bounding the operation, per the required Comment scope check.

Suggested bucket: other, contract traceability only

Confidence: confirmed by contract text

Possible cover: none

Proposed drop: none
