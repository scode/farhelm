# A delayed tab-open reply can restore a tab already reaped and removed by a newer listing

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A short-lived shell can leave a dead tab in the strip until the next poll even after the host has reported its exit.

## Details

### Source from `transport/l3`

Change under review: 2688572d19c079424d9f015ffd1a82328eacd53c

Location: `crates/farhelm-helm/src/sessions.rs:5899`

crates/farhelm-supervisor/src/service/core.rs:15939-15955 releases the lifecycle guard and hints before
handlers.rs:2712-2714 sends TabOpened. A shell surviving the initial check can exit while the reply awaits handling
(R-X6VMT, R-YDVED). A list reflecting the exit can be recorded first, consuming that hint
(crates/farhelm-helm/src/manager.rs:6974-6978). sessions.rs:5897-5906 then treats absence as proof the open has not been
recorded and appends the gone tab. manager.rs:3058-3090 only requests an immediate list on provisional Unknown. A normal
definite session thus waits for another hint or the 30s backstop. Track intervening refreshes and reconcile ambiguous
edits with a fresh listing. The held-list test covers the reverse order. This narrows the original lead to the tab case.

Suggested bucket: other, temporary false tab. Confidence: confirmed by source with reordered handling.

Possible cover: none

Proposed drop: none
