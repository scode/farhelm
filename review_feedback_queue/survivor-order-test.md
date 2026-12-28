# The survivor message test cannot detect a regression to reporting PIDs in input order

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The order check passes even if the list of surviving programs starts coming out in arbitrary discovery order.

## Details

### Source from `agent-lifecycle/f1`

Change under review: f04f64a682349c7ac27403687e1ef47fd66ef675

Location: `crates/farhelm-supervisor/src/service/sweep.rs:2886`

crates/farhelm-supervisor/src/service/sweep.rs:2883-2900 supplies ascending ranges in both cases. Preserving input order
would give identical output, even for the truncation check. The current implementation at 93-103,130-137 orders the keys
correctly. Verify by comparing the expected strings with the incoming iterator. Supply descending or shuffled PIDs and
assert the ascending list and cutoff.

Suggested bucket: other, limited test gap only. Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
