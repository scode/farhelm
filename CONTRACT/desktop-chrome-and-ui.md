+++
kind = "area"
scope = "Window chrome and GUI conventions: macOS title band, window geometry, second launch, Wayland requirement, global shortcuts and dialog, quick switcher, Emacs keys, notices window, hover-help placement and timing, mark colors meaning, sidebar width, appearance"
+++

# Desktop window chrome and GUI conventions

The desktop app's window and the conventions every surface in it follows: what the two platforms share, the window's
geometry and the macOS title band, the app-wide shortcuts with the quick switcher and the Keyboard shortcuts dialog,
text-field keys, appearance and sidebar width, and where and when hover help appears. Keyboard focus is in the
keyboard-focus part; the session list's own rows and filters are in the session-list part.

## Summary

**Platforms and launch**

- R-VZAZZ: The desktop app has the same core capabilities on macOS and Linux (list in detail; voice-dictated prompts are
  macOS-only in v1).
- R-KGYTX: A second Linux app launch that reaches the open app on the same state directory raises its window and exits;
  one that cannot reach it refuses at the app lock.
- R-XQ4XS: Without a Wayland session (X11-only included) the Linux desktop app prints a stderr line and exits 1 before
  starting anything, unless the app is already open, which it brings forward.

**Window geometry**

- R-PQG7D: The desktop app restores its last ordinary window rectangle when it fits, on macOS on the display the window
  was last on while that is connected. When only the display or position is unusable it centers the saved size if that
  fits, and otherwise uses a safe centered size (Wayland: R-4DY53). A window closed maximized reopens maximized either
  way, unless the saved record is unusable.
- R-81K6B: On macOS a maximized window first appears zoomed, and Zoom returns it to the ordinary frame behind it: the
  remembered rectangle, the centered saved size when only the display or position was unusable, or the safe size when
  the size no longer fits (R-PQG7D).
- R-4DY53: On Wayland Farhelm keeps a usable saved size and the maximized state but leaves placement to the compositor.
- R-63YFC: Native fullscreen is not persisted across launches.
- R-A373P: The desktop window cannot be made smaller than 720 by 560 logical pixels.

**The macOS title band**

- R-TWR1P: On macOS the native title bar merges with the app header: traffic lights sit in the sidebar's top row beside
  the version readout, with no visible app-title strip.
- R-SJJ3S: The merged terminal-tabs-and-session-actions row continues the app surface to the top edge, aligned with the
  sidebar's app bar at 48px high.
- R-N25GD: On macOS the two top rows form a full-width title band: dragging its empty background moves the window and
  double-clicking follows macOS's title-bar double-click setting (background defined in detail).
- R-ZF97Y: On Linux the app's own rows keep their existing appearance and gain no title-band drag or zoom behavior; the
  title bar the window may draw above them is R-8DCBW's.
- R-8DCBW: On Linux, where the compositor draws no title bar, the main window and the notices window draw one of their
  own, except in fullscreen: the title, Minimize, Maximize or Restore, and Close, with dragging and double-clicking on
  its background, and without a click or drag taking keyboard focus. These pointer actions still work during dialogs and
  do not dismiss them.
- R-M3ANW: In narrow macOS windows the app-level row stays fixed above both scrolling panes so horizontal scrolling
  cannot move controls under the native window buttons.
- R-7V291: Startup and authentication error screens keep their content clear of the native window controls.

**App menu and notices**

- R-W8J6F: The Mac app's Window menu has no Close Window item. The main window's close button and Cmd+Q still close the
  app. These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.
- R-019J8: In the Mac main window, Settings… in the application menu and Command+comma open Settings as the gear does
  (R-7GS15, R-JAXZF). Neither opens it behind another dialog or menu. The shortcut ignores repeats and composition and
  yields to capture and dictation cancellation.
- R-NHE74: The Mac app menu has an Open-Source Notices item opening one plain scrolling read-only window of the bundled
  code and font notices and those of the OpenCode, OMP and Muse marks; choosing it again brings that window forward.
  With Open-Source Notices active, Escape on Mac and Linux and Cmd+W on Mac close only that window. The main window's
  tabs and sessions stay open.
- R-6SWP4: On Linux, which has no menu bar, the in-window `?` menu offers Open-Source Notices, opening the same window;
  `farhelm-desktop --licenses` prints the same text. If the reader closes the pipe, `farhelm-desktop --licenses` exits
  successfully without a diagnostic. Other output errors are reported and fail the command.

**Appearance**

- R-0TGP5: **Appearance** offers **System** (default), **Dark** and **Light** as one keyboard radio group; System
  follows each device's appearance live.
- R-4CR8M: The appearance choice is a helm preference shared by every client, and a change applies live in the open
  window.
- R-M5CSB: The resolved palette applies before application content appears and changes live; the terminal keeps its dark
  colors in both palettes.

**Sidebar width**

- R-VJJZA: The sidebar resizes by dragging its right edge between 296px and 656px (default 396px), leaving the session
  column 240-600px (default 340px) beside the 56px rail.
- R-CG77E: Double-clicking the sidebar edge resets the width. Left and Right on the focused separator step by 10px from
  the narrowed width (R-3WZ1J). Right at the limit preserves a wider saved width.
- R-HMEQP: The sidebar width is a helm preference shared by every client. Each double-click and step writes it, as does
  a drag that ends at a different divider value. A drag or step at a narrow window's limit leaves a wider preference
  alone (R-3WZ1J).
- R-3WZ1J: The sidebar narrows temporarily to leave the main pane its 320px floor and 2px of clearance, down to a 296px
  sidebar. The saved width returns when there is room. Divider drags and steps start at the narrowed width and stop at
  the window's limit, both measured with the rail collapsed (R-629FX). A window too narrow for both minima scrolls
  horizontally.
- R-WDYX3: Expanding the rail adds 164px to the sidebar from the main pane, keeping the session column, but never below
  the main pane's floor; collapsing returns it.
- R-629FX: The stored resize width and its range keep their meaning independent of rail expansion.

**Session list header**

- R-KC5PG: The Templates control sits beside New in the session list header.

**Session shortcuts**

- R-VM3S6: Cmd+N in the Mac desktop app opens New with the same prefill, even from a focused terminal, unless a modal is
  open or New is unavailable. Outside a modal, show the wait reason for about four seconds unless progress or wake is
  showing. These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.
