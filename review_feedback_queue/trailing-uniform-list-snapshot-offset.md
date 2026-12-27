# A snapshot omits clamped uniform-list position, so a correct renderer can fail the full-render comparison

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A short list that grows can appear at different positions in the two vendor test windows even when layout caching is
correct.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `core-2/l3` at `vendor/gpui/src/randomized_element_tree.rs:1832`.

Synthesis extends the evidence to the snapshot contract. vendor/gpui/src/randomized_element_tree.rs:731-734 promises all
rendering state. Lines 709-728 recreate empty handle maps. Lines 760-767,1826-1840 allow a uniform list to increase
count or height without changing list_version. A positive scroll request initially clamped to zero because the rows fit
stays zero on the persistent handle at 2634-2654. When rows exceed the 32px cap at 2671 the reference at 3325-3344
applies the original request. Verify by following a non-row-aligned offset through
vendor/gpui/src/elements/uniform_list.rs:679-682, elements/div.rs:2378,2644-2657 (shared clamp), and
elements/uniform_list.rs:474-501 (row origin). The separate layout-cache test starts both windows with persistent
handles. Apply identical requested offsets each frame or include actual scroll state in snapshots.

Suggested bucket: other, vendor test and benchmark tooling.

Confidence: confirmed by source, no seed run.

Possible cover: none

Proposed drop: none
