# Randomized GPUI workloads can report an inherited text change while changing no inherited property

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A vendor test or benchmark asking for one inherited text change can exercise no style invalidation at all or several
changes together.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `core-2/l5` at `vendor/gpui/src/randomized_element_tree.rs:888`.

vendor/gpui/src/randomized_element_tree.rs:424-425,512-513 promise a single inherited field change and report it as
applied. Lines 888-897 call the general mutator at 1986-2023. The highlight and text-kind branches cannot change the
root refinement at 1337,2060-2077. Only the child’s own style supplies these values at 2380-2413,2596-2603. The 20% bulk
branch instead randomizes multiple fields. Verify by comparing the properties applied at 1337 before and after each
selector branch. Use a root-specific choice among inherited properties and ensure one effective value changes.

Suggested bucket: other, vendor test and benchmark fidelity only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
