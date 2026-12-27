# Layout-cache comparison misses changes in the actual clickable area

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

The vendor test can pass with different pointer targets in the two windows.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `core-2/l4` at `vendor/gpui/src/randomized_element_tree.rs:3478`.

vendor/gpui/src/randomized_element_tree.rs:3348-3352 promises hitbox equality but 3468-3483 compares only raw
rectangles. vendor/gpui/src/window.rs:6495-6508 stores the prepaint mask and behavior separately, and 1217-1239 clips
and stops on these when dispatching. A stale prepaint mask on an otherwise identically positioned hitbox changes the
clickable area while paint masks can remain identical. The scene snapshot at randomized_element_tree.rs:3004-3064 reads
paint data, not those hitbox fields. Compare ordered bounds, masks and behavior across windows, ignoring window-local
IDs. This resolves the lead as a test gap, not evidence of a renderer defect.

Suggested bucket: other, vendor test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
