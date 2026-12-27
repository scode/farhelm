# On Wayland, dispatch delay can turn a physical double-click into two separate tab closes

Reviewed commit: cecc980991be4f5e1a4c08fe4f002985bd02caf5

## TLDR

A second click made within the double-click interval can close a second shell or answer the question that just appeared
if the event loop processes it late.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `keys-1/l15` at `vendor/gpui_platform_linux/src/linux/wayland/client.rs:2627`.

Commit `cecc980991be4f5e1a4c08fe4f002985bd02caf5` and a2656b25c9ecf45856220cc2454b5a23ed685d5a rely on a pre-existing
timing calculation.

Cargo.toml:268 selects Wayland. vendor/gpui_platform_linux/src/linux/wayland/client.rs:2584-2589 ignores the Button
time, :2627-2655 measures elapsed time between processing presses instead. linux/platform.rs:51 sets 400 ms. With the
replacement already shown at the same coordinates, two presses 399 ms apart with 2 ms more dispatch latency on the
second get count 1 twice. Under crates/gui/farhelm-gui/src, components/button.rs:1461-1474 admits both,
terminal/set.rs:2073-2076 can close both with Skip enabled, and prompt.rs:1134 has the same dependency.
terminal/set/tests.rs:3987-3996 assumes an already counted second press. Compare consecutive platform timestamps with
wrapping subtraction instead of dispatch time.

Suggested bucket: highest, extra shell and process loss.

Confidence: confirmed conditional source calculation, no runtime timing observations. Assumes the physical gesture
within GPUI's own interval is what the product promises.

Possible cover: R-Z8SP5 and R-45WFZ do not specify event-loop time. No qualifying accepted exception found.

Proposed drop: none Validation: Cargo.lock:8245-8246 selects wayland-client 0.31.15. Its wayland.xml:2244-2263 specifies
an unsigned millisecond time on wl_pointer.button. vendor/gpui_platform_linux/src/linux/wayland/window.rs:1612-1623
delivers the count unchanged. macOS uses native clickCount at vendor/gpui_platform_macos/src/events.rs:179. This is a
Linux-only timing dependency on the reviewed path.