- R-8CDKF: New's hover text names the Cmd+N shortcut in the Mac desktop app only; the Linux app has no New shortcut.
  While unavailable, New gives the wait reason instead.
- R-X3S14: Cmd+W (Mac) or Ctrl+Shift+Backspace (Linux) invokes the open session's header Delete with its usual
  confirmation (and always asking right after a shown shell tab went, on Mac); on Mac with a shell tab shown it closes
  that tab; with no session open it does nothing. These key actions apply only to presses and repeats that dictation has
  not consumed under R-6VHWT.
- R-QZBPF: The Linux Delete chord leaves text editors other than the terminal alone, and a visible modal keeps keyboard
  ownership.
- R-JV4T2: Cmd+L (Mac) or Ctrl+Shift+L (Linux) opens Rename for the open session, even if its row is filtered out;
  closing that dialog returns focus to the terminal (an explicit exception to R-DK175). These key actions apply only to
  presses and repeats that dictation has not consumed under R-6VHWT.
- R-SSWX3: The Delete and Rename session shortcuts work from terminal focus without sending their chord to the program,
  and ignore key repeat and composition. These key actions apply only to presses and repeats that dictation has not
  consumed under R-6VHWT.
- R-MMHRX: The open session's row menu shows a key chip on Rename, and on Delete when the menu and header Delete confirm
  the same way; the header Delete tooltip names its shortcut.

**Text-field keys**

- R-RSZ8T: On macOS and Linux, text fields support Emacs-style Ctrl keys (F/B, N/P, A/E, D/H, K; list in detail); a
  focused terminal sends them to its program, and a directly integrated agent's prompt editor is a text field. These key
  actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.
- R-SM9VF: Linux text fields have no Select All shortcut, because Ctrl+A moves to the start of the line (accepted).

**The quick switcher**

- R-WTM2M: Cmd+K (Mac) or Ctrl+Shift+K (Linux) opens the quick switcher, even from a terminal or during a pending
  launch; not while another modal is open or before preferences load. These key actions apply only to presses and
  repeats that dictation has not consumed under R-6VHWT.
- R-Z5PDW: The quick switcher splits text on whitespace and searches all hosts regardless of the sidebar's host
  selector. Every word must match the title, host name or folder as a case-insensitive subsequence. A word containing
  `:` can also match `host:folder` (R-6HPXC).
- R-6HPXC: The quick switcher puts titles matching all words first, then some, then none. Within each group the worst
  word sets the tier (word start, unbroken, scattered). Use the title's tier whenever it matches that word, otherwise
  the best other match. For ties in the first group prefer the whole query unbroken in the title. Break remaining ties
  by most recent activity. A folder shown with `~` matches as shown. Its full path also counts when the word or its part
  after the first `:` starts with `/`.
- R-SXMET: Every quick switcher match is reachable by scrolling; if the helm's listing cap cut the snapshot, the
  switcher says only the most recently active sessions were searched.
- R-KBCWJ: Quick switcher rows show the harness mark, title and host:path (home abbreviated, long paths cut at the
  start), with the host's chosen mark, status glyph and activity age on the right. Hover help names the agent, host,
  full directory, status details and last activity time.
- R-5Z8ZW: For each typed word, matching characters in the values a row shows are marked at the first word-start
  occurrence, else the first unbroken one, else the leftmost scattered characters.
- R-4F4BY: Arrow keys choose and Enter opens the selected session even during a pending session action. The first match
  starts selected. If the highlighted session disappears, nothing is selected until an arrow key, a query edit or a row
  click. A held Enter picks nothing here or in the template list.
- R-N0X7F: Opening a session hidden by the host choice or status filter resets both to All once the open is accepted; a
  refused pick or a visible pick leaves them.
- R-WEFH2: Picking a session that the helm's pushed listing proves gone opens nothing: the quick switcher stays open,
  says "That session is no longer available" and drops the row (accepted gap in detail).
- R-3Q5QY: Escape, Close (×) or a click on the backdrop closes the quick switcher and restores the previous focus.
  Title-bar input leaves the switcher open.
- R-ZRXNE: The empty quick switcher field shows search and naming examples, and the navigation keys stay visible below
  the results.
- R-WWYEG: A loading quick switcher says loading (not no matches) and Enter picks nothing until a reply arrives; a
  failed read says so. When a complete listing has no sessions, or there are no templates, it says there are none yet.
  An empty template catalog also offers **Open Templates**, which Enter in the search field never presses.
- R-S1SXV: With text typed, a pinned "New session named X" row follows the matches. It starts selected for a search with
  no matches, except while loading. Losing the selected session never selects New (R-4F4BY).
- R-NS099: Picking "New session named X" opens New with that name, the default launch target and directory, and
  remembered permission defaults; while New is unavailable, this row and the switcher's template and Quick launch rows
  are too, and Enter on one keeps the switcher open with the reason (R-SETXJ).
- R-3MAZA: A leading `tl:` (case-insensitive) replaces sessions and the New row with matching templates via the
  launcher's template search; `tl:` alone lists all, and a template changed elsewhere never moves the choice to another
  one (R-WN9TW).
- R-5Q8F9: Picking a template in the switcher opens New immediately on its default prefill and applies the template once
  the launcher's catalog finishes loading, without using the switcher query as the session name; until then Launch is
  refused with a reason, and an edit drops the template and says so (R-4VP47); a waiting New form comes back instead
  (R-G2CDR).
- R-C13SA: Neither a name pick nor a template pick in the quick switcher launches a session; Launch remains the user's
  action.
- R-DMFYA: With no query, a final "Quick launch: <template>" row uses the direct quick-launch path (or opens Templates
  to mark one). The first recent session starts selected if present. Losing the selection never selects Quick launch
  (R-4F4BY).
- R-08XQZ: After a failed session read, the switcher's New row and template search remain usable.

**The Keyboard shortcuts dialog**

- R-NV6YA: Cmd+/ (Mac) or Ctrl+Shift+/ (Linux) opens Keyboard shortcuts, even from a terminal (never reaching its
  program); not while another modal is open or before preferences load; physical Slash, no extra modifiers, no repeats,
  and composition blocks it (one Linux exception in detail). These key actions apply only to presses and repeats that
  dictation has not consumed under R-6VHWT.
