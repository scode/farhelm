# The Open-Source Notices window cannot be scrolled from the keyboard

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Open-Source Notices opens a window holding about 16,600 lines, of which some 35 are visible. Someone who works without a
pointer can open it (from the Mac menu bar, or the ? menu on Linux) but cannot read past the first screen: Tab stops on
nothing in the text, and arrows, Page Down, Space, Home and End do nothing.

## Details

Bucket: `other`. An accessibility gap in a rarely used reading window; `farhelm-desktop --licenses` prints the same
text.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-R42A3 lists the known places the UI is behind these rules; this window is not among
them.

Location: `crates/gui/farhelm-gui/src/desktop/licenses.rs:243`.

`licenses.rs:243-284` (`content`) draws a bare `uniform_list("open-source-notices-lines", ...)` inside a div with only
an id, `Role::Region` and a label. Neither has a focus handle, tab stop, scroll handle or key/action listener.
NoticesView (`licenses.rs:206-238`) adds only `root::attach`, the decorations subscription and the press watcher; the
root's actions (`focus.rs:1020-1034`) are focus steps and Dismiss, with no scrolling. GPUI's `uniform_list` itself
scrolls on wheel events only. The page-scroll bindings (`actions.rs:1435-1441`) are bound in the terminal's context,
which this window never has.

Rules: `CONTRACT/keyboard-focus.md` R-W4PPP: 'Every scrollable region can be reached and scrolled by keyboard alone on
every platform the desktop app ships on (exceptions in detail; known gap: the session bell's list, R-R42A3)'. Its detail
lists only pop-up lists and menus, the pointer-only file hover, the terminal and the bell. R-A06TZ: 'A scrollable region
whose content holds nothing focusable gets its own tab stop with an accessible name.' `components/CONTRACT.md` R-KNSJK:
'A region with nothing focusable gets its named tab stop from the component layer's one scroll stop.' This region holds
nothing focusable, and R-NHE74 (the window's own rule) states no exception. No test of the window (`desktop/tests.rs`,
`the_notices_item_opens_one_window_and_brings_it_forward` and its neighbors) presses a key in it.

Verify: open the window, press Tab, Page Down, Down and End; the text does not move. Established from source, not run.

Fix: give the list a tracked UniformListScrollHandle and the component layer's scroll stop, focused when the window
opens, and add a test.

Confidence: confirmed from source.

Possible cover: R-R42A3 lists the known places the UI is behind these rules; this window is not among them.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. On a Mac, no key closes
this window either. Escape and Cmd+W, the usual keys for a secondary window, do nothing. The next key a person is likely
to try is Cmd+Q, which quits all of Farhelm.

From source: Escape is bound to an action whose root handler only dismisses an open layer
(`crates/gui/farhelm-gui/src/focus.rs:1143-1147`), and this window has none. Cmd+W is bound to deleting the selected
session (`crates/gui/farhelm-gui/src/actions.rs:182` and `:538`) and is handled only by the main view
(`crates/gui/farhelm-gui/src/main_view.rs:337`). The Mac menu bar has no close item
(`crates/gui/farhelm-gui/src/desktop/menu.rs:44-70`). R-W8J6F specifies the missing item. Its reason, that Cmd+W belongs
to the session, applies to the main window only.

The change that gives the list its scroll stop could also let Escape and Cmd+W close this window, with a test that
neither key reaches a session. This was read from source and not run.
