# Home and End work in some menus and not in others

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A keyboard user has learned that End jumps to Delete at the bottom of a session's menu. In a host's menu, the Help menu
and the menu that gives a template its number key, End does nothing. The dropdowns in Settings ignore it too, and they
also ignore typing. To change the end of the quiet hours from 22:00 to 08:00, the user presses an arrow at least ten
times, where dropdowns elsewhere let them type 08.

## Details

Suggested bucket: `other`. The arrow keys work everywhere. Confirmed from source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The shared keyboard handling for menus covers only Up and Down (`components/menu_keys.rs`), and each menu has to add
Home and End itself with `home_end_keys`. A session's menus, the sort menu, the marked-sessions menu, the Restart menu
and submenus do. These do not: the host menu (`hosts/menu.rs:316-321`), the Help menu (`help_menu.rs:396`), the template
shortcut menu (`templates/dialog.rs`, `KeyMenu`), the small update menu (`update_readout/view.rs:597`) and every
dropdown (`components/select.rs`).

Dropdowns with long lists are the hours in the notification settings (`settings/ntfy.rs:1112`), recipes, hosts and
custom agents. For those, typing the first letters matters more than Home and End.

Possible cover: the module docs of `components/select.rs:58` say "Typing a letter to jump to an option is not built", in
a list of differences that were decided or accepted when the interface was moved to its current toolkit. That is a code
comment, no rule says it, and it does not mention Home and End. R-TB8SP (`CONTRACT/session-view.md`) counts "arrows and
Home/End move between choices" among the app's shared keyboard rules.

Verify by searching for the users of `home_end_keys`. Fix: handle Home and End once in the shared menu context, so that
no menu can forget them, and add jumping by typed letters to the dropdown.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