- R-XAED1: Keyboard shortcuts is also available from the ? menu, whose item shows its shortcut.
- R-8SP9C: Keyboard shortcuts lists every app-wide shortcut, M on a focused session open button, paste via file upload,
  the quick-launch sequence keys and (on macOS) the configured voice-dictation trigger in Sessions, Launching and
  Terminal groups (omissions in detail).
- R-YHJA3: In the Keyboard shortcuts dialog, New appears only in the Mac desktop app.
- R-1W0T8: Each shortcut is shown only in the form this client handles, including shortcuts that follow the operating
  system, those that use Command only on Mac and the macOS-only configurable voice-dictation trigger (list in detail).
- R-36F9B: The dialog names the current ⚡ template (or says none) and lists assigned number keys, refreshing them once
  per opening; a failed read keeps cached names.
- R-N66ZJ: Escape, Close or a click on the backdrop closes Keyboard shortcuts and restores the opener's focus (such as
  the terminal or ? button). Title-bar input leaves Keyboard shortcuts open.
- R-E5T6H: The documentation's Keyboard shortcuts page lists both platform forms of each shortcut.

**Hover help: timing and coverage**

- R-7WYCK: Hover text appears about 300 ms after the pointer rests or focus arrives, and at once when moving to another
  control while one shows or when an unavailable control is clicked (exceptions in detail).
- R-4J7VJ: Every clickable control and meaningful icon has hover text saying what it is or does, except row-menu items
  that show a description line.
- R-DQXPF: Hovering a live status dot, agent mark or permission mark explains it; a clickable dot also names its mark
  read or unread action.
- R-01W00: Mark hover text uses the same status and permission meaning the row exposes to assistive technology.

**Hover help placement**

- R-2PSBB: Ordinary hover help sits above the control when there is room; the desktop placements of this group keep
  neighboring choices visible.
- R-04M12: Menu, dropdown, notification-list, downloads-list and tunnel-list help shows just outside the panel (right,
  else left) with a notch; else above or below.
- R-TNW54: An open submenu takes priority over its trigger's help.
- R-WN3S5: Help for group headers, attention rows, host rows and Show all links is placed at the sidebar's right edge;
  without room there, or where it would cover an open menu, anchored question or pop-up panel, it moves above or below,
  and stays hidden only while that would cover an open one too.
- R-PFT7C: Help for rail avatars and rail footer controls uses the rail's own right edge, tracking it as the rail
  expands and collapses.
- R-8NA14: This edge-placed help has a notch to the target and a thin ring on the control; status marks get the notch
  only.
- R-SNKGA: An open panel keeps its space beside the rail; help does not cover it.
- R-RKT1Z: Help prefers below for top-row controls, banners, version readout, title bar, dialog footers, question and
  approval answers and status actions (list in detail).
- R-NPQ44: Launcher lists, quick switcher, Templates, Trash, queued approvals and Settings lists show help just right of
  the list, with notch and ring (list in detail).
- R-G530C: Help follows the pointer's height along tall controls.
- R-E70HJ: Help appears right of the sidebar divider, left of the history scrollbar in a terminal or a direct agent's
  chat, and on the roomier side of an approval's scroll box.
- R-QTZK0: Keyboard focus places the help card at the middle of the visible control.
- R-XJFST: Form controls, a dialog's close button and small marks outside lists use ordinary placement: above first,
  below when needed.

**Button styling**

- R-SWD0C: Button tiers: Templates secondary for routine and primary for popup affirmatives; rail native selected
  buttons; creation filled primary; destructive danger.

## Rules

### R-VZAZZ: One set of capabilities

The shared capabilities are the terminal, attachments, lifecycle operations, host registration, and launch-template
management in the helm-owned catalog. Voice-dictated prompts are macOS-only in v1. On Linux the app omits the microphone
picker from the session details bar. It cannot distinguish left from right modifier keys, so it does not recognize Right
Option (the default) or any other lone modifier as a dictation shortcut. The app explains that dictation requires macOS
(R-EF0DR) only when the user presses a configured function key or chord in an eligible session.

enforced_by: review

### R-KGYTX: A second Linux launch

A second launch of the Linux desktop app that reaches the app already open on the same state directory brings that app's
window forward and exits without starting anything. A second launch that cannot reach it (the open app is still
starting, already quitting, or not listening) refuses at the app lock.

enforced_by:
test:crates/farhelm-desktop/src/second_launch.rs::a_second_launch_hands_over_only_to_a_live_app_and_carries_its_token,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::each_second_launch_activates_the_main_window_with_its_token,
test:crates/farhelm-desktop/src/lib.rs::the_launch_lock_refuses_beside_an_open_app_and_waits_out_a_brief_holder

### R-XQ4XS: Linux needs Wayland

Beyond R-76AVN (the Linux desktop app is a Wayland app): launched without a Wayland session, an X11-only session
included, the app prints a line to stderr saying so and exits 1 before starting anything. If the app is already open,
such a launch brings it forward like any second launch (R-KGYTX).

enforced_by: test:crates/farhelm-desktop/src/lib.rs::a_linux_launch_without_wayland_refuses_with_a_clear_line, review

### R-PQG7D: Restoring the window

