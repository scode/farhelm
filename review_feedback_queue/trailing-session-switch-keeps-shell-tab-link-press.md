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
