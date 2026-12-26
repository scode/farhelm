# The Mac menu bar has no Settings item and Cmd+, does nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Mac apps open their settings with Cmd+, or from the app menu. A new Farhelm user who wants to change the appearance or
turn off a sound presses Cmd+, and nothing happens. The Farhelm menu offers full screen, hide, zoom, minimize, notices
and quit, but no Settings, no About and no Check for Updates, and the menu bar has no Help menu. They have to find the
gear and the ? at the bottom of the navigation rail, which carry no words while the rail is collapsed. There is no
keyboard shortcut for Settings at all.

## Details

`menus` (`crates/gui/farhelm-gui/src/desktop/menu.rs:43`) returns the complete menu bar: one app menu and Edit. The GUI
source has no binding for Cmd+, and `crates/gui/farhelm-gui/src/actions.rs` declares no action that opens Settings; the
only related one searches inside the open dialog. The Keyboard shortcuts dialog
(`crates/gui/farhelm-gui/src/shortcuts.rs:194`) therefore lists none. The module documentation says the arrangement was
ported from the old app, and `the_mac_menu_is_the_old_apps_with_no_close_window`
(`crates/gui/farhelm-gui/src/desktop/tests.rs`) pins it.

Fix: an app-wide action that opens Settings, bound to Cmd+, on the Mac, with a "Settings…" item in the app menu and a
row in Keyboard shortcuts. Consider About, "Check for Updates…" while the updater runs, and a Help menu that reuses the
commands of the ? menu.

Suggested bucket: `other`, because the gear is always on screen. Confidence: confirmed from source; not observed
running.

Possible cover: R-W8J6F and R-NHE74 (`CONTRACT/desktop-chrome-and-ui.md`) govern the missing Close Window item and the
notices item. Neither mentions Settings, updates or help.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
