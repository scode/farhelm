# GPUI’s ID churn test can replay cached children with their old IDs

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

The test can pass without changing IDs in entire cached subtrees, missing the invalidations it aims to exercise.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `core-2/l2` at `vendor/gpui/src/randomized_element_tree.rs:820`.

Confirmed via vendor/gpui/src/randomized_element_tree.rs:817-823,2356-2365,2794-2798. For a top-level cached entity with
unchanged geometry, the generation changes only inside the body. Its outer ID is stable
(vendor/gpui/src/view.rs:353-355). Root notification targets only that entity's ancestors and itself
(vendor/gpui/src/app/context.rs:216-217, vendor/gpui/src/window.rs:2904-2916). In a normal non-refresh frame
view.rs:540-561 thus reuses the child without running its body. Both test windows do this at
randomized_element_tree.rs:3357-3364,3400, and 3056-3061 masks generation. Check full generated IDs after churn for a
top-level cached child. Notify cached entities too or key their wrapper by generation.

Suggested bucket: other, vendor test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
