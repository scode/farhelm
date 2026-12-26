# The keyboard's Menu key does not open a menu

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Many PC keyboards have a Menu key that opens the menu of the selected thing. A Linux user moves to a session in the list
and presses it. Nothing happens. They open Keyboard shortcuts to look for another key, and Shift+F10, the one that
works, is not there. For a session there is a button with the same menu. For a host's icon they have to find the
shortcut on the documentation website.

## Details

Suggested bucket: `other`. There is another way for sessions and groups. Confirmed from source that only Shift+F10 is
accepted. Unverified: that every Linux desktop delivers the Menu key under the name `menu`, which follows from the
platform code and was not observed.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

One function decides whether a key opens the context menu, and it accepts `f10` with Shift only
(`components/menu_keys.rs:78-86`). Session rows (`session_list/row.rs:567`), group headings
(`session_list/groups.rs:357`) and host icons (`session_list/host_rail.rs:873`) all use it. On Linux, keys without a
special name reach the app under their lower-case system name (`vendor/gpui_platform_linux/src/linux/platform.rs:1575`).

Possible cover: R-0SXN6 specifies Shift+F10 and does not mention the Menu key. R-8SP9C leaves out of the shortcuts
dialog the keys that work only inside other dialogs, and this one works in the main window.

Verify by logging the key on a Linux desktop. Fix: accept `menu` without modifiers in that function as well, and add a
row for the context menu to Keyboard shortcuts.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
