# GPU timing test accepts a frame list with no timestamp queries

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A broken GPU timer can pass the benchmark regression test even if it stops measuring every frame.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `wgpu-1/f2` at `vendor/gpui_renderer_wgpu/src/wgpu_renderer.rs:3045`.

vendor/gpui_renderer_wgpu/src/wgpu_renderer.rs:2666 adds one entry per timed call. Lines 2393-2406 always push one
duration for each entry even when zero passes or no timestamp pairs were recorded, because take(...).sum() gives zero on
an empty iterator. Lines 3045-3058 check only timing vector length and a later empty vector. Trace omission of the
reservation at :2433 on a timestamp-only adapter. Check timestamp reservations before readback and require exactly two
values per pass, without demanding a nonzero time on coarse clocks. Fragment assertions exercise a separate pool.

Suggested bucket: other, upstream benchmark coverage only.

Confidence: confirmed by source only

Possible cover: none

Proposed drop: none
