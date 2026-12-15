# clear_undelivered emits QueueUpdated after warnings, leaving expected_dispatch armed

Reviewed commit: fd420b4433d26e7b688db05d842c1979532731c4

## TLDR

When a `/clear` fails because the agent stopped reading its input while exactly one prompt was queued, retrying that
same prompt can leave it stuck as `sending…` in the desktop app even after the agent accepts it, and sending another
prompt later falsely hands the already-accepted prompt back as refused.

## Details

Bucket: `other`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### AcpDriver::drop_queued emits QueueUpdated last, arming DirectAgentView::expected_dispatch after clear_undelivered

Reviewer record `supervisor-queue-proto-core/f1` (finding, log line 2) and `gui-direct-agent-view/l2` (finding, log line
12); location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:1429` and
`crates/gui/farhelm-gui/src/direct_agent/view.rs:1653-1682,1844-1860`.

- Reviewed commit: `fd420b4433d26e7b688db05d842c1979532731c4` (introduced across `e0c4ef38` and `e763e733`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/farhelm-supervisor/src/direct_agent/acp.rs:1429-1444`, `AcpDriver::drop_queued` emits one
`NoticeKind::Warning` per dropped prompt first and calls `self.queue_changed(None, out)`
(`DirectAgentOutput::QueueUpdated { prompts: [], retracted: None }`) last (matching the order written into `R-ACCKR` at
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1120`). Unlike `fail` and `on_end`,
`AcpDriver::clear_undelivered` (`acp.rs:2499-2525`, invoked from `Core::lost` at `runtime.rs:1837-1861`) transitions
`self.state.phase` from `Phase::Clearing` back to `Phase::Ready` (so `DriverPhase` remains `Ready` and no `PhaseChanged`
event is emitted) and calls `self.drop_queued(...)` as its final action.

Because `QueueUpdated` is the last event of that step, if exactly one prompt `P` was held before the drop,
`DirectAgentView::queue_updated` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1855-1860`) sees `(None, [only])`
matching `before.first()` and arms `self.expected_dispatch = Some((P.text, P.attachments))`. No further event arrives to
clear `expected_dispatch` (`view.rs:1653-1665`). When the user retries `P`, `AcpDriver` (`acp.rs:3741, 2559`) accepts it
and emits `UserPrompt(P)` + `TurnStarted`. `DirectAgentView::output` (`view.rs:1653-1676`) matches `expected_dispatch`,
sets `dispatched = true`, and skips `settle_in_flight(text, attachments)`, leaving `P` stuck in `self.in_flight` as
`sending…`.

GUI nuances (`gui-direct-agent-view/l2`, log line 12):

1. Right after `clear_undelivered` (which occurs from idle `Phase::Clearing`), `takes_prompt_now()`
   (`view.rs:2309-2319`) returns `true`, so `P` enters `in_flight` with `queued: false` (it does not block empty-editor
   Escape unless sent with `queued: true`).
2. On a non-mid-turn agent, the stuck `P` keeps `!self.in_flight.is_empty()` true in `takes_prompt_now()`
   (`view.rs:2318`), so a subsequent prompt `P2` is marked `queued: true`, and once `P2` settles, `settle_in_flight`
   (`view.rs:1793-1806`) falsely classifies the already-echoed `P` as `HandedBack::Refused` and hands `P` back into the
   editor or prompt history.

(`acp.rs:2618` `send_queued` on `!conversation_fits()` also calls `drop_queued` last in `Phase::Ready`, though
subsequent `SendPrompt` calls are refused there; fixing `drop_queued` covers it as well.)

How to verify: inspect `acp.rs:1429-1444, 2499-2525`, `runtime.rs:1837-1861`, and `view.rs:1653-1682, 1844-1860`; or in
a GUI test deliver `Notice` then `QueueUpdated { prompts: [], retracted: None }` while one prompt `P` is held in
`Ready`, send `P`, deliver `UserPrompt(P)` + `TurnStarted`, and observe `P` remaining in `self.in_flight`.

Fix: emit `self.queue_changed(None, out)` before the drop warning notices in `AcpDriver::drop_queued` (matching
`AcpDriver::clear` at `acp.rs:2256-2266`, and updating `R-ACCKR`'s ordering note), or carry an explicit dispatch/removal
reason on `QueueUpdated` so viewers do not infer dispatch from single-head removal plus absence of a trailing event.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `supervisor-queue-proto-core/f1` (finding), group `supervisor-queue-proto-core`, findings log line 2
- `gui-direct-agent-view/l2` (finding, duplicate), group `gui-direct-agent-view`, findings log line 12
