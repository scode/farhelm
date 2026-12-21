# Live turn superseded during session/load completion or journal catch-up omits finished_at_ms

Reviewed commit: 3fc1d8c73f54a3559f3d4eb6d48d6d753c4516f9

## TLDR

When a mid-turn-capable agent (such as Antigravity (ACP)) finishes loading a conversation or catches up on replayed
journal output and immediately sends two or more waiting prompts (or an initial prompt plus a queued prompt), the first
turn starts live and is immediately superseded live, but its finish time is left absent so no elapsed duration is shown
for it.

## Details

Bucket: `other`. Narrow edge case leaving a 0:00 superseded turn's duration omitted instead of `0:00`; no security,
data-loss, or major UX impact.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `AcpDriver::end_turn` reads `out.event_time` instead of `now_ms` on `TurnEnd::Superseded`

Reviewer record `direct-agent-timing-backend/f2` (finding, log line 4); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3063-3069`.

- Reviewed commit: `3fc1d8c73f54a3559f3d4eb6d48d6d753c4516f9`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/farhelm-supervisor/src/direct_agent/acp.rs` at commit `3fc1d8c73f54a3559f3d4eb6d48d6d753c4516f9`:

1. At `AcpDriver::on_line` (line 4203), `self.omit_replay_time(out)` clears `out.event_time` to `None` whenever
   `self.loading()` is true, including on the step that receives the `session/load` response itself. Similarly, during
   journal catch-up (`self.offset <= self.replay_end`), `Core::output_effects`
   (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1076-1081`) supplies `Effects::default()` with
   `event_time: None`.
2. When that step transitions to `Phase::Ready` (lines 2136-2137 or 2150-2152) or finishes a replayed turn (`end_turn`
   with `TurnEnd::Over`, line 3071) and dispatches waiting prompts via `send_prompt` / `send_queued`, each prompt is
   sent live at `now_ms` and emits `TurnStarted { turn, started_at_ms: now_ms }` (lines 2954-2957), per `R-6A50T` ("A
   prompt actually sent during catch-up still starts a live turn").
3. When the agent supports mid-turn prompts (`mid_turn_prompts: true`, such as Antigravity (ACP)) and at least two
   prompts dispatch in that step (for example, an initial prompt plus a prompt queued while starting, or two prompts
   queued behind a replayed turn finish or during `session/load`), the second `send_prompt` call supersedes the
   just-started live turn via `self.end_turn(StopReason::EndTurn, TurnEnd::Superseded, now_ms, out)` (line 2938).
4. In `end_turn` (lines 3063-3069), `TurnFinished.finished_at_ms` is computed as
   `out.event_time.filter(|_| !turn.uncertain)`. Because `out.event_time` is `None`, the just-started live turn receives
   `finished_at_ms: None` instead of `Some(now_ms)` (when `now_ms != 0`), omitting its `0:00` duration.

All callers of `send_prompt` (lines 2151, 3022, 4303) dispatch prompts live at `now_ms`, and every call to
`end_turn(..., TurnEnd::Superseded, ...)` on a non-uncertain turn (`!turn.uncertain`) is a live supersession (any
pre-existing turn active across a replayed `on_gap` is marked `turn.uncertain = true` at line 4518 before `send_queued`
at line 4530, so `!turn.uncertain` still withholds its finish time per `R-MG4R6`).

Fix: In `AcpDriver::end_turn` (line 3068), when `how == TurnEnd::Superseded`, use `(now_ms != 0).then_some(now_ms)`
instead of `out.event_time` (still gated by `.filter(|_| !turn.uncertain)`), matching `Effects::observed(now_ms)` and
`send_prompt`'s live dispatch time.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-timing-backend/f2` (finding), group `direct-agent-timing-backend`, findings log line 4
