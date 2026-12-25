# Double-clicking the Mac title area ignores the system's double-click setting

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

macOS lets people choose what a double-click on a title bar does: zoom, minimize or nothing. A user who chose minimize,
or who chose nothing because they do it by accident, double-clicks the top of the Farhelm window and it zooms anyway,
unlike their other apps.

## Details

`act` (`crates/gui/farhelm-gui/src/desktop/title_band.rs:282`) calls `zoom_window` for a double-click on the band. The
module documentation (lines 25 to 28) says this is deliberate, because the old app did it and R-N25GD says the
double-click zooms. The toolkit already has `titlebar_double_click`, which reads the system setting
(`vendor/gpui_platform_macos/src/window.rs:2410`).

Fix: on macOS call `titlebar_double_click` for the band and reword R-N25GD. Keep the zoom for the title bar Farhelm
draws on Linux.

Suggested bucket: `other`. It affects only people who changed the setting, and another double-click undoes the zoom.
Confidence: confirmed from source; not observed running.

Possible cover: R-N25GD (`CONTRACT/desktop-chrome-and-ui.md`) says "double-clicking there zooms it" and also that the
band "behaves like a classic title bar". It does not mention the setting. If the fixed zoom is wanted, the rule should
say so.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
