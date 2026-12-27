# Huge-path test passes with all offscreen tiles retained

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A regression that sends offscreen drawing work to the GPU would pass the test intended to catch it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `drawing-2/l5` at `vendor/gpui/src/path_winding.rs:742`.

vendor/gpui/src/path_winding.rs:713–742 tests the merged tile count. At scale 1.5 this square spans 60,000 device pixels
on each axis. Lines 146–177 select 1024 px cells. The merge at 324–380 yields four corners, four edge strips and a
single interior before clipping. The mask sits entirely inside that interior. Both the correct count of one and the
unfiltered count of nine pass the assertion at 742. Check the test against scene.rs:1268–1270 and path_winding.rs:91–98.
Assert the one visible tile and that the unfiltered count was larger, or compare the retained geometry to the
intersections. The 10,000 cap also measures merged tiles rather than grid size.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no runtime observation.

Possible cover: none

Proposed drop: none.
