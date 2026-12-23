# DirectAgentOutput::OutputGap does not end Sending on an idle direct agent

Reviewed commit: a92aff981c0eae5ddd4bdd2aadca8099be0674b3

## TLDR

If the agent host drops buffered output while a ready direct agent is idle and a prompt is still on its way, the pinned
activity line keeps spinning as `Sending` across the output gap instead of dropping back to `● Ready`, contradicting the
guarantee that the activity line makes no claim of current activity across missing output.

## Details

Bucket: `other` (stale `Sending` activity indicator and 4 Hz spinner continuing across missing output on an idle agent
until a later event or reconnect; no security or data-loss impact).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`). Source and contract analysis only.

Updated 2026-12-23: a refusal now names its prompt, so of the notices only `OutputLost` still ends `Sending`, and the
test below was renamed. The gap is unchanged; the fix is to match `OutputGap` beside `OutputLost`.

### `DirectAgentView::output` omits `OutputGap` from the `in_flight.warned` arm

Reviewer record `direct-agent-activity-and-spinner/l3` (finding, closed from lead at log line 5); locations:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2398-2410`,
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:514-515`, and
`crates/gui/farhelm-gui/src/direct_agent/tests.rs:24358-24395` (commit `a92aff981c0eae5ddd4bdd2aadca8099be0674b3`, still
present at `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`).

- Reviewed commit: `a92aff981c0eae5ddd4bdd2aadca8099be0674b3` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source and contract analysis only; not executed in tests.

In `crates/gui/farhelm-gui/src/direct_agent/view.rs:2398-2410`, `DirectAgentView::output` sets `in_flight.warned = true`
(which ends `Sending` in `prompt_on_its_way()` at `view.rs:3094-3102`) only on
`DirectAgentOutput::Notice { kind: NoticeKind::Warning | NoticeKind::Error | NoticeKind::OutputLost, .. }`. It omits
`DirectAgentOutput::OutputGap { .. }`, even though its own comment at `view.rs:2400-2401` states: "Lost output counts
too: after a gap the line claims only what new evidence shows (R-F20D9)."

On the supervisor side, a journal gap emits `DirectAgentOutput::OutputGap { omitted: None }`
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1171`) and calls `self.driver.on_gap(...)`. In
`crates/farhelm-supervisor/src/direct_agent/acp.rs:4729-4739`, `on_gap` emits `NoticeKind::OutputLost` and
`TurnUncertain` only when `self.state.turn.is_some()`. When the agent is ready and idle (`self.state.turn` is `None`,
with no pending permissions or setting changes) — the exact state in which `Sending` is displayed — `on_gap` emits no
`OutputLost`, `Warning`, or `Error` notice, so viewers receive only `DirectAgentOutput::OutputGap { omitted: None }`.

Because `DirectAgentOutput::OutputGap` is ignored in `view.rs:2403-2410`, `in_flight.warned` stays `false`,
`prompt_on_its_way()` stays `true`, and the activity line keeps showing and animating `Sending` across missing output,
violating `CONTRACT/direct-agents.md:144-145` (`R-P2FZ3`: "carries no claim of current activity across missing output
(R-F20D9)"). By contrast, `Transcript::add` (`direct_agent/transcript.rs:664,926-933`) already handles
`DirectAgentOutput::OutputGap { .. }` alongside `NoticeKind::OutputLost`.

The same omission appears in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:514-515` (`R-F20D9` mentions only "A
live warning or error notice (`OutputLost` included)" for `Sending`, whereas lines 501-502 above explicitly include "An
output gap or other lost-continuity signal (`OutputLost`, `TurnUncertain`, R-MG4R6)") and in
`crates/gui/farhelm-gui/src/direct_agent/tests.rs:24358-24395`
(`only_lost_output_ends_sending_for_an_unsettled_prompt`), which loops only over `NoticeKind` variants and never
delivers `DirectAgentOutput::OutputGap`.

How to verify: Submit a prompt to an idle ready direct agent in `direct_agent/tests.rs`, deliver
`DirectAgentOutput::OutputGap { omitted: None }` before `UserPrompt`/`TurnStarted`, and observe that `ACTIVITY_LINE_ID`
still renders `Sending` with an active `dots` handle.

Fix: Match `DirectAgentOutput::OutputGap { .. }` alongside `Notice { kind: Warning | Error | OutputLost, .. }` in
`view.rs:2403-2410` so `in_flight.warned` becomes `true` on an output gap, align `R-F20D9` at
`direct_agent/CONTRACT.md:514-515` to include output gaps (`OutputGap`), and add an `OutputGap` case to
`only_lost_output_ends_sending_for_an_unsettled_prompt`.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `direct-agent-activity-and-spinner/l3` (finding, closed from lead), group `direct-agent-activity-and-spinner`,
  findings log line 5
