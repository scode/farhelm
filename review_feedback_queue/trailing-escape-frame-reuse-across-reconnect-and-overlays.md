# escape_frame reuses shown state across supervisor-restart ID reuse, reconnect card, and inert veil

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

After a supervisor restart (where queued prompt IDs start from 1 again), a reconnect card clearing, or a host
unavailable scrim clearing, pressing Escape before the uncovered frame paints can retract a queued prompt you never saw
or cancel a running turn you never saw (borderline `high`/`other`).

## Details

Bucket: `high`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty (`high`/`other`): placed in `high` under the unattended bucketing rule because
`gui-direct-agent-view/f6` classified the unguarded Escape bypasses across reconnects and covering overlays as `high`
(`R-TS3VJ`/`R-DT3YT`/`R-DBDAA`), while `gui-direct-agent-tests/f1` classified supervisor-restart ID reuse alone as
`other` because Escape only retracts to the editor/history or cancels a turn without losing persisted user-owned work or
crossing a security boundary.

Partial coverage: `review_feedback_queue/trailing-parked-direct-agent-keeps-armed-state.md` already covers
`tab_hidden()` and `SessionPane::park` leaving `escape_frame` armed across tab/session switches. This item records the
uncovered remainder introduced or left open around `#5607`: missing connection identity across supervisor-restart queue
ID resets, `stream_changed()` never clearing `escape_frame`, and `render()` capturing `escape_frame` while covered by
`chrome::reconnect_card` or `chrome::inert_scrim`.

### escape_frame omits connection identity and stays armed behind reconnect_card and inert_scrim

Reviewer record `gui-direct-agent-view/f6` (finding, log line 13) and `gui-direct-agent-tests/f1` (finding, log line 1);
location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:5245-5247`.

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4`)
- Suggested bucket: `high` (`gui-direct-agent-view/f6`) / `other` (`gui-direct-agent-tests/f1`)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `trailing-parked-direct-agent-keeps-armed-state.md` covers the `tab_hidden()` / `SessionPane::park`
  sub-part; the connection-ID reuse, `stream_changed()`, `reconnecting()`, and `inert` sub-parts are uncovered.

In `crates/gui/farhelm-gui/src/direct_agent/view.rs:712-719, 5245-5247`, `EscTarget::Held(u64)` stores only the bare
supervisor queue ID and `render()` calls `self.escape_frame.capture(newest, (), window)` with `offer = ()`. In
`ActionFrame::capture` (`crates/gui/farhelm-gui/src/prompt.rs:1246-1261`), whenever
`last.0.value == data && *offered == offer`, the previous `ShownAction` (already `shown == true`) is reused without
waiting for `when_shown`.

Three uncovered `R-TS3VJ` / `R-DT3YT` / `R-DBDAA` bypasses follow:

1. Supervisor restart ID reuse: after a supervisor restart, host-assigned queue IDs start from 1 again (`R-ACCKR`, noted
   at `view.rs:2165`). Because `self.escape_frame` is never cleared in `stream_changed()` (`view.rs:2157-2175`) or on
   `DirectAgentOutput::Snapshot` (`view.rs:1746-1766`, where `self.connection += 1`), if connection 1 presented
   `Some(EscTarget::Held(1))` (prompt A) and connection 2's snapshot has a different newest prompt B at ID 1,
   `ActionFrame::capture` reuses `shown == true`. When GPUI redraws the dirty view to dispatch an Escape keystroke that
   arrived before connection 2's frame was presented, `escape()` (`view.rs:2597-2619`) retracts unseen prompt B.
2. Reconnect card covering the transcript (`view.rs:5166-5172, 5245-5247`): while `self.reconnecting()` is true
   (`chrome::reconnect_card` covering the pane at line 5555), `render()` still calls
   `self.escape_frame.capture(newest, (), window)` instead of clearing `escape_frame`, and `stream_changed()` never
   clears it. If `escape_frame` held `Some(None)` before disconnect (or captured it behind the reconnect card), and the
   new connection comes live with `held == []` and a running turn, `capture(None, (), window)` reuses `shown == true`,
   letting Escape cancel an unseen turn before the reattached transcript is presented.
3. Inert scrim (`view.rs:1215-1233, 5245-5247`): `set_inert(true)` never clears `self.escape_frame`, and `render()`
   continues capturing `escape_frame` while `self.inert` is true (`chrome::inert_scrim` at line 5556). When the surface
   leaves inert, `escape_frame` can still carry `shown == true` on `None` or a matching `Held(id)` before the uncovered
   frame is presented.

Test gap (`gui-direct-agent-tests/f1`): `escape_takes_back_only_the_newest_prompt_on_screen` (`tests.rs:876`) only tests
a live `QueueUpdated` on one connection, and `a_retraction_cut_off_by_a_reconnect_settles_against_the_snapshot`
(`tests.rs:1649`) reconnects with the same text at ID 1 and presents a frame before sending keys.

How to verify: inspect `view.rs:1215-1233, 1746-1766, 2157-2175, 2597-2619, 5166-5247` and `prompt.rs:1246-1261`, or add
GPUI tests verifying Escape before the first presented frame after (a) a reconnect reusing ID 1 for a different prompt,
(b) `Reconnecting` -> `Attached` with a running turn, and (c) `set_inert(true)` -> `set_inert(false)`.

Fix: pass `self.connection` as the `offer` to `self.escape_frame.capture(newest, self.connection, window)`, clear
`self.escape_frame.clear()` in `stream_changed()`, `set_inert(true)`, and `render()` whenever
`self.inert || self.reconnecting() || !self.live` (and coordinate `tab_hidden()` / `SessionPane::park` with
`trailing-parked-direct-agent-keeps-armed-state.md`).

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-direct-agent-view/f6` (finding), group `gui-direct-agent-view`, findings log line 13
- `gui-direct-agent-tests/f1` (finding, duplicate), group `gui-direct-agent-tests`, findings log line 1
