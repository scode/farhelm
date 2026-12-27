# Removing random subtrees retains both new list caches for the tree’s lifetime

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A long-running GPUI test or benchmark that replaces nodes can keep growing memory even with a fixed number of live
nodes.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `core-2/f1` at `vendor/gpui/src/randomized_element_tree.rs:998`.

vendor/gpui/src/randomized_element_tree.rs:635-636,2635-2636,2682-2683 keep list handles and state by node ID on the
root. Lines 991-998 clean up only ordinary scroll handles. Inspect all uses of the two new maps and follow a rendered
list through subtree removal and insertion of a fresh node. Neither map removes entries. Remove both entries for each
removed descendant in the existing cleanup traversal and check map sizes after removal.

Suggested bucket: other, restricted to vendor test/benchmark trees.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
