# Parked direct-agent views keep escape_frame and rendered_ask armed on return

Reviewed commit: 930ba5d5143570a97a3b431d0746759f27aba642

## TLDR

Switching away from a direct-agent session and coming back leaves Escape's presentation guard and the permission bar's
timer armed from before you left, so Escape or a key can act before the returned-to view has been drawn (borderline
`highest`/`high`; overlaps `trailing-ask-bar-guard-arms-while-covered.md` on `rendered_ask`).

## Details

Narrowed when `voice-dictated-prompts` landed: `SessionPane::park` now calls `view.tab_hidden(cx)` on every park, which
cancels a selection drag and clears link hover and press state, so sub-part 3 below no longer holds. Sub-parts 1 and 2
remain, and a fix that extends `tab_hidden` to clear `rendered_ask` and `escape_frame` now covers park as well.

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty (`highest`/`high`): placed in `highest` under the unattended bucketing rule because `rendered_ask`
off-screen guard expiry and preserved link-press state across session switches can cross the consent/link-preview
boundary (compare `trailing-terminal-tab-switch-preserves-link-press.md`); `escape_frame` and selection-drag
preservation alone sit in `high`. Partial overlap: the `rendered_ask` sub-part overlaps
`trailing-ask-bar-guard-arms-while-covered.md` (`perm-ui-input/l1`), while `escape_frame.clear()` and
`SessionPane::park` omitting `view.tab_hidden(cx)` are distinct.

### SessionPane::park and tab_hidden leave rendered_ask, escape_frame, and gesture/link state armed across off-screen parking and return

Reviewer record `queued-prompts/f3` (finding, log line 12); location: `crates/gui/farhelm-gui/src/session_pane.rs:661`.

Reviewed commit: 930ba5d5143570a97a3b431d0746759f27aba642, 6afce24c81dd2a2e14188b32d5b723c79b6df0f8 Suggested bucket:
high (could be `highest` for the `rendered_ask` 400 ms permission-guard bypass if counted as an unguarded approval on
return from a brief glance < 400 ms before switching away; `high` because `shown_at` requires the same request to have
been presented at least once before parking and `perm-ui-input/l1` already tracks the broader `rendered_ask`
occlusion/hide gap) Confidence: confirmed proposed_drop: none possible_cover: perm-ui-input/l1 covers the `rendered_ask`
400 ms guard expiring while hidden on another tab/session; the `SessionPane::park` root cause in commit `930ba5d5` plus
the `escape_frame` (`6afce24c`) and omitted `tab_hidden()` gesture/link state gaps are specific to `queued-prompts`
Caveats: For `escape_frame`, the live queue checks (`self.queued.back().is_some_and(|newest| newest.id == *shown)` and
`self.queued.is_empty()` at `view.rs:1899,1904`) still prevent popping a different prompt or interrupting when the queue
changed while hidden (so `c1` holds for changed-queue races); the gap here is specifically when the queue state on
return matches the pre-hide `ActionFrame` value (`None` or the same `newest.id`), allowing `Escape` to cancel a turn or
pop a queued prompt before the returned-to frame is presented. TLDR: When you switch away from a directly integrated
agent session that has queued or sending work, Farhelm parks its surface out of view without resetting its on-screen
interaction state. A pending permission request's 400 ms safety timer keeps ticking while hidden so returning to the
session lets a keypress approve it immediately before the screen even draws; Escape can likewise cancel a turn or drop a
queued prompt before the returned-to frame appears; and any active transcript drag or link hover/press is not cleared on
session switch as it is on a shell-tab switch. Details: Commit `930ba5d5143570a97a3b431d0746759f27aba642` introduced
`SessionPane::park` (`crates/gui/farhelm-gui/src/session_pane.rs:661-699`), which calls `set.set_inert(false, cx)` and
inserts the `TerminalSet` into `self.parked` without notifying `DirectAgentView` that it was hidden from view. Three
concrete state leaks result:

1. `rendered_ask` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:688,2026-2044,3261-3291`): A queued prompt is
   explicitly held while a permission request is pending (`agent_takes_prompt` at `view.rs:1695`), so parking a session
   with a pending request is the common case. Neither `SessionPane::park` nor `DirectAgentView::tab_hidden`
   (`view.rs:953-956`) clears `self.rendered_ask`. `shown_at` continues aging off-screen while another session is open.
   When the user returns (`session_pane.rs:558,578`), `SessionPane::sync` remounts the same view and moves home focus to
   it (`session_pane.rs:645`) before the returned-to frame paints. Because `ask_bar()` (`view.rs:3266-3290`) reuses
   `self.rendered_ask` whenever `connection` and `request` match, `ask_ready(cx)` returns `true` immediately on return
   (even before paint, and even if the user viewed the request for < 400 ms before switching away), violating `R-N40W8`
   / `R-K1HWE` (before `930ba5d5`, switching sessions dropped `DirectAgentView`, so returning always started a fresh 400
   ms post-presentation guard).
2. `escape_frame` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:680,1894-1909,4157-4158`, commit
   `6afce24c81dd2a2e14188b32d5b723c79b6df0f8`): `ActionFrame::clear()` is never called anywhere on `escape_frame`. On
   return from `SessionPane::park` (or a shell tab via `TerminalSet::show_tab`), `escape_frame` still holds the pre-hide
   `ShownAction` with `shown == true`. Even if GPUI redraws the dirty window on a keypress before presentation,
   `ActionFrame::capture(newest, (), window)` (`crates/gui/farhelm-gui/src/prompt.rs:1243-1249`) compares
   `last.0.value == data` and reuses the old `shown == true` snapshot without calling `when_shown`. Thus an `Escape`
   pressed before the returned-to frame is presented immediately cancels a turn (when `queued` was and is empty while
   `sending` kept the session parked) or pops the queued prompt (`R-TS3VJ`, `R-DBDAA`).
3. Omitted `tab_hidden()` on park (`crates/gui/farhelm-gui/src/session_pane.rs:683` vs
   `crates/gui/farhelm-gui/src/terminal/set.rs:1408-1414`): `TerminalSet::show_tab` calls `view.tab_hidden(cx)`
   (`cancel_gesture(cx)` + `links.drawn(Vec::new(), cx)`) because a hidden transcript misses mouse moves/releases
   (`crates/gui/farhelm-gui/src/direct_agent/links.rs:33-34`). `SessionPane::park` never calls `tab_hidden(cx)`, leaving
   `selection.dragging`, `links.press`, `links.hover`, and `links.rows` intact when switching sessions (e.g., via
   keyboard). How to verify: (1) Open direct-agent session A with a pending permission request, queue a prompt, let one
   frame present, immediately switch to session B before 400 ms elapses, advance executor clock >= 400 ms, switch back
   to session A, and before presenting the returned-to frame press `y` or `Enter` (or inspect `ask_ready`): `ask_ready`
   is `true` and the permission answer is sent without a fresh 400 ms guard. (2) With `sending` active and `queued`
   empty, park session A, return to session A, and press `Escape` before presenting the returned-to frame: `CancelTurn`
   is sent. Fix: Add a hide/park reset on `DirectAgentView` (extending `tab_hidden`, and calling it from
   `SessionPane::park` as well as `TerminalSet::show_tab`) that calls `self.cancel_gesture(cx)`,
   `self.links.drawn(Vec::new(), cx)`, `self.rendered_ask = None`, and `self.escape_frame.clear()`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `queued-prompts/f3` (finding), group `queued-prompts`, findings log line 12
