# The reload rule summary still allows a damaged tab to direct users to a Delete that must fail

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The reload rule summary still allows a damaged tab to direct users to a Delete that must fail

## Details

### Source from `recovery/l1`

Change under review: 50f8932b1c5b677d184ed09464d10e05fbf3e0e1

Location: `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:55`

R-06A3M lines 55–57 require listing and refusing Close only. The previous generic refusal satisfies that summary even
for a damaged record, violating lines 142–145 and spec-lore/HISTORY.md:1217–1223. Include the named record, Delete
refusal and qualified advice in the summary. Current host_tabs.rs:1071–1086 implements the detail.

Suggested bucket: other — contract inconsistency, no demonstrated runtime harm. Confidence: confirmed (source only).

Possible cover: none

Proposed drop: none

Coverage check against bcdbb36d crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:55-58. Main now
points to cause-specific advice and Delete limits but leaves the named damaged record to detail.
