# Wayland drop regression test no longer distinguishes first motion from release position

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A regression that sends a file to the first area crossed instead of where it was released could now pass the dedicated
check.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `linux-1/l3` at `vendor/gpui_platform_linux/src/linux/wayland/client.rs:3410`.

Source review confirms the coverage loss. vendor/gpui_platform_linux/src/linux/wayland/client.rs:3412-3428 exercises
only one motion before completion and discards both window identities and the offer. The removed test used two distinct
motions, verified the latter for both events and checked finish/destroy. Lines 3431-3496 cover cancellation and stale
completion, not a successful multi-motion drop. Compare the old test with the new one and the selected test filter in
.agents/validation.md:672. Restore the intermediate motion and window and offer assertions in the patch and tree.
Current production lines 466-469,486-499,514-522 correctly use the latest position. No runtime defect claimed.

Suggested bucket: other, lost regression coverage only.

Confidence: confirmed.

Possible cover: R-G9KB0 requires the release point.

Proposed drop: none
