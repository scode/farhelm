# Two extra portal waits widen the startup interval in which Wayland can miss a system theme change

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

With System appearance, a desktop theme change during launch can leave Farhelm using the previous theme until the next
change or restart.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `linux-1/f1` at `vendor/gpui_platform_linux/src/linux/xdg_desktop_portal.rs:78`.

vendor/gpui_platform_linux/src/linux/xdg_desktop_portal.rs:51-55 reads the initial scheme. New scale read :78-85 and
subscription :130-146 both await before the color subscription :148-156. The existing race is widened, not newly
created. A scheme change during the added waits has neither a listener nor a corrective read. ashpd 0.13.13
src/desktop/settings.rs:391-404 subscribes to future SettingChanged signals without replay.
vendor/gpui_platform_linux/src/linux/wayland/client.rs:1174 and crates/gui/farhelm-gui/src/theme.rs:753-767 rely on
these notifications. Inspect ordering with a scheme change after the snapshot but before subscription. Subscribe before
reading and reconcile queued updates, or refresh the snapshot once subscribed. Source analysis only.

Suggested bucket: other, narrow startup timing and cosmetic consequence.

Confidence: confirmed for missed signal when it falls in that interval.

Possible cover: R-0TGP5 and R-M5CSB require live System appearance.

Proposed drop: none