The app remembers its last ordinary window rectangle and whether it was maximized when it closed, and on macOS the
display it was on. On the next launch on macOS it opens on that display if it is connected, and otherwise on the primary
display (a display macOS cannot identify is R-19MF7's gap). It restores the exact rectangle when the remembered display
is connected, or the record names none, and the rectangle fits there. If the display is gone or the position no longer
fits, it keeps the saved size, centered, when that size fits the display it opens on. Otherwise it uses a safe size
centered on that display.

A window that was maximized when it closed reopens maximized in every one of these cases, with that rectangle, the
centered saved size or the safe size behind it for when the user restores the window. If the app can't use the saved
record at all, the window opens at the safe size and not maximized.

Why that is accepted on a smaller display: it does no harm, and one click changes it.

enforced_by:
test:crates/farhelm-desktop/src/window_state.rs::the_placement_restores_a_fitting_frame_and_falls_back_otherwise,
test:crates/farhelm-desktop/src/window_state.rs::removed_monitor_uses_bounded_primary_fallback,
test:crates/farhelm-desktop/src/window_state.rs::sliver_and_oversize_are_rejected

### R-81K6B: A maximized window on macOS

enforced_by:
test:crates/farhelm-desktop/src/window_state.rs::a_window_restored_maximized_is_followed_only_once_it_is_maximized,
review

### R-4DY53: Wayland placement

Why: Wayland does not expose reliable global window positions.

enforced_by: test:crates/farhelm-desktop/src/window_state.rs::wayland_centers_size_without_saved_position,
test:crates/farhelm-desktop/src/window_state.rs::without_positions_only_the_size_is_kept_and_the_placement_centers_it

### R-63YFC: Fullscreen is not remembered

enforced_by:
test:crates/farhelm-desktop/src/window_state.rs::maximize_keeps_the_ordinary_frame_and_fullscreen_is_not_saved

### R-A373P: The minimum window size

Why: it is the smallest size at which the session sidebar at its default width and the main pane still fit side by side.

enforced_by:
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::the_linux_minimum_keeps_the_apps_content_at_its_size,
review

### R-TWR1P: The macOS title bar

enforced_by:
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_band_rows_are_48_high_at_the_top_and_the_app_bar_keeps_the_lights_clear,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_window_options_give_the_band_the_title_bar_only_on_macos

### R-SJJ3S: The merged session row

enforced_by:
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_band_rows_are_48_high_at_the_top_and_the_app_bar_keeps_the_lights_clear

### R-N25GD: The title band

Together the sidebar's app bar and the merged session row form the window's title band, which spans the whole width of
the window and behaves like a classic title bar: pressing anywhere on its empty background and moving drags the window;
double-clicking there follows macOS's title-bar double-click setting (zoom, fill, minimize, or do nothing). A single
click without movement never acts.

Empty background is everything in the band except its controls (buttons, tabs, the version readout, the sidebar's resize
edge) and its text. The wordmark counts as background, like a title, and so do the gaps between and around controls and
the band's top and bottom edges. With no session open, the main pane's half of the band is empty background too. Every
such press drags, whatever input device made it. Controls, text in the band, and the terminal keep their own
interactions.

enforced_by:
test:crates/gui/farhelm-gui/src/desktop/tests.rs::presses_on_empty_band_background_drag_and_controls_and_text_keep_theirs,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::a_click_without_movement_starts_nothing_and_still_pairs_for_a_zoom,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::a_double_click_zooms_only_when_both_presses_were_on_the_same_rows_background,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_real_rows_drag_from_their_background_and_leave_their_controls_and_text_alone,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::with_no_session_open_the_empty_panes_strip_drags, review

### R-ZF97Y: The Linux layout

enforced_by:
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_window_options_give_the_band_the_title_bar_only_on_macos, review

### R-8DCBW: The title bar Farhelm draws on Linux

The bar shows on Linux while the compositor leaves the window decorations to the app (GNOME does; KDE draws its own) and
the window isn't fullscreen. It sits above the app's own rows, which R-ZF97Y covers.

It holds the window's title and three buttons: Minimize, Maximize (Restore while the window is maximized) and Close.
Close closes the bar's own window. Dragging the bar's background or title moves the window, and double-clicking there
maximizes or restores it.

A click on a button and a drag leave keyboard focus where it was. Tab reaches the buttons outside a focus trap. While a
dialog is open, the bar still takes pointer input without dismissing the dialog or taking focus out of it. Close still
closes its own window.

Why: without it, the window could not be moved, maximized or closed with the pointer there.

enforced_by:
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::the_bar_shows_only_on_linux_without_the_compositors_decorations,
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::the_bar_holds_the_title_and_three_named_buttons,
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::a_maximized_windows_bar_offers_restore,
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::the_bars_buttons_minimize_maximize_and_close_their_window,
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::the_bars_background_drags_and_zooms_and_leaves_focus_alone,
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::a_click_on_the_bars_buttons_leaves_focus_where_it_was,
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::title_bar_input_leaves_the_switcher_and_shortcuts_open,
review

### R-M3ANW: Narrow macOS windows

enforced_by: test:crates/gui/farhelm-gui/src/desktop/tests.rs::in_a_narrow_window_the_app_bar_runs_above_both_panes

### R-7V291: Error screens and the traffic lights

enforced_by:
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_connection_screens_strip_keeps_the_lights_clear_and_drags, review

### R-W8J6F: No Close Window item

These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

In the main window Cmd+W stays with the session (R-X3S14). In Open-Source Notices it closes that window (R-NHE74).

enforced_by: test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_mac_menu_is_the_old_apps_with_no_close_window,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::closing_the_main_window_quits_and_closing_another_does_not

### R-019J8: Opening Settings on Mac

enforced_by: test:crates/gui/farhelm-gui/src/desktop/tests.rs::settings_menu_and_key_restore_page_focus,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::every_chord_the_table_shows_runs_the_action_its_row_names, review

### R-NHE74: The Open-Source Notices window

The window holds the notices of the open-source code and fonts the app includes, and the MIT notices of the OpenCode,
OMP and Muse marks: the same notices the command line shows, with the license of the fonts the app embeds. Choosing the
item again brings that window forward rather than opening a second one, and closing it leaves the app running. With
Open-Source Notices active, Escape on Mac and Linux and Cmd+W on Mac close only that window. The main window's tabs and
sessions stay open.

enforced_by: test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_notices_item_opens_one_window_and_brings_it_forward,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_notices_close_keys_stay_in_the_active_window,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_notices_window_is_titled_and_fits_its_column,
test:crates/farhelm-desktop/src/lib.rs::the_desktop_binary_carries_the_dependency_notices,
test:crates/farhelm-desktop/src/lib.rs::licenses_carry_the_agent_marks_notices

### R-6SWP4: Open-Source Notices on Linux

The `?` menu's Open-Source Notices item dispatches the same action as the Mac app menu's item, so it opens R-NHE74's
window. `farhelm-desktop --licenses` stays a second way to read the notices: it prints the text that window shows. If
the reader closes the pipe, `farhelm-desktop --licenses` exits successfully without a diagnostic. Other output errors
are reported and fail the command.

enforced_by:
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::open_source_notices_dispatches_the_app_menus_action_on_linux,
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::the_items_keep_specs_order_with_the_update_check_and_the_linux_notices_last,
test:crates/farhelm-desktop/src/main.rs::prints_the_complete_notices,
test:crates/farhelm-desktop/src/main.rs::a_closed_pipe_ends_output_successfully,
test:crates/farhelm-desktop/src/main.rs::other_output_errors_keep_the_cause, review

### R-0TGP5: The appearance choice

The three illustrated choices share one keyboard radio group, and System's preview shows both palettes. System follows
each device's current appearance, including changes while Farhelm stays open; an explicit choice overrides it.

enforced_by: test:crates/gui/farhelm-gui/src/theme.rs::explicit_choices_win_and_system_follows_the_os,
test:crates/gui/farhelm-gui/src/settings/tests.rs::an_appearance_choice_saves_only_its_preference_field, review

### R-4CR8M: Appearance is a helm preference

The choice is not a per-device one: every client of the helm shares it.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::an_appearance_choice_saves_only_its_preference_field,
test:crates/farhelm-helm/src/preferences.rs::former_device_settings_are_sparse_validated_preferences

### R-M5CSB: Applying the palette

enforced_by: test:crates/gui/farhelm-gui/src/theme.rs::the_palette_follows_choice_and_system,
test:crates/gui/farhelm-gui/src/theme.rs::reading_the_palette_before_the_bootstrap_fails_a_debug_build, review

### R-VJJZA: Resizing the sidebar

enforced_by:
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_drag_follows_every_move_writes_once_and_clamps_at_both_ends, review

### R-CG77E: Resetting and stepping the width

enforced_by: test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_double_click_resets_to_the_default_and_writes_it,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_arrows_step_clamp_write_each_press_and_keep_focus,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::arrows_start_at_the_narrowed_width_and_preserve_a_wider_preference_at_the_limit

### R-HMEQP: The width is a helm preference

It starts at the default with the desktop app.

enforced_by:
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_sidebar_draws_the_stored_width_and_follows_a_pushed_change,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_drag_follows_every_move_writes_once_and_clamps_at_both_ends,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::arrows_start_at_the_narrowed_width_and_preserve_a_wider_preference_at_the_limit,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::dragging_from_the_narrowed_width_only_saves_a_visible_change,
test:crates/farhelm-helm/src/preferences.rs::former_device_settings_are_sparse_validated_preferences

### R-3WZ1J: The main pane's floor

Leave 322px for the main pane when possible so the divider clears the cutoff for the floating macOS header (R-M3ANW).
With 656px saved in a 720px window the sidebar shows 398px. Narrowing or widening the window never writes the
preference. The sidebar stops shrinking at 296px, so only windows narrower than 616px need horizontal scrolling.

Divider drags and keyboard steps start from the width the window would show with the host rail collapsed, even when it's
expanded (R-629FX). They stop at the widest sidebar the window can show that way, up to 656px. If the current width (the
pending choice while a write is in flight, otherwise the saved width) is wider, a drag or step ending at that limit
leaves it alone. That includes a drag to the left and back.

enforced_by: test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_window_too_narrow_for_both_panes_scrolls_sideways,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_main_pane_keeps_its_floor_at_the_minimum_window_with_the_widest_sidebar,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::widening_the_window_restores_the_saved_width_without_a_write,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::arrows_start_at_the_narrowed_width_and_preserve_a_wider_preference_at_the_limit,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::dragging_from_the_narrowed_width_only_saves_a_visible_change,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_drag_ends_at_the_limit_of_the_resized_window,
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::a_partly_expanded_rail_keeps_its_extra_width_out_of_steps_and_drags

### R-WDYX3: Expanding the rail

Expanding the rail adds 164px to the sidebar's shown width and takes that space from the main pane, keeping the session
column's width when there is room. In narrower windows the sidebar grows only as far as the window allows while leaving
the main pane its minimum width (R-3WZ1J); the session column gives up the remainder.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::the_shown_width_adds_164_pixels_within_the_main_panes_floor,
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::the_sidebar_widens_by_164_pixels_down_to_the_main_panes_floor

### R-629FX: Expansion leaves the stored width alone

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::the_divider_sits_at_the_shown_edge_and_drags_the_stored_width,
test:crates/gui/farhelm-gui/src/session_list/host_rail/expansion/tests.rs::a_partly_expanded_rail_keeps_its_extra_width_out_of_steps_and_drags,
review

### R-KC5PG: Templates beside New

enforced_by: review

### R-VM3S6: Cmd+N opens New

These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

The prefill is the same as the New button's. With no modal open, a press while New is unavailable shows the wait reason
for about four seconds unless launch progress or a host wake already occupies that slot (R-8WQ97).

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::cmd_n_opens_new_on_the_mac_only_and_once_per_press,
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::busy_new_explains_a_host_change, review

### R-8CDKF: New's shortcut is Mac-only

While unavailable, New's hover help names the action and gives the wait reason in place of a shortcut (R-4J7VJ,
R-07QD0).

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::cmd_n_opens_new_on_the_mac_only_and_once_per_press,
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::busy_new_explains_a_host_change, review

