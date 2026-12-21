# Disconnected, detached, refused, or fault-stopped direct-agent surfaces keep ticking timers at 1 Hz

Reviewed commit: 46136a0266caba9b8eab18e0060eca3caf4f7447

## TLDR

When a direct-agent stream stops on a red error or detach banner (for example after a stream protocol fault, a stalled
detach, or a refused connection), the surface keeps counting turn elapsed time, open tool elapsed time, and pending
approval wait time upward every second forever, even though it can no longer learn when that work ends. While
automatically reconnecting (including behind an unreachable-host card), the turn header switches to `connecting…`, yet
open tool and approval wait timers below it still keep ticking every second.

## Details

Bucket: `other`. Reviewer noted it could move to `high` if long-lived disconnected or detached direct-agent sessions
with open turns, tools, or approvals are common; no security or data-loss impact.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView` gates live work/approval timers on `!self.retired` instead of `self.is_live()`

Reviewer record `direct-agent-timing-gui/l5` (finding, log line 16); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:6588`.

- Reviewed commit: `46136a0266caba9b8eab18e0060eca3caf4f7447`
- Suggested bucket: `other` (reviewer noted "could move to high if long-lived disconnected/detached direct-agent
  sessions with open turns, tools, or approvals are common")
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/gui/farhelm-gui/src/direct_agent/view.rs` at commit `46136a0266caba9b8eab18e0060eca3caf4f7447`, live-count
suppression checks only `self.retired` instead of `self.is_live()` (`self.live && self.fault.is_none() && !self.retired`
at `view.rs:1772-1774`):

1. `view.rs:6588-6592`: `self.drawn_at` is set to `UNIX_EPOCH` only when `self.retired` is `true`, and otherwise uses
   `ticker::wall_now(cx)`. The comment at lines 6586-6587 says a retired view can no longer learn when a tool ends; the
   same holds whenever the stream is stopped or disconnected (`!self.is_live()`).
2. `view.rs:5576-5625` (`header_state`): `let connecting = !self.live && !self.retired && self.status_line().is_none();`
   (`view.rs:5576`). When the stream stops on a red band (`self.fault.is_some()`, `StreamState::Detached`,
   `StreamState::Refused`, or `StreamState::Closed`, per `crates/gui/farhelm-gui/src/terminal/chrome.rs:142-182`),
   `self.status_line()` is `Some(...)`, so `connecting` is `false`. Because `self.retired` is also `false`,
   `header_state()` falls through to `self.transcript.turn()` and keeps computing
   `elapsed(turn.started_at_ms, self.drawn_at)` at `view.rs:5621`.
3. `view.rs:6634-6639`: `wait` (the pending permission request's `waiting m:ss` in `ask_bar`) checks only
   `.filter(|_| !self.retired)`, so it keeps rendering and ticking during both stopped-stream red bands and automatic
   reconnection.
4. `view.rs:6660-6670` and `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1503-1511`: `Timing::ToolStarted(ms)`
   is suppressed in `transcript.rs` only on `exited || Failed || SessionLost` and in `view.rs` only via `self.retired`,
   so open tool drawers keep ticking at 1 Hz (and `copy_selection` at `view.rs:4882` copies the stale ever-increasing
   count) in every non-live state, including while reconnecting behind an unreachable-host veil (`self.inert == true`)
   or stopped on a detach/refusal/fault banner.
5. `view.rs:6704-6713`: `cadence` is gated only by `.filter(|_| !self.retired)`, keeping the view subscribed to
   `ticker::every_second(cx)` and redrawing every second indefinitely (even in inactive windows, per `R-43P5B`) while
   detached, refused, or fault-stopped.

Voice-overlay interaction checked: `stream_changed` (`view.rs:2732`), `fail` (`view.rs:2784`), and `set_inert(true)`
(`view.rs:1724`) all call `self.cancel_voice(cx)`, and `voice_ready` (`view.rs:4443`) requires
`self.is_live() && !self.inert`, so this does not create a double-clock with `voice::overlay::indicator` (the separate
hidden/parked tab clock leak is recorded in `trailing-direct-agent-tab-hidden-leaks-ticker-clock.md`).

Caveat: Completed reply blocks (`Timing::Reply`) represent past completed observations whose relative ages remain
accurate even while disconnected (until retired, where `R-F20D9` drops all clocks). Only live open spans
(`header.running` elapsed clock, approval `wait`, and `Timing::ToolStarted`) depend on the stream being live to know
they have not ended.

How to verify: In a `direct_agent/tests.rs` GPUI test, attach a snapshot with an active turn, a running timed tool, and
a timed pending permission request; move the stream to `StreamState::Detached` (or `StreamState::Reconnecting`, or call
`fail`), advance the clock by 5 seconds, and check `clock_handles()` and painted/copied text: `clock_handles()` stays
`(1, 0)` and elapsed counts keep advancing.

Fix: Gate live work/approval counts (`header_state` running clock, `wait`, and `Timing::ToolStarted` rendering/copying)
on `self.is_live()` (in addition to `!self.retired`), while keeping `self.drawn_at` available for `Timing::Reply` ages
unless `self.retired` (or decide explicitly with `R-F20D9` if stopped views should omit reply ages too).

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-timing-gui/l5` (finding), group `direct-agent-timing-gui`, findings log line 16
