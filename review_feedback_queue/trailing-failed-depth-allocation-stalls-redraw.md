# One failed Linux depth allocation can break all redraws at the same window size

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

A temporary shortage of video memory can leave the window unable to repaint even after memory becomes available, until a
resize or renderer restart.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `wgpu-1/l4` at `vendor/gpui_renderer_wgpu/src/wgpu_renderer.rs:1619`.

wgpu-core 31.0.1 device/resource.rs:2198-99,2264-67,909-13 treats allocation OOM as nonfatal and returns
Texture::invalid with original dimensions (resource.rs:1896-1901, wgpu backend/wgpu_core.rs:2017).
wgpu_renderer.rs:1616-49 caches that texture and view unconditionally, checks only dimensions, and uses it each pass at
:1454,1487. wgpu_context.rs:39-52 records errors separately from device loss. Wayland window.rs:2087 recovers only on
loss. Unlike the former intermediate texture reset, :1161-65 clears only the atlas after repeated errors and resets the
counter. Trace a nonfatal failed allocation followed by same-size redraws. Invalidate depth_texture on recovery, or
cache only successful allocations and retry after failure. Search 2 impact clarification from window-1/l6 and
patches-1/l3. A rejected native draw at :1609-12 still reaches present and returns true at :1204-14. Wayland
window.rs:2111-21 then awaits a compositor callback. Even an explicit false on atlas reset can lead to another frame via
:978-1004. If another request arrives, vendor/gpui/src/window.rs:2378-99 runs callbacks before retry, so
crates/gui/farhelm-gui/src/prompt.rs:1243-44,1304 can mark actions shown without a successful draw. R-G9KB0 matters
because a persistent outage exceeds R-5NHH8's sub-second case and need not involve overlapping dialogs or simultaneous
cancel and submit (R-MJERP). Highest would need an established route to loss through a specific affected action.
Callback delivery on every failed submit and such a loss are not established. Check native submit success and tie
presentation tracking to successful drawing alongside cache recovery. Bridge capture at :309-10 shares the failed draw
but has its own success check gap at :2807-11 versus :2694-96, separately recorded by patches-1/l3.

Suggested bucket: high, rare persistent loss of the desktop display

Confidence: confirmed by source only

Possible cover: window-1/l6 and patches-1/l3 as above, neither covers depth cache recovery

Proposed drop: none
