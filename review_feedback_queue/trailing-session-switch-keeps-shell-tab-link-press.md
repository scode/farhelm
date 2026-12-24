# Switching sessions leaves a shell tab's link press active when the session is kept in the background

Reviewed commit: b0f6112436cd59e7108ffe899fa2f1cc6779ddaf

## TLDR

Press on a link in a shell tab, switch to another session with the keyboard while still holding the button, drag away,
switch back and release over the link: the link opens, although the press was dragged and no preview of its target is on
screen. It happens only when the session you left has a directly integrated agent that still holds unsent or submitted
prompts, because Farhelm then keeps that session's tabs alive in the background.

## Details

Bucket: `highest`, uncertain. The reviewer suggested `other`, because it needs a button held across two keyboard session
switches with prompts pending and opens only a link the user pressed. It is recorded higher because the same defect on
tab switches (`trailing-terminal-tab-switch-preserves-link-press.md`, fixed by #5954) was `highest`: a remote tunnel or
an OSC 8 link with a misleading label could open without the preview that guards it. What would lower it: showing that a
held press and two keyboard session switches cannot reach the app in that order, or that the preview is always back on
screen before the release.

From the trailing review of `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf` (run
`e8b5f226-58d4-447b-8d4a-899122f1c799`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only.

### `SessionPane::park` hides the direct agent's view but not the shown shell tab

Reviewer record `settings-focus-terminal-tooling/f3` (finding, log line 17); location:
`crates/gui/farhelm-gui/src/session_pane.rs:697`.

- Introduced by: `930ba5d5143570a97a3b431d0746759f27aba642` (#5353), which began keeping such sessions in the
  background. `5e6e9dd55bee5a73f1c81357524fe5c832a094b6` (#5954) fixed tab switches and left this path out.
- Confidence: confirmed by source for the press that is not canceled; likely for the whole sequence (premise above). Not
  observed in a running app.
- Proposed drop: none
- Possible cover: none found. The #5954 plan's report says "session switching is handled in another part of the app.
  Nothing in the review queue covers it yet." `trailing-parked-direct-agent-keeps-armed-state.md` and its plan cover
  only the direct agent's own view, whose link press is already canceled on a session switch.
  `trailing-terminal-ignores-non-left-release-and-outside-press.md` adds window listeners, which an undrawn tab does not
  have.

#5954 cancels a pending press in `TerminalSet::show_tab` (`terminal/set.rs:1488`), which runs only when the chosen tab
changes. A session switch goes through `SessionPane::park` (`session_pane.rs:674`), which calls `tab_hidden` on the
direct agent's view only (`:697`), never on `set.shown()`, the shell tab's terminal when one was chosen. The
`set_inert(false)` after it clears nothing when the set was not inert.

The parked shell terminal is not drawn, so its window mouse listeners are gone and it never sees the drag. On return the
same set is mounted with the same chosen tab. `AttachedTerminal::link_released` (`terminal/attached.rs:2824`) then opens
the link if the release is within `CLICK_JITTER` of the press, on the same link, with nothing selected. An unfinished
selection drag survives the same way. R-Y6G4A (`CONTRACT/terminal-links.md`): "Dragging across a terminal link never
opens it".

Sessions with a terminal agent are not affected, because their set is dropped on the switch. Voice dictation is not
affected, because a shell tab is never its target.

How to verify: a test like `a_tab_switch_cancels_a_terminal_link_press` (`terminal/set/tests.rs`), with a direct agent
holding submitted work, a shell tab chosen, and the selection moved to another session and back before the release.

Fix: in `park`, also call `tab_hidden` on `set.read(cx).shown()` when there is one. Drawing the terminal again clears
its hidden flag.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-session-pane-3/f8`, `gui-session-pane-4/f6`.

### The unfinished drag overwrites the clipboard, and key presses do arrive while the button is held

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631. Confidence: confirmed by source; not executed.

The selection drag that survives parking has its own consequence. The parked terminal is not painted, so it never sees
the release. On return, the first mouse move with no button held reaches `AttachedTerminal::drag_moved`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4332`), which calls `end_selection(None)` (`:4413`), and that writes
the abandoned selection to the clipboard over whatever the user copied since. If the pointer was past the grid's edge,
`schedule_drag_scroll` (`:4377`) also re-arms itself every 50 ms and keeps scrolling the hidden tab for as long as it is
parked. R-DVRZ1 (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) says hiding a tab cancels pending link presses and
drags in progress, and that a canceled drag "ends uncopied and its highlight goes". R-CZFGC
(`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) says that what the user started in a parked set carries on out
of view, but its examples finish on their own, which a drag cannot.

Route: hold a drag in the shell tab, open the quick switcher by its shortcut, choose another session with Enter,
release, copy something, return, move the mouse. `quick_switcher::open`
(`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:384`) refuses for an open dialog or menu, not for a held
mouse button. A quick launch whose shortcut was pressed during the drag could also switch sessions when it succeeds.

This bears on what would lower the bucket: key presses do reach the app while a mouse button is down. GPUI's
`Window::dispatch_key_event` (`vendor/gpui/src/window.rs:7249`), Farhelm's interceptor
(`crates/gui/farhelm-gui/src/actions.rs`), the X11 KeyPress arm
(`vendor/gpui_platform_linux/src/linux/x11/client.rs:1156`) and the part of macOS's `handle_key_event` that was read
(`vendor/gpui_platform_macos/src/window.rs:2997`) check no mouse state. The link press still needs the button to be held
until the user returns: a move beyond the click jitter or any new press drops it.

The tab-switch tests `a_tab_switch_cancels_a_terminal_link_press` and
`a_tab_switch_copies_a_word_double_clicked_and_still_held` (`crates/gui/farhelm-gui/src/terminal/set/tests.rs:6975`,
`:7026`) do not cover parking. The fix is the one above, preferably as one `TerminalSet` method that hides whatever the
set shows, so that a double-clicked word is still copied as on a tab switch.
