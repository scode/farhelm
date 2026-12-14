# Slash menu click release still fires after switching tabs, going inert, or parking the session before the next frame

Reviewed commit: 8e579494f82e64e750bbf0a7b61426e0a5cf7a53

## TLDR

If you hold the mouse button down on a command in the slash menu (such as `/clear`) and switch to a shell tab with the
keyboard shortcut before releasing, or if the host disconnects and dims the session behind the unavailable card before
you release on an agent command, releasing the mouse button before the next frame still runs that slash
command—discarding queued prompts and clearing the conversation on the backgrounded agent tab, or queueing an unintended
command while the session is inert.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Related / `possible_cover`: `trailing-parked-direct-agent-keeps-armed-state.md` and
`trailing-direct-agent-inert-surface-leaks-focus-and-links.md` touch `SessionPane::park`, `tab_hidden`, and `set_inert`,
but neither covers `Slash::pressed` remaining active or `send_prompt` / `run_slash(Run::Fill)` lacking a `!self.inert`
check.

### Slash menu click release still fires after switching tabs, going inert, or parking the session before the next frame

Reviewer record `slash-menu-navigation-and-picks/l1` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:981-1011`.

Reviewed commit: 8e579494f82e64e750bbf0a7b61426e0a5cf7a53 Suggested bucket: highest (note: the tab-switch chord route
can discard queued prompts and start a new conversation via `/clear` after leaving the agent tab; the `set_inert(true)`
route queues an unintended agent command and clears the draft/chips on an inert surface. If considered unlikely to occur
in practice because it requires a keyboard tab switch or host disconnect between mouse-down and mouse-up before the next
frame draws, the route is nonetheless established in shipped code and mirrors the exact same-frame release race fixed by
commit 8e579494.) Confidence: confirmed proposed_drop: none possible_cover: none TLDR: If you hold the mouse button down
on a command in the slash menu (such as `/clear`) and switch to a shell tab with the keyboard shortcut before releasing,
or if the host disconnects and dims the session behind the unavailable card before you release on an agent command,
releasing the mouse button before the next frame still runs that slash command—discarding queued prompts and clearing
the conversation on the backgrounded agent tab, or queueing an unintended command while the session is inert. Details:
At `eb65f30ac97ace103892d916d4adaabb1ef9858b`:

1. **Tab switch route (`NextTerminalTab`/`PreviousTerminalTab`)**: `MainView::step_terminal_tab`
   (`crates/gui/farhelm-gui/src/main_view.rs:213-226`) only blocks on `layers::focus_layer_open` (`main_view.rs:181`),
   which ignores never-focus popovers (`Popover::floating`, R-RWZ0K). Thus a tab-switch chord runs while the slash menu
   is open and calls `TerminalSet::step` -> `TerminalSet::choose` -> `TerminalSet::show_tab`
   (`crates/gui/farhelm-gui/src/terminal/set.rs:1430-1439`) -> `DirectAgentView::tab_hidden`
   (`crates/gui/farhelm-gui/src/direct_agent/view.rs:981-984`). `tab_hidden` calls `cancel_gesture`
   (`view.rs:3048-3054`) and clears `self.links`, but does NOT clear `self.slash.pressed` or close the slash menu.
   Because the layer manager only closes a popover whose anchor is no longer drawn at the end of the next frame
   (`layers.rs:788-795`, `close_later` at `layers.rs:1522-1527`), `self.slash.is_open(window, cx)` remains `true` until
   that frame finishes. When a mouse release arrives before the next frame (as modeled by `Harness::release_right_after`
   in `direct_agent/tests.rs:12070-12104`), GPUI dispatches `OptionRow::on_click` against the last drawn frame into
   `DirectAgentView::click_slash_entry` (`view.rs:2710-2727`). `self.slash.release(&draft, window, cx)`
   (`slash.rs:1087-1090`) sees `is_open == true` and `pressed == Some(draft)` and returns `true`.
   `run_slash(Run::NewConversation)` (`view.rs:2738-2831`) sees `self.closed().is_none()`,
   `self.is_live() && !self.inert`, and `self.ready()`, so it drains `self.queued`, clears the draft, and sends
   `DirectAgentInput::NewConversation` on the hidden agent tab.
2. **Inert surface route (`set_inert(true)`)**: When a host becomes unavailable, `SessionPane::sync`
   (`session_pane.rs:620`) calls `set.set_inert(true, cx)` -> `DirectAgentView::set_inert(true, cx)`
   (`view.rs:990-1011`). Although `set_inert(true)` explicitly drops pending link presses (`self.links.dropped()` at
   `view.rs:1001`) because GPUI dispatches releases against the last drawn frame before the scrim renders, it does NOT
   clear `self.slash.pressed`. Before the inert frame renders and releases the anchor, a release on an agent command row
   passes `self.slash.release` and calls `DirectAgentView::send_prompt` (`view.rs:1956-2016`), which checks
   `self.closed()` but NEVER checks `self.inert`—so it clears the draft and attachment chips and pushes the command onto
   `self.queued` (where `set_inert(false)` will later flush it to the agent). Similarly, clicking `/model` or `/effort`
   hits `run_slash(Run::Fill)` (`view.rs:2756-2764`) before the `!self.inert` check at `view.rs:2783`, mutating the
   draft while inert.
3. **Parked session route (`SessionPane::park`)**: When selection moves away from a session holding submitted work
   (e.g., via an automatic selection change after another session event without an outside mouse press),
   `SessionPane::park` (`session_pane.rs:661-699`) keeps `DirectAgentView` alive out of view and calls
   `set.set_inert(false, cx)` without notifying `DirectAgentView` to drop `self.slash.pressed`. Until the next frame
   drops the anchor, a release on `/clear` can still fire against the parked view. Why it is wrong: Violates R-51AQN (a
   click must not run after the menu's editor has gone / tab switched / surface gone inert) and R-WHJ9X (inert surfaces
   take no input). How to verify: Extend the `release_right_after` test pattern in `direct_agent/tests.rs` to press on
   `/clear` (or an agent command), dispatch `NextTerminalTab` (or `set_inert(true)`), and move+release in the same
   update before the next frame draws. Fix: Clear `self.slash.pressed = None` in `DirectAgentView::tab_hidden`,
   `DirectAgentView::set_inert(true, ...)`, and when a view is parked (`SessionPane::park` calling a `hidden`/cancel
   method on the view); also guard `click_slash_entry` (and `send_prompt` / `run_slash(Run::Fill)`) against
   `self.inert`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-navigation-and-picks/l1` (finding), group `slash-menu-navigation-and-picks`, findings log line 2
