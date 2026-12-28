# Wrong-key lookup at the settle boundary can start unnecessary billed preparation

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A setup rerun can start billed work for a host whose earlier creation the saved key cannot settle.

## Details

### Source from `sandbox-keys/f7`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/reach.rs:188`

Relative to crates/farhelm-helm/src/tensorlake/. Correction after tracing the source handoff. reach.rs:185-199 returns
None for a different key's 404 while the request is recent. ../provisioning/tensorlake_add.rs:1479-1486 samples time
again. Crossing the 15-minute boundary between these checks makes needs_snapshot true despite no sender evidence. A
pending row has no ID and can have both permissions (961-988). With a replacement project's rebuilt recipe and no fresh
preparation, 1659-1737 starts billed preparation before 1768-77 calls hosts.rs:677-705, where the second lookup refuses.
No replacement host or lost record established under a normally advancing clock. Return a distinct pending outcome or
check the sender before returning None (R-GD1VE, R-689P5). ../provisioning/tensorlake_add_tests.rs:3950-3984 starts past
the boundary and misses this race. Impact is extra billed work in a narrow timing window.

Suggested bucket: other, narrow timing window for extra billed work.

Confidence: confirmed by source, corrected impact classification after caller review

Possible cover: none

Proposed drop: none
