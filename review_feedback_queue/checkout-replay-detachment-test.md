# Checkout replay tests no longer detect a detached session when the plan survives

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A retry could leave a failed session disconnected from its checkout and the revised test would pass.

## Details

### Source from `restart/l4`

Change under review: 3070236dca848e843acc13063d3960c2d83e4c95

Location: `crates/farhelm-supervisor/src/service/core.rs:42707-42726`

In crates/farhelm-supervisor/src/service/core.rs:42669-42678 membership is checked before replay. After replay
42707-42726 checks only the registry IDs and listed session ID. The deletion checks at 42734-42752 need only that the
session disappears and the foreign folder survives, both consistent with no membership. The former member_working_copy
query (src/store.rs:4196-4213) used the join in src/working_copies.rs:987-998, whereas working_copy_rows
(src/store.rs:4349-4362) lists the registry independently. Keep the new count and also compare membership to the
original plan after replay. The success case at core.rs:39288-39302 lost the same assertion but has adjacent coverage at
39331-39366.

Suggested bucket: other, regression in test coverage only. Confidence: confirmed by source, no claim of a shipped
detachment.

Possible cover: none

Proposed drop: none

Revision: confirmed the independent registry SELECT at crates/farhelm-supervisor/src/working_copies.rs:1019-1031. The
deletion assertions do not check retirement of the plan required by
crates/farhelm-supervisor/src/checkouts/CONTRACT.md:77-78,165-171 (R-WYDPA). Retain a post-replay membership check and
verify plan retirement after Delete.

Synthesis revision: confirmed the absence of an indirect assertion.
crates/farhelm-supervisor/src/service/teardown.rs:870-902 enumerates memberships to emit the preserved-folder notice.
store.rs:4515-4535 likewise retires records through membership IDs only. Both loops are empty for an already detached
session. The separate teardown test at teardown.rs:3969,3978-3996 explicitly adds membership and cannot catch its loss
during replay.
