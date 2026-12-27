# GPUI’s random tree overcounts click handlers in snapshot and test metrics

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

The random tree reports handlers it never installs. This affects vendor test metrics and snapshot counts, with no impact
established for desktop users.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `core-2/l1` at `vendor/gpui/src/randomized_element_tree.rs:2435`.

Narrowing the earlier impact because vendor/gpui/src/randomized_element_tree.rs:239-295 gates work counters on
cfg(test). The public snapshot count at 371-376 and rendering counter at 2435 use 1471-1472, which counts every click
flag. Lines 1421-1429,1448-1449,1465 allow a non-entity with ID not divisible by three to be unkeyed with that flag.
Lines 2794-2811 skip click registration on it. Trace that combination to verify. The test at 3213-3231 forces all
entities, hence all keyed. Count clicks only when keyed in a shared node method and check a mixed tree.

Suggested bucket: other, vendor tooling only.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
