# The signed-zero cache test passes even if opposite signs cause cache misses

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A regression that makes the app lay out identical text twice could pass this test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `drawing-3/l3` at `vendor/gpui/src/text_system/line_layout.rs:1367`.

vendor/gpui/src/text_system/line_layout.rs:1363-1370 discards the negative-zero result and compares only two
positive-zero boundary lists. Trace a miss through lines 820-849. It recomputes the same positive-zero layout as the
cold call, so the assertion still passes if hashing regresses at vendor/gpui/src/geometry.rs:2992. Keep the first warm
Arc and assert Arc::ptr_eq with the second as well as comparing boundaries. vendor/README.md:1619-1621 documents
prerequisites for these upstream tests.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
