# No key moves focus out of a terminal to the rest of the window

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Opening a session puts the keyboard in its terminal. From then on Tab, Shift+Tab, Option+Tab and Escape all go to the
program in the terminal, as a terminal needs. But no other key leads out. Someone who works without a mouse can switch
sessions with the quick switcher, which puts them into the next terminal, but cannot reach the session list, its
filters, the host icons, Stop or Restart in the session's top row, the hints above the terminal, Hosts or Settings. The
page about keyboard shortcuts says that Option+Tab moves to the next control and does not mention this exception.

## Details

Suggested bucket: `high`. It cuts people who cannot use a mouse off from large parts of the window while they are in a
terminal, which is where Farhelm puts them by default. The reviewers said `other` or `high`. Confirmed from source for
the keys and shortcuts. Not checked: whether the operating system's own navigation (Full Keyboard Access or VoiceOver on
a Mac) can get out.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The terminal's key table hands Tab, Shift+Tab, Alt+Tab, Alt+Shift+Tab and Escape to the program (`actions.rs:1411-1430`,
with the default bindings switched off there at `:582-594`). The app shortcuts that work in a terminal (`:1298-1356`)
open the switcher, the templates, New session, tabs, Rename and Delete. None focuses the sidebar, the session's top row,
Hosts or Settings.

Closing the switcher or another dialog returns focus to the terminal. The Mac menu bar has no Settings or Hosts item
(`desktop/menu.rs:43-70`). A direct agent's view is not affected, since Tab moves on from there.

Consequences that reviewers met separately, all with this cause: the filters and sort order, the bell and Trash, Stop
and Restart in the session's top row, Reconnect, the buttons of the trust and conversation hints (Settings, Don't show
again, ×), Hosts and Settings.

Possible cover: R-Y35VV (`CONTRACT/keyboard-focus.md`) gives a focused terminal its keys and does not mention a way out.
R-HHRNV says "Keyboard-only users reach buttons with the system's Keyboard navigation setting or Option-Tab", which does
not hold from a terminal. The known gap in R-54J4H is about waiting items only.

Verify by reading the key table, or by focusing a terminal and trying to reach a filter without a mouse. Fix: one app
shortcut that works in a terminal and moves focus to the session's top row or the sidebar, listed in the Keyboard
shortcuts dialog, and on a Mac a Settings menu item with Cmd+, as well. The documentation page then needs the exception
and the new key.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
