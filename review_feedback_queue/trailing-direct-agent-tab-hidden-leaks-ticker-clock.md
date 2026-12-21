# Hiding or parking a direct-agent surface leaves its ticker clock running indefinitely

Reviewed commit: 46136a0266caba9b8eab18e0060eca3caf4f7447

## TLDR

When you switch from a direct-agent tab to a shell tab (or switch to another session while the direct-agent surface is
parked for an in-flight prompt or unsent-prompt note), the hidden direct-agent surface never releases its ticker clock.
Even if voice dictation was cancelled on tab switch or the active turn, tool, or approval finishes while hidden, the app
keeps the shared 1-second (or 30-second) ticker loop running and notifying the hidden view indefinitely.

## Details

Bucket: `other`. No security or data-loss impact; background 1 Hz timer wakeups and hidden entity notifications degrade
CPU/battery efficiency and break `R-F20D9`/`R-43P5B`'s intent that clocks run only while shown.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::tab_hidden` does not clear `self.clock`

Reviewer record `direct-agent-timing-gui/f1` (finding, log line 15); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:1705`.

- Reviewed commit: `46136a0266caba9b8eab18e0060eca3caf4f7447`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In commit `46136a0266caba9b8eab18e0060eca3caf4f7447` (`#5858`), `DirectAgentView` expanded `self.clock`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:1524, 6701-6710`) to hold the single shared `ticker::Clock` for reply
ages (30 s), live turn/tool/approval counts (1 s), and listening voice dictation (1 s, lent to
`voice::overlay::indicator` via `Placement::AboveComposer { clock: Some(clock), .. }` at `view.rs:7032-7036` instead of
`voice/overlay.rs`'s `window.use_keyed_state("voice-seconds", ...)` which dropped automatically when undrawn).

`self.clock` is updated only in `DirectAgentView::render()` (`view.rs:6701-6710`) and cleared in
`DirectAgentView::retire()` (`view.rs:2857`). `DirectAgentView::tab_hidden()` (`view.rs:1705-1709`), called by
`TerminalSet` when switching to a shell tab (`crates/gui/farhelm-gui/src/terminal/set.rs:1494`) and by `SessionPane`
when parking the surface (`crates/gui/farhelm-gui/src/session_pane.rs:697`), does not clear `self.clock`:

```rust
pub(crate) fn tab_hidden(&mut self, cx: &mut Context<Self>) {
    self.cancel_voice(cx);
    self.cancel_gesture(cx);
    self.links.drawn(Vec::new(), cx);
}
```

Because an unmounted/hidden `DirectAgentView` is not rendered while a shell tab is active or while parked:

1. Starting dictation on a direct-agent surface (switching `self.clock` to `Cadence::Seconds`) and switching to a shell
   tab cancels dictation via `tab_hidden()`, yet `self.clock` stays subscribed to `ticker::every_second(cx)` for as long
   as the user stays on the shell tab (even in an inactive window, per `R-43P5B`).
2. If a running turn, tool, or approval finishes while the user is on a shell tab or parked on another session,
   `self.clock` stays on `ticker::every_second(cx)` indefinitely instead of downgrading to `Ages` or `None`.
3. Even for an idle direct-agent session with a completed reply, switching to a shell tab or parking keeps
   `ticker::clock(cx)` (30 s) subscribed while nothing is drawn.
4. For parked surfaces, `SessionPane` also holds `cx.observe(&view, ...)`
   (`crates/gui/farhelm-gui/src/session_pane.rs:703-708`), so each `clock_tick`
   (`crates/gui/farhelm-gui/src/ticker.rs:582-596`) fires `cx.notify(view)` and wakes the observer on every tick.

This regresses `voice/overlay.rs:78-79` ("The clocks we start live exactly as long as their elements are drawn.
Switching tabs can park the owner without ever rendering it again.") and contradicts `R-F20D9` / `ticker.rs:475`.

How to verify: In a `direct_agent/tests.rs` GPUI test, show a listening recording (or a running turn/tool, or a dated
reply), assert `h.clock_handles()` is `(1, 0)` (or `(0, 1)`), call `view.update(cx, DirectAgentView::tab_hidden)`
without rendering `view` again, and check `h.clock_handles()`: it stays `(1, 0)` (or `(0, 1)`) instead of `(0, 0)`.

Fix: Set `self.clock = None;` (and `self.spinner = None;`) in `DirectAgentView::tab_hidden`. Returning to the
direct-agent tab or unparking runs `render()`, which reads `ticker::wall_now(cx)` and re-acquires the exact `Cadence`
handle needed.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-timing-gui/f1` (finding), group `direct-agent-timing-gui`, findings log line 15
