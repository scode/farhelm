# Direct-agent focus, IME composition, and idle Escape handling break shortcuts, tooltips, and ended-surface navigation

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Three keyboard and focus bugs on direct-agent views: stale IME composition state after blur, exit, or becoming inert can
lock out all session shortcuts; an ended direct-agent surface mishandles focus landing, leaves scroll-stop keys dead,
and disables macOS `Edit > Copy` outside the composer; and idle Escape in an empty prompt editor swallows Escape
unconditionally, blocking tooltip and focus-help dismissal.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### DirectAgentView::composer_state() returns Some while the composer is unmounted (inert or exited), allowing stale IME composition state to block session shortcuts

Reviewer record `g20/f13` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:625-629,2337-2339 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
(confirms the `view.rs` side of `g23 f4`) **TLDR**: If an agent exits or its host becomes unreachable while an input
method (IME) had marked text in the prompt editor, the now-hidden editor's stale composition state can continue blocking
Delete and Rename session shortcuts. **Details**: `DirectAgentView::composer`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:2300-2339`) initializes
`self.composer = Some(Composer { state, _events })` on the first draw and returns `None` (unmounting the editor) when
`self.inert || self.transcript.exited()`, without clearing `self.composer` or its marked text. Meanwhile,
`DirectAgentView::composer_state(&self)` (`view.rs:625-629`) unconditionally returns
`self.composer.as_ref().map(|composer| composer.state.clone())` even while `self.inert || self.transcript.exited()`.
`session_pane.rs:638-643` calls `composer_state()` and then `editor.is_composing(window, cx)`
(`components/text_input.rs:381-389`, reading `marked_text_range` from the unmounted `InputState`) to gate Delete
(`Cmd+W` / `Ctrl+Shift+Backspace`) and Rename (`Cmd+L` / `Ctrl+Shift+L`) shortcuts under `focus/CONTRACT.md` R-VDCN9
("Session Delete and Rename check the shown surface's marked text (a terminal's, or a directly integrated agent's prompt
editor's) before acting"). When the editor is not shown (`self.inert || self.transcript.exited()`), `composer_state()`
should return `None`. **How to verify**: Inspect `view.rs:625-629,2337-2339`, `session_pane.rs:638-643`, and
`components/text_input.rs:381-389`. **Fix**: Return `None` from `DirectAgentView::composer_state` when
`self.inert || self.transcript.exited()` (`(!self.inert && !self.transcript.exited()).then(|| ...).flatten()`).
**possible_cover**: none **proposed_drop**: none

### TextInputState::is_composing / surface_is_composing omits focus check, allowing stale IME marked text after blur/exit/inert to lock out all session shortcuts

Reviewer record `g22/f2` (finding); location: crates/gui/farhelm-gui/src/components/text_input.rs:381-389 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If a direct agent exits, goes unavailable/inert, or loses focus while an input method has uncommitted marked
text in the prompt editor, all session and tab shortcuts (`DeleteSession`, `RenameSession`, `NewTerminalTab`,
`CloseTerminalTab`, `ShowKeyboardShortcuts`, `PreviousTerminalTab`, `NextTerminalTab`) silently stop working across the
entire window until the user switches sessions. **Details**:

- Compare `AttachedTerminal::is_composing` (`crates/gui/farhelm-gui/src/terminal/attached.rs:795-797`), which checks
  BOTH marked text AND focus (`self.marked.is_some() && self.focus.is_focused(window)`), against
  `TextInputState::is_composing` (`crates/gui/farhelm-gui/src/components/text_input.rs:381-389`), which checks ONLY
  `state.marked_text_range(window, cx).is_some_and(|range| !range.is_empty())` without checking
  `self.focus_handle(cx).is_focused(window)`.
- `SessionPane::surface_is_composing` (`crates/gui/farhelm-gui/src/session_pane.rs:620-644`) calls
  `editor.is_composing(window, cx)` on `view.read(cx).composer_state()` (`direct_agent/view.rs:625-629`, which returns
  `Some(state)` even while `self.inert` or `self.transcript.exited()` hides the composer), and `MainView` gates
  `DeleteSession`, `RenameSession`, `NewTerminalTab`, `CloseTerminalTab`, `ShowKeyboardShortcuts`,
  `PreviousTerminalTab`, and `NextTerminalTab` on `surface_is_composing`
  (`main_view.rs:180-183, 219, 335, 343, 348, 354, 381`).
- Checked `gpui-base-0.9.1/src/input/base/state.rs:4012-4034` (`on_blur`) and `vendor/gpui-pre/src/`: neither Kit's
  `on_blur` nor GPUI's unmount/focus-loss path calls `unmark_text` or clears `ime_marked_range`. Therefore, if the agent
  exits or the session goes unavailable (unmounting the composer) while an IME composition is in progress, or if focus
  moves away without the platform IME calling `unmark_text`, `ime_marked_range` remains non-empty on the retained
  `self.composer` state.
- Because `surface_is_composing` does not check focus (or whether the composer is even mounted), all 7 window-wide
  shortcuts remain disabled even when focus is on the exited transcript, the unavailable card, the tab strip, or the
  session list.
- Note `crates/gui/farhelm-gui/src/focus/CONTRACT.md:159-161` (`R-VDCN9`) also asymmetrically states: "a terminal when
  it holds focus and has marked text, a directly integrated agent's surface when its prompt editor has marked text"
  (omitting "holds focus" for the direct-agent case).
- **Verification**: Source analysis of `components/text_input.rs:381-389`, `terminal/attached.rs:795-797`,
  `session_pane.rs:620-644`, `direct_agent/view.rs:625-629, 2335-2338`, `main_view.rs:180-183, 219, 335-384`,
  `gpui-base-0.9.1/src/input/base/state.rs:4012-4034`, and `focus/CONTRACT.md:154-166`.
- **Fix**: Require focus (`self.focus_handle(cx).is_focused(window)`) in `TextInputState::is_composing` (or in
  `SessionPane::surface_is_composing` alongside returning `None` from `DirectAgentView::composer_state` when
  `self.inert || self.transcript.exited()`), and align `R-VDCN9` in `focus/CONTRACT.md` so both surfaces require focus
  and marked text. **possible_cover**: none **proposed_drop**: none

### SessionPane::surface_is_composing checks composer marked text without checking composer focus or mounted state

Reviewer record `g23/f4` (finding); location: crates/gui/farhelm-gui/src/session_pane.rs:638-643 (commit 25e286d63).

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: other
- **Confidence**: confirmed (upgraded from `likely` in Turn 2 after verifying
  `gpui-base-0.9.1/src/input/base/state.rs:4012-4034` and `direct_agent/view.rs:625-629,653-669,2336-2338` from source)
- **TLDR**: If an input-method composition is active in a direct-agent prompt editor when the agent exits, the host
  disconnects, or focus moves elsewhere without the platform unmarking text, global session shortcuts (Delete, Rename,
  New/Close tab, Keyboard Shortcuts) stay blocked for that session even though the prompt editor is unfocused or no
  longer rendered.
- **Details**: In `crates/gui/farhelm-gui/src/session_pane.rs:620-644`, `SessionPane::surface_is_composing` delegates to
  `terminal.read(cx).is_composing(window)` for PTY terminals — which checks BOTH
  `self.marked.is_some() && self.focus.is_focused(window)` (`crates/gui/farhelm-gui/src/terminal/attached.rs:795-797`).
  For a directly integrated agent, however, lines 638-643 do:
  ```rust
  let editor = set
      .shows_main()
      .then(|| set.main().direct_agent())
      .flatten()
      .and_then(|view| view.read(cx).composer_state());
  editor.is_some_and(|editor| editor.is_composing(window, cx))
  ```
  Source verification confirms every step of the failure:
  1. `TextInputState::is_composing` (`crates/gui/farhelm-gui/src/components/text_input.rs:381-389`) calls
     `state.marked_text_range(window, cx)` (which reads `self.ime_marked_range`) without checking focus.
  2. In `gpui-base-0.9.1/src/input/base/state.rs:4012-4034`, `on_blur` does NOT clear `self.ime_marked_range`.
  3. `DirectAgentView::composer_state()` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:625-629`) returns
     `Some(composer.state.clone())` for the view's lifetime even when `self.inert` (`direct_agent/view.rs:653-669`) or
     `self.transcript.exited()` causes `DirectAgentView::composer()` (`direct_agent/view.rs:2336-2338`) to stop
     rendering the editor.
  4. Therefore, if an IME composition is active when the agent exits or the host disconnects (unmounting the composer so
     the user cannot even refocus it to commit/cancel) or when focus moves elsewhere without the platform unmarking
     text, `surface_is_composing` keeps returning `true` for the rest of the session's mount, blocking `DeleteSession`,
     `RenameSession`, `NewTerminalTab`, `CloseTerminalTab`, and `ShowKeyboardShortcuts` in
     `crates/gui/farhelm-gui/src/main_view.rs:182,354,381` until the user switches sessions.
  - **How to verify**: In a GPUI test (extending `crates/gui/farhelm-gui/src/terminal/set/tests.rs`), compose text via
    `editor.compose_for_test(Some("日本"), window, cx)`, move focus away or mark the direct agent exited/inert, and
    assert `SessionPane::surface_is_composing` returns `false` and `RenameSession`/`DeleteSession` work.
  - **Fix**: Mirror `AttachedTerminal::is_composing` by checking
    `editor.focus_handle(cx).is_focused(window) && editor.is_composing(window, cx)` in
    `SessionPane::surface_is_composing` (and returning `None` from `DirectAgentView::composer_state()` when
    `self.inert || self.transcript.exited()`).