### R-X3S14: The Delete shortcut

These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

The shortcut keeps the header Delete's ordinary confirmation and busy rules. In the Mac app it deletes while the
session's main terminal is shown, or the recovery card in its place (R-S4T8H); with a shell tab shown, Cmd+W closes that
tab instead (the terminal-tabs part).

When the shown shell tab goes and the main terminal, or the recovery card standing in for it, takes its place, a Cmd+W
pressed before any other key press or click asks before deleting, even with Skip session confirmations on. A Cmd+W that
did nothing because the main terminal or the card was not on screen yet (R-M0DN7) does not end this. Why: the press was
meant for the tab, and it would end the session unasked. When another shell tab takes over instead, Cmd+W closes that
tab under R-453WA. With Skip session confirmations on it asks only if the previous tab disappeared on its own.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::the_delete_shortcut_from_a_focused_terminal_asks_and_never_reaches_the_program,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_delete_shortcut_closes_the_shown_tab_on_a_mac_and_deletes_elsewhere,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::with_confirmations_skipped_cmd_w_asks_after_the_shown_tab_exits,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::with_confirmations_skipped_cmd_w_asks_after_it_closed_the_shown_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::with_confirmations_skipped_cmd_w_asks_after_a_remembered_tab_refuses_its_attach,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_cmd_w_does_not_use_up_the_question,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::after_another_key_cmd_w_deletes_at_once_again,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::after_a_click_cmd_w_deletes_at_once_again,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_cmd_w_does_not_bring_back_a_question_another_key_ended,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::when_another_tab_takes_over_cmd_w_closes_it_unasked,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_asks_after_the_last_tab_beside_the_recovery_card_goes,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_asks_when_the_shown_tab_goes_with_the_agents_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_asks_when_the_shown_tab_goes_just_before_the_agents_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_asks_when_the_opening_tab_goes_with_the_agents_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_on_the_recovery_card_beside_a_tab_is_the_sessions_delete,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_delete_shortcut_asks_the_headers_question_even_with_nothing_alive,
review

