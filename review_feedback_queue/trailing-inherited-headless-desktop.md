# An inherited GPUI_HEADLESS value lets the Linux desktop start without a visible window

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

With GPUI_HEADLESS present, even empty or set to 0, a launch in a Wayland session can appear to do nothing while the
desktop app stays running.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `linux-1/l1` at `vendor/gpui_platform_linux/src/linux.rs:41`.

crates/farhelm-desktop/src/lib.rs:191,368-374 accepts nonempty WAYLAND_DISPLAY.
crates/gui/farhelm-gui/src/bootstrap.rs:466 uses gpui_platform 0.3.0 src/gpui_platform.rs:16-17,62-73
current_platform(false). vendor/gpui_platform_linux/src/linux.rs:41-44 now forces HEADLESS on presence of GPUI_HEADLESS
(previously ZED_HEADLESS). src/linux/display_connection.rs:24-38 in that crate cannot choose Wayland in that mode.
src/linux/platform.rs:358-389 permits this, and :2180-2191 documents successful headless window creation. Check the
selector against the refusal test at crates/farhelm-desktop/src/lib.rs:2083-2095, which misses this case.
vendor/gpui_platform_linux/src/linux/headless.rs:11-12,37-42 confirms these windows do not draw. Use
gpui_platform::linux(gpui::WindowingModes::WAYLAND) (gpui_platform 0.3.0 src/gpui_platform.rs:33-34) on Linux or refuse
the override before starting services. Source analysis only.

Suggested bucket: high, rare complete loss of visible UI for affected launches.

Confidence: confirmed for headless selection, continued operation depends on later startup succeeding.

Possible cover: R-76AVN, R-EF0DR, R-XQ4XS. No exemption found. Routing gap: vendor/CONTRACT.md:4 pins only R-G9KB0 from
helm-connection. Add R-76AVN because backend selection directly determines whether the promised window opens. R-XQ4XS at
CONTRACT/desktop-chrome-and-ui.md:230 points to it but covers launches without Wayland.

Proposed drop: none