- **possible_cover**: none
- **proposed_drop**: none

### Ended direct-agent surface contradicts R-40VYY on focus, leaves scroll-stop keys dead on landing, and disables Mac Edit->Copy outside the composer

Reviewer record `g20/f10` (finding); location:
crates/gui/farhelm-gui/src/direct_agent/view.rs:1762-1770,2804-2816,2915-2926;
crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:27-28,162-167 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: On an ended direct-agent session (or when focus is on the Transcript scroll stop),
arrow/PageUp/PageDown/Home/End keys do not scroll after clicking or selecting the session until the user presses
Shift+Tab, and on macOS the Edit → Copy menu item is disabled even when transcript rows are selected. **Details**:

1. **Focus & keyboard scrolling on an ended surface (`R-40VYY`, `R-N004A`, `R-7Q1B1`)**: `direct_agent/INTERNALS.md`
   R-40VYY states: "an inert or ended surface keeps none" (detail: "an ended one draws no editor, so neither keeps
   focus"). Yet in `direct_agent/view.rs:2804-2816`, an ended surface
   (`self.transcript.exited() == true, self.inert == false`) still calls
   `focus::track(scroller, &self.focus, OnPress::Focus)` inside `scroll_stop(...)`, while `forward_focus`
   (`view.rs:1762-1770`) returns early when `self.transcript.exited()` is true. Consequently, selecting or clicking an
   ended session leaves focus on `self.focus` (on `scroller`, a child of `scroll_stop`) rather than on `scroll_stop`'s
   own handle (`direct-agent-transcript-stop-focus`). Because `components::scroll_stop_on` (`components/mod.rs:707-712`,
   R-N004A) only handles scroll keys when `focused.is_focused(window)` is true on the stop's own handle,
   Up/Down/PageUp/PageDown/Home/End/Space do nothing until the user presses Shift+Tab.
2. **Mac Edit → Copy disabled outside the composer (`R-C65ZF`, `R-BKMZE`)**: On macOS, `Edit → Copy` dispatches
   `actions::CopyTerminalSelection` (`components/text_input.rs:725`), which `TextInput` translates to
   `gpui_component::input::Copy` (`text_input.rs:967-968`). `DirectAgentView::render` (`view.rs:2915-2926`) only
   registers `capture_action::<gpui_component::input::Copy>` and never handles `actions::CopyTerminalSelection`.
   Whenever the composer is not on the focused dispatch path (the agent has ended, or focus is on the Transcript scroll
   stop), GPUI disables `Edit → Copy` (R-C65ZF) even when rows are selected. **How to verify**: Inspect
   `view.rs:1762-1770,2804-2816,2915-2926`, `direct_agent/INTERNALS.md:27-28,162-167`, `components/mod.rs:667-714`, and
   `components/text_input.rs:717-730,967-968`. **Fix**: For (1), either forward focus from `self.focus` to the
   transcript scroll stop's owned `FocusHandle` (via `scroll_stop_on`) when `self.transcript.exited()` is true and
   update `R-40VYY` to state that an ended surface forwards home focus to the transcript scroll stop, or align the
   implementation with `R-40VYY`. For (2), also handle `actions::CopyTerminalSelection` on `DirectAgentView` (copying
   `selected_rows()` when not handled by an active composer text selection) so macOS `Edit → Copy` works when the
   Transcript scroll stop or an ended surface holds focus. **possible_cover**: none **proposed_drop**: none

### TextInput::on_escape_when_empty unconditionally swallows Escape when idle, breaking tooltip and focus-help dismissal (R-MJM9P, R-X7RG1)

Reviewer record `g22/l1` (finding); location: crates/gui/farhelm-gui/src/components/text_input.rs:1029-1040 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When the direct-agent prompt editor is focused and empty, pressing Escape never dismisses focus help (shown
when tabbing into the composer) or any showing hover tooltip, even when the agent is completely idle with nothing queued
and no turn running. **Details**:

- In `crates/gui/farhelm-gui/src/components/text_input.rs:1029-1040`, `TextInput::render` attaches a capture-phase
  listener for `input::Escape` whenever `on_escape_when_empty` is configured:
  ```rust
  wrapper.capture_action(move |_: &input::Escape, window, cx| {
      if state.text(cx).is_empty() {
          cx.stop_propagation();
          handler(window, cx);
      }
  })
  ```
- Unlike `on_vertical_if` (`text_input.rs:1085-1101`) and `on_paste` (`text_input.rs:1105-1115`), `on_escape_when_empty`
  accepts a `Fn(&mut Window, &mut App)` returning `()` and calls `cx.stop_propagation()` unconditionally whenever
  `state.text(cx).is_empty()`.
- In `crates/gui/farhelm-gui/src/direct_agent/view.rs:2345-2357`, the composer is given
  `HoverHelp::tooltip("Type a prompt for the agent: Enter sends it, Shift+Enter starts a new line")` and wires
  `.on_escape_when_empty(...)` to `DirectAgentView::escape` (`direct_agent/view.rs:1232-1237`).
- When `DirectAgentView` is idle (no queued prompt and no running turn) or disconnected (`!self.is_live()`),
  `DirectAgentView::escape` does nothing, yet `cx.stop_propagation()` has already stopped `input::Escape`. In GPUI's key
  dispatch (`vendor/gpui-pre/src/window.rs:6655-6668`), once a binding's action sets `cx.propagate_event = false`, GPUI
  stops iterating `match_result.bindings` and never dispatches `CONTEXT`'s `actions::Dismiss` binding (`actions.rs:500`)
  to `focus::root` (`focus.rs:941-945`) -> `layers::dismiss_top` (`layers.rs:1678`).
- Violates `crates/gui/farhelm-gui/src/layers/CONTRACT.md` R-MJM9P ("Escape with no layer open, or a press, puts focus
  help away until focus next lands") and R-X7RG1 ("Escape from a focused terminal goes to its program; otherwise it
  closes only the topmost layer" / tooltip when no layer is open).
- **Verification**: Source analysis of `text_input.rs:1029-1040`, `direct_agent/view.rs:1232-1237, 2345-2357`,
  `focus.rs:941-945`, `actions.rs:500`, `layers.rs:1678`, and `vendor/gpui-pre/src/window.rs:6655-6668`. Can be verified
  in a GPUI headless test by focusing the empty composer via keyboard (showing focus help) or hovering a control while
  the agent is idle, dispatching `escape`, and asserting `layers::shown_tooltip` clears.
- **Fix**: Change `on_escape_when_empty` (and `DirectAgentView::escape` / `cancel_turn`) to return `bool` indicating
  whether Escape actually dropped a queued prompt or sent `CancelTurn`, and call `cx.stop_propagation()` in
  `text_input.rs:1034` only when the handler returns `true`. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f13` (finding, duplicate), group `g20-gui-direct-agent-view-and-links`, findings log line 26
- `g22/f2` (finding, verified), group `g22-gui-terminal-chrome-and-files`, findings log line 11
- `g23/f4` (finding, duplicate), group `g23-gui-launcher-sessions-settings`, findings log line 9
- `g20/f10` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 20
- `g22/l1` (finding, verified), group `g22-gui-terminal-chrome-and-files`, findings log line 5

## Follow-up through f677bd92

After setup fails, a selection left in the hidden editor can block copying the visible transcript on a Mac.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### An invisible editor selection blocks Mac Copy after setup fails

Reviewer `ready/r22`, log line 60, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:2850-2852,3576-3582`

TLDR On a Mac, leaving draft text selected when the agent fails can make Copy stop recopying the selected transcript
lines, even with only the transcript visible.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:2850-2852 hides the composer on failure or loss while keeping
its state. :2216-2231 directs focus to the transcript. :3576-3582 suppresses the transcript's Copy whenever the stored
composer has a selection. components/text_input.rs:373-379 reads selected_range without considering focus. Pinned
gpui-base 0.9.1 src/input/base/state.rs:3564-3566,4012-4033 expressly retains selection on blur (“Do not cancel select,
when blur”). Tip view.rs:2198-2207 selects rows without touching the draft, :2338-2353,2970-2974,3733-3741 retain the
guard. Drag release still copies (:2235-2246) and Linux uses its own chord.

R-NZ6AQ GUI INTERNALS.md:414-420 and CONTRACT/direct-agents.md R-Z6HX9:181-195 concern what the selection copies. GUI
tests.rs:1992-2032 expects the Copy key to recopy a selection. Only prioritize a selection in a drawn editor. Check Mac
Copy after selecting draft text, setup failure, transcript drag and another clipboard write.

Bucket other, confirmed by local source only. No claim that hidden text is copied.

possible_cover editor selection precedence when visible, no express exception for a removed editor. proposed_drop false.