### R-QZBPF: The Linux Delete chord and other owners

In those editors Ctrl+Shift+Backspace keeps its editing meaning. While a modal is shown, the Delete shortcut does not
act. A directly integrated agent's prompt editor is one of those editors.

enforced_by: test:crates/gui/farhelm-gui/src/actions_tests.rs::the_linux_delete_chord_leaves_a_text_field_alone,
test:crates/gui/farhelm-gui/src/actions_tests.rs::the_linux_delete_chord_leaves_the_field_that_keeps_line_breaks_alone,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::the_delete_shortcut_does_nothing_under_an_open_dialog

### R-JV4T2: The Rename shortcut

An explicit exception to R-DK175: closing Rename opened this way returns focus to the terminal even when another control
held focus before the shortcut. These key actions apply only to presses and repeats that dictation has not consumed
under R-6VHWT.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::the_shortcut_opens_rename_for_the_open_session_and_escape_returns_to_its_terminal,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::closing_a_shortcut_opened_editor_returns_focus_to_the_terminal,
review

### R-SSWX3: Session shortcuts from a terminal

These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

The session shortcuts are Delete (Cmd+W, Ctrl+Shift+Backspace) and Rename (Cmd+L, Ctrl+Shift+L).

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_session_shortcut_in_a_terminal_runs_once_and_never_reaches_it,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::session_shortcuts_ignore_a_focused_terminal_composition

### R-MMHRX: Key chips and the header tooltip

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::the_open_rows_menu_names_only_shortcuts_that_do_the_same_thing,
review

### R-RSZ8T: Emacs-style keys in text fields

These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

Text fields use Ctrl+F and Ctrl+B to move forward and back by a character, Ctrl+N and Ctrl+P to move down and up, Ctrl+A
and Ctrl+E to move to the start and end of the line, Ctrl+D and Ctrl+H to delete forward and back, and Ctrl+K to delete
to the end of the line. Where arrow keys move through suggestions, Ctrl+N and Ctrl+P do the same. A directly integrated
agent's prompt editor is a text field, not a terminal, so it edits with these keys too.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::control_keys_edit_text_in_fields_and_text_areas,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::control_keys_respect_line_boundaries_in_text_areas,
test:crates/gui/farhelm-gui/src/actions_tests.rs::text_editing_control_keys_reach_the_focused_terminal, review

### R-SM9VF: No Select All shortcut on Linux

Accepted: Ctrl+A in a text field moves to the start of the line, so Linux text fields have no Select All shortcut.

enforced_by: review

### R-WTM2M: Opening the quick switcher

These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

It works during a pending launch because a pending launch hides the launcher, which is then not modal.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_chord_from_a_terminal_opens_the_switcher_and_never_reaches_the_program,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_chord_does_nothing_over_a_menu,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_chord_does_nothing_before_the_preferences_arrive,
review

### R-Z5PDW: What the switcher searches

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::every_word_counts_and_the_weakest_word_sets_the_tier,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::joined_words_mark_the_host_and_folder_separately,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::hidden_home_words_leave_new_selected,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_leading_tl_still_searches_templates_on_a_host_named_tl,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::subsequences_keep_the_original_character_positions,
review

### R-6HPXC: Ranking

