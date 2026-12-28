# The Mac locale summary does not say an empty variable counts as unset

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A future implementation could leave Mac sessions with no UTF-8 default when the launcher supplies empty language
variables.

## Details

### Source from `desktop/f8`

Change under review: e6d5d10df72a1b24c5bfddd6957cd2167285996b

Location: `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:78-80`

R-C1KZ2 says none of the three variables may be set. A presence check would follow that summary yet fail the all-empty
case required at lines 211-212 and tested at crates/farhelm-supervisor/src/service/core/host_launch.rs:1441-1446. Say
"none has a nonempty value" in the summary. The implementation at 216-222 already does this.

Suggested bucket: other, spec only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none.
