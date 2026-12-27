# Failed timestamp read leaves old GPU statistics attached to later benchmark frames

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A benchmark that continues after a GPU readback error can silently report counts from the wrong frames.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `wgpu-1/f1` at `vendor/gpui_renderer_wgpu/src/wgpu_renderer.rs:2393`.

In vendor/gpui_renderer_wgpu/src/wgpu_renderer.rs:2391-2421, when both query types are available, taking the frame
counts and reading timestamps with ? before reading pass statistics loses the frame list but leaves the statistics pool
reserved on timestamp failure. QueryPool::read at :2490-2550 consumes only its own reservations and can fail on
submission, polling or mapping. Trace one failed read and a later successful batch through :2429-2445 and :2723-29. New
statistics append after the orphaned values but aggregation starts at the old values. Reset both pools' reservations
together on error or discard the batch atomically. The test at :2996-3059 exercises only successful reads.

Suggested bucket: other, bench-support only, requires continued use after error.

Confidence: confirmed conditional source path, no claim that Farhelm runs this benchmark.

Possible cover: none

Proposed drop: none