Every word must match the title, the host name, the folder or, if it contains :, the host name and folder joined by :.
For a session in its own sandbox or container, both the label that the row shows and the name that label replaces (the
environment's alias, else its generated resource name) count as the host name, also in a joined word. The folder is
matched as the row shows it, with the home folder as ~ (R-KBCWJ). Its full path counts too for a word that starts with
/, or for a joined word whose part after the first : does. Sessions whose title matches every word come first, then
those whose title matches at least one, then the rest. A word that matches the title takes its tier from the title, and
any other word takes the best tier among the other values. A session's tier is that of its worst word: unbroken at a
word start, then unbroken anywhere, then scattered. When every word matches the title and the tiers are equal, a title
that holds the whole typed text unbroken comes first. Most recent activity comes first among equally good matches. A
word start is the start of the value or right after a character that is not a letter or digit. A change of case within a
word does not start a word. With nothing typed, sessions appear in most-recent-activity order.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::every_word_counts_and_the_weakest_word_sets_the_tier,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::joined_words_mark_the_host_and_folder_separately,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::hidden_home_words_leave_new_selected,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::tiers_split_word_starts_from_substrings_from_scattered_matches,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::title_matches_come_first_and_each_group_ranks_by_tier,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::ties_keep_activity_order_and_the_second_group_takes_the_better_value,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_folder_is_found_and_marked_as_it_is_shown,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::an_environment_session_is_found_by_its_label_and_by_the_name_it_replaces

### R-SXMET: No hidden truncation

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_reply_is_listed_in_ranking_order_and_a_cut_reply_says_so

### R-KBCWJ: Switcher rows

The host mark is the host's chosen mark. Long working directories truncate from the start so the trailing path stays
visible. Hover help names the agent, host, full unabbreviated directory, status details and last activity time.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_row_draws_its_hosts_chosen_mark_to_the_right_of_the_destination,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_long_folder_keeps_its_matching_tail,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::row_help_gives_the_escaped_host_and_full_folder,
review

### R-5Z8ZW: Marking the matched characters

Characters are marked in each matching value that the row shows. A host:folder word marks its characters in the host
name and folder, skipping the colon. Characters matched in a part the row omits, such as the home directory shown as
`~`, get no marks. A match in a sandbox or container name that the environment label replaces (R-6HPXC) leaves the label
unmarked. Matching folder characters still get marks (R-9V9W1, R-G5AX6).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::every_word_counts_and_the_weakest_word_sets_the_tier,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::joined_words_mark_the_host_and_folder_separately,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::abbreviating_home_keeps_the_selected_path_occurrence,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::marks_show_the_occurrence_that_earned_the_tier,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::marks_are_found_on_the_shown_spelling_of_a_matched_value,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_folder_is_found_and_marked_as_it_is_shown,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::an_environment_session_is_found_by_its_label_and_by_the_name_it_replaces

### R-4F4BY: Choosing and opening

A held Enter is an auto-repeating one. A refused pick leaves the dialog open, so a repeat could otherwise act on another
row, or start a launch when the wait ends.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_arrows_move_the_selection_and_stop_at_both_ends,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_pick_opens_the_session_remembers_it_and_focuses_its_terminal,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::losing_the_only_match_never_starts_a_launch,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_held_enter_picks_nothing, review

### R-N0X7F: A pick hidden by the sidebar's filters

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_pick_the_filters_hide_resets_both_and_a_shown_pick_keeps_them,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_pick_leaves_the_hosts_panel_and_a_refused_widening_keeps_both_choices

### R-WEFH2: Picking a session that is gone

The open session and the sidebar's filters stay as they are (R-N0X7F). Only a complete, unfiltered listing counts as
proof here; R-269TH's exception for the open session is not used. Accepted gap: under a filter, past the listing cap or
after a failed read, the pick goes ahead, so the switcher closes, the filters may reset, and another session may end up
open.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_pick_of_a_deleted_session_stays_open_and_drops_its_row,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::dropping_a_gone_session_keeps_the_highlight_off_other_rows,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_filtered_listing_does_not_refuse_a_pick

### R-3Q5QY: Closing the switcher

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::escape_and_close_return_focus_to_where_it_was,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_press_outside_closes_it_and_returns_focus

### R-ZRXNE: The empty field's hints

enforced_by: review

### R-WWYEG: Loading and a failed read

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::loading_picks_nothing_and_a_failed_read_says_so,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::only_a_complete_empty_reply_says_no_sessions_yet,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::an_empty_catalog_offers_open_templates_without_taking_enter

### R-S1SXV: The New row

The row is pinned below the scrolling session matches and follows them in arrow-key order. While the session list is
still loading, arrow keys cannot reach it.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_new_row_follows_the_matches_and_is_selected_when_nothing_matches,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::loading_keeps_the_new_row_from_the_keys_and_a_failed_read_leaves_it_usable

### R-NS099: Picking the New row

The default launch target and directory are the ones the session-creation part gives New.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::enter_on_the_new_row_opens_new_named_and_closing_it_returns_focus,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_new_pick_while_the_launcher_is_busy_stays_open_and_says_why,
review

### R-3MAZA: Template search with `tl:`

The empty field's hints include `tl:`. Each template row shows the template's mark, name and summary.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_tl_query_lists_templates_in_the_helms_order_without_waiting_for_the_read,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_template_query_offers_no_new_row,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_tl_choice_stays_with_its_template_when_another_changes

### R-5Q8F9: Picking a template

Picking a template in the quick switcher opens New on its ordinary prefill right away and applies the template's edits
as soon as the launcher's local catalog read finishes; the switcher query is not used as the session name. While a New
form waits for the user, the pick brings that form back with its draft and error and applies no template (R-QAPWR).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::enter_on_a_template_opens_new_with_it_applied_and_closing_returns_focus,
test:crates/gui/farhelm-gui/src/templates/rows_tests.rs::a_launch_right_after_a_pick_keeps_the_pick,
test:crates/gui/farhelm-gui/src/templates/rows_tests.rs::a_switcher_pick_brings_back_a_waiting_new_form, review

### R-C13SA: A pick never launches

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::enter_on_the_new_row_opens_new_named_and_closing_it_returns_focus,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::enter_on_a_template_opens_new_with_it_applied_and_closing_returns_focus

### R-DMFYA: The quick-launch row

When the row names no template, it opens Templates to mark one. If the mark moves or is cleared after the row was drawn,
the row starts the template it named (R-G9KB0).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_quick_launch_row_follows_the_matches_and_names_the_mark,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::the_quick_launch_row_opens_templates_or_launches_the_mark,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_click_on_the_quick_launch_row_starts_the_template_it_shows

### R-08XQZ: A failed read leaves New and templates usable

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::loading_keeps_the_new_row_from_the_keys_and_a_failed_read_leaves_it_usable

### R-NV6YA: Opening Keyboard shortcuts

These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

Matching uses the physical Slash key, with no extra modifiers, and held repeats do nothing. Input-method composition
blocks the chord, except that on Linux the dialog can open for a press that began during composition when the input
method commits its pre-edit text first (R-CVHG3). The chord never reaches the terminal's program, and does nothing while
another modal is open or before preferences finish loading.

enforced_by:
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_chord_from_a_terminal_opens_the_overview_and_escape_returns_home,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_chord_does_nothing_over_a_menu_or_over_the_overview_itself,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_chord_does_nothing_before_the_preferences_arrive, review

### R-XAED1: The ? menu item

enforced_by:
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_menu_item_opens_the_overview_and_every_close_returns_focus_where_it_was

### R-8SP9C: What the dialog lists

Action names sit beside key chips. On macOS the **Sessions** group shows the current voice shortcut and follows changes
the helm pushes while the dialog is open (R-A39SS). The terminal's other keys (paste, copy, select all and paging) are
not listed, nor are keys used only inside other dialogs.

enforced_by: test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::voice_shows_the_configured_shortcut_only_on_the_mac,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::every_chord_the_table_shows_runs_the_action_its_row_names, review

### R-YHJA3: New in the dialog

The Linux app has no New shortcut (R-8CDKF).

enforced_by:
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::each_platform_shows_only_its_own_forms_with_new_on_the_mac_alone

### R-1W0T8: One form per shortcut

The quick switcher, the template list, ⚡, focusing a waiting approval card, switching focus between the session and
list, terminal text size, terminal tab switching, paste via file upload and this dialog follow the operating system (Cmd
on macOS, the Linux chord on Linux). New, Delete, Rename, the number keys and the sequence prefix use Command only in
the Mac desktop app. The voice shortcut shows the configured key or chord on macOS (Right Option by default). Linux
omits the row. Only Mac shows Command+comma for Settings. Both platforms show M as local to the focused session open
button.

enforced_by: test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::voice_shows_the_configured_shortcut_only_on_the_mac,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::each_platform_shows_only_its_own_forms_with_new_on_the_mac_alone

### R-36F9B: Template keys in the dialog

The number keys are listed with their template names.

enforced_by:
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_template_rows_name_the_marked_template_and_each_assigned_key_in_order,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_template_rows_follow_the_pushed_preferences_while_open_and_at_each_opening,
review

### R-N66ZJ: Closing Keyboard shortcuts

enforced_by:
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_chord_from_a_terminal_opens_the_overview_and_escape_returns_home,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::the_menu_item_opens_the_overview_and_every_close_returns_focus_where_it_was

### R-E5T6H: The documentation page

The documentation site's Keyboard shortcuts page lists both the macOS and the Linux form of each shortcut.

enforced_by: review

### R-7WYCK: When hover text appears

Hover text appears about 300 ms after the pointer rests on a control or icon that has it, or keyboard focus reaches one.
It appears at once when moving on to another such control while one is showing.

A press on an unavailable (disabled or busy) control that has hover text shows it at once, or keeps it if it already
shows. This excludes a control that takes the click to explain itself, such as Launch on an incomplete form, and the
locked answers of a direct agent's form, whose hover text only names the action.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::hovering_shows_the_controls_help_after_the_hover_delay_and_leaving_hides_it,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pressing_a_disabled_button_shows_its_reason_immediately,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::keyboard_focus_shows_a_controls_help_after_the_delay_and_a_click_does_not,
review

### R-4J7VJ: Every control has hover text

Plain-word buttons are included, and the text says more than the label where it can. The one exception is an item in a
row's actions menu that already shows a description line under its label.

enforced_by: review

### R-DQXPF: Marks explain themselves

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/status_mark.rs::a_status_mark_is_named_and_helps_on_hover_but_is_no_tab_stop,
review

### R-01W00: One meaning for hover and assistive technology

enforced_by: review

### R-2PSBB: Ordinary placement

The desktop placements of R-04M12 through R-NPQ44 keep neighboring choices visible.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pointer_help_at_the_top_edge_sits_below_its_control_clear_of_the_pointer,
review

### R-04M12: Help beside menus and lists

Menu items, dropdown choices, and actions in the notification, downloads and tunnels lists show help just outside the
panel: to the right if it fits, otherwise to the left. A notch points back to the active control. The same placement
follows keyboard focus.

Why: hover help keeps neighboring choices visible wherever the window has room.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::menu_help_uses_the_right_then_left_edge_before_falling_back,
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::beside_help_falls_back_one_pixel_short_of_fitting

### R-TNW54: Submenus win over help

The open submenu displaces the hover help of the item that opened it.

enforced_by: test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::submenu_help_leaves_the_parent_menu_clear,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::mute_help_leaves_the_open_submenu_clear

### R-WN3S5: Help at the sidebar's edge

The help appears just beyond the sidebar's right edge. Without room there, or where it would cover an open menu,
anchored question or pop-up panel, it follows R-2XVX8's fallback.

enforced_by:
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::help_beside_the_sidebar_sits_six_pixels_past_the_columns_outer_edge,
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::beside_help_clears_the_sidebar_and_centers_on_its_control_inside_the_window,
review

### R-PFT7C: Help at the rail's edge

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::avatar_and_footer_help_follow_the_rails_current_right_edge

### R-8NA14: Notch and ring

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/status_mark.rs::a_status_mark_keeps_beside_help_without_a_ring,
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::the_notch_stays_level_with_its_control_on_the_cards_straight_edge,
review

### R-SNKGA: Open panels keep their space

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::help_button_tooltip_gives_the_open_help_menu_room

### R-RKT1Z: Below first

Controls in the top rows of the sidebar and the session pane, main-pane banners, the version readout and the drawn title
bar show help below the control first. Dialog footer buttons and question answers also prefer below. Approval answers
and the actions under a session or connection status message follow the same below-first rule. Help can appear above a
control when the space below is too small or an open menu needs it.

Why: below keeps the text above dialog footer buttons and question answers readable.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::below_first_help_respects_the_footer_and_window_edges,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::dialog_footer_help_appears_below_with_pointer_and_keyboard,
review

### R-NPQ44: Help beside lists

The lists are launcher suggestions, recent setups and browsed folders, the quick switcher, Templates, Trash, queued
approvals, and the Settings navigation, recipe and credential lists. Help shows just to the right of the list when it
fits, and a notch and ring identify the control. Help uses its ordinary placement when there is too little room at the
right. Open menus keep their space.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/option_row.rs::selected_option_help_uses_the_list_edge_and_inverse_ring,
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::tall_help_gives_an_open_menu_its_space, review

### R-G530C: Tall controls

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::tall_help_follows_pointer_height_and_uses_the_roomier_box_side

### R-E70HJ: Dividers, scrollbars and scroll boxes

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::transcript_scrollbar_help_appears_to_its_left,
test:crates/gui/farhelm-gui/src/components/tests/divider.rs::divider_help_follows_the_pointer_and_centers_for_focus,
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::tall_help_follows_pointer_height_and_uses_the_roomier_box_side,
review

### R-QTZK0: Help for keyboard focus

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/divider.rs::divider_help_follows_the_pointer_and_centers_for_focus,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::keyboard_focus_centers_existing_scroll_box_help

### R-XJFST: Ordinary placement for small controls

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pointer_help_at_the_top_edge_sits_below_its_control_clear_of_the_pointer,
review

### R-SWD0C: Button tiers

Templates use the neutral secondary tier for routine row actions and the primary tier for popup affirmatives. The rail
uses native buttons with an explicit selected state. Session creation remains the filled primary action. Destructive
confirmations use the danger tier. Explicit menu, tab and composer controls keep their purpose-built styling.

enforced_by: review
