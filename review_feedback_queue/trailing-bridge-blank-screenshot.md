# The Linux automation bridge can save a blank screenshot as successful when drawing submission fails

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A developer can receive a successful screenshot result even though the GPU never drew the window into the saved image.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `patches-1/l3` at `vendor/gpui_renderer_wgpu/src/wgpu_renderer.rs:309`.

Source trace resolves the lead. The new mandatory depth attachment (:1454–1488) can be invalid after a nonfatal
allocation failure (:1616–1649, wgpu-1/l4), even with a valid color texture. wgpu-core 31.0.1
src/command/render.rs:1963–1967 validates that view. src/device/queue.rs:1694–1759,1908–1939 rejects invalid commands
before device loss is required, returning None. vendor/gpui_renderer_wgpu/src/wgpu_context.rs:39–52 records the error.
Unlike the readback submit at wgpu_renderer.rs:2807–2811, :1609–1612 ignores the new optional drawing submission and
returns success. :309–310 copies the fresh, undrawn color texture if memory is now available. No GPU error check follows
as it does at :2694–2696. See vendor/gpui_platform_linux/src/linux/wayland/window.rs:2071–2077 and
vendor/gpui-agent/gpui/gpui-agent/src/lib.rs:633–642 for the success reply. Propagate a missing draw submission via
context before readback and mirror in the bridge patch. The older port did not check GPU errors either, but lacked this
mandatory depth failure path and the new optional submission API.

Suggested bucket: other, affects development screenshots only.

Confidence: confirmed from source for a rejected draw with successful copy, no GPU behavior observed.

Possible cover: wgpu-1/l4 covers cached depth recovery, not checking draw success during capture.

Proposed drop: none
