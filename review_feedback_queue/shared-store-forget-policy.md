# The shared store decides which provider accepts forgetting outside the specified decision sites

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

No current incorrect deletion shown. The rule for which machines can be forgotten is split from the host kind's other
decisions.

## Details

### Source from `key-storage/l5`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/store.rs:3090-3101`

crates/farhelm-helm/src/store.rs:3090-3101 places the exhaustive Tensorlake versus Podman decision on RemovalPermit in
shared code. Compare crates/farhelm-helm/src/environment/CONTRACT.md:429-436 R-0GR9Q and INTERNALS.md R-48XTJ. Move this
decision to an exhaustive HostKind method and call it from the permit check.

Suggested bucket: other, contract placement only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
