# Fix direct-agent ACP protocol parsing, stream sizing, link loss, and startup failures

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `direct-agent-runtime-stability`
- Dependencies: none (`agent-launch-and-mode.md` already landed on `main`).

## The goal

Execute the 10 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/direct-agent-runtime-stability/01-direct-agent-unbounded-error`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-unbounded-error-breaks-listing.md`
   (`review_feedback_queue/trailing-direct-agent-unbounded-error-breaks-listing.md`)
2. PR 02 (`plan/direct-agent-runtime-stability/02-direct-agent-turn-end`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-turn-end-strands-pending-ask.md`
   (`review_feedback_queue/trailing-direct-agent-turn-end-strands-pending-ask.md`)
3. PR 03 (`plan/direct-agent-runtime-stability/03-direct-agent-connects-before`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-connects-before-journal-replay.md`
   (`review_feedback_queue/trailing-direct-agent-connects-before-journal-replay.md`)
4. PR 04 (`plan/direct-agent-runtime-stability/04-direct-agent-gap-before`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-gap-before-begin-fails-startup.md`
   (`review_feedback_queue/trailing-direct-agent-gap-before-begin-fails-startup.md`)
5. PR 05 (`plan/direct-agent-runtime-stability/05-direct-agent-unavailable-link`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-unavailable-link-serves-stale-state.md`
   (`review_feedback_queue/trailing-direct-agent-unavailable-link-serves-stale-state.md`)
6. PR 06 (`plan/direct-agent-runtime-stability/06-direct-agent-gone-host`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-gone-host-leaves-viewers-stuck.md`
   (`review_feedback_queue/trailing-direct-agent-gone-host-leaves-viewers-stuck.md`)
7. PR 07 (`plan/direct-agent-runtime-stability/07-direct-agent-unbounded-live`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-unbounded-live-events-detach-viewers.md`
   (`review_feedback_queue/trailing-direct-agent-unbounded-live-events-detach-viewers.md`)
8. PR 08 (`plan/direct-agent-runtime-stability/08-startup-write-discarded`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-startup-write-discarded.md` (`review_feedback_queue/trailing-startup-write-discarded.md`)
9. PR 09 (`plan/direct-agent-runtime-stability/09-direct-agent-acp-protocol`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-acp-protocol-parsing-and-limits.md`
   (`review_feedback_queue/trailing-direct-agent-acp-protocol-parsing-and-limits.md`)
10. PR 10 (`plan/direct-agent-runtime-stability/10-direct-agent-core-edge`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-direct-agent-core-edge-cases.md` (`review_feedback_queue/trailing-direct-agent-core-edge-cases.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **For deferring reasoning-effort setup until after a model switch finishes, should we reuse the current
  saved-checkpoint format or bump the format version?** Settled choice: Reuse the existing step representation in the
  current checkpoint format (no format bump or extra permanent fixtures) Context: When a direct agent starts with both a
  model and an effort setting, applying effort before the model change finishes can lose the effort choice. Tracking
  that two-step setup in saved checkpoints can either reuse an existing step field in the current checkpoint format
  (zero format bump; if an older supervisor ever reads a mid-startup checkpoint it falls back to ID-only matching) or
  bump the checkpoint format version with a new set of permanent compatibility fixtures.
- **Should this plan also wait for the in-flight permission-request and clear-and-restart plans?** Settled choice: Keep
  only the agent-launch-and-mode dependency so it starts sooner, and let the landing monitor's careful rebase handle any
  file overlap Context: Right now this plan waits only on agent-launch-and-mode. It touches some of the same
  direct-agent runtime files as permission-request-integrity and clear-and-restart.
- **Post-`permission-request-integrity` adjustments (maintainer review, 2026-12-13):** `permission-request-integrity`
  (#5354–#5426) has now landed on `main` and introduced checkpoint format 3 (`FORMAT_V3`), tool-call ID validation on
  restore, and `transcript::cut_to_fit` (which currently restores oversized `SessionMetaUpdated` and `PlanUpdated`
  events whole until this plan bounds them). Accordingly:
  1. PR 09's settled choice remains reusing the current checkpoint format (now **Format 3**) with no bump; if PR 09 ever
     needs a new checkpoint format, bump to **Format 4 (`FORMAT_V4`)** while keeping formats 1, 2, and 3 readable with
     their existing golden blobs untouched.
  2. PR 09 drops the duplicate tool-call ID validation step in `AcpDriver::restore()` (already enforced on `main` by
     `permission-request-integrity`) while keeping the rest of `[g13/f7]` (`next_id`/`next_turn`/`next_permission`
     overflow guards and `unhandled`/`requests`/`startup` string bounds).
  3. When PR 07 bounds `SessionMetaUpdated` and `PlanUpdated` in `fit_event()`, it must also return `true` for both in
     `crates/farhelm-supervisor/src/direct_agent/transcript.rs::cut_to_fit` so `checkpoint::restore_events` holds both
     to `MAX_EVENT_BYTES` on restore (and update the matching supervisor checkpoint rule and restore test).

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-direct-agent-unbounded-error-breaks-listing.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6). In crates/farhelm-supervisor/src/direct_agent/acp.rs:1727-1737
  (`AcpDriver::on_response`), the `Call::Initialize` and `Call::NewSession` error arms pass the agent's JSON-RPC error
  `message` verbatim into `self.fail(...)` without clamping, unlike `Call::NewConversation` (1744), `Call::LoadSession`
  (1757), `Call::ResumeSession` (1768, 1785), `Call::SetMode` (1819), and `Call::SetConfig` (1873) which use
  `clamp_label` (1024 B), and `Call::Prompt` (1798) which uses `clamp_text(&message, 4096)`. `AcpDriver::fail`
  (acp.rs:752-760) stores the untruncated string in `Phase::Failed { detail }`, and `AcpDriver::restore`
  (acp.rs:621-715) does not bound `Phase::Failed { detail }` either (whereas `checkpoint::decode_body` at
  checkpoint.rs:414-416 clamps `runtime.error` via `clamp_label`). Because stdout lines can be up to `MAX_PARTIAL` (4
  MiB, checkpoint.rs:85), a multi-megabyte error message (especially with JSON escaping expansion, or combined across
  sessions) flows verbatim through `Core::status()` (runtime.rs:1290-1297) -> `service::status::session_status()`
  (status.rs:248-255) -> `service::listing::list_all()` (listing.rs:132-138) -> `list_reply()` (handlers.rs:637-645).
  When the encoded `ControlMsg::SessionList` exceeds `MAX_FRAME_LEN` (8 MiB, R-069ZK), `reply_frame`
  (connection.rs:1100-1118) replaces the entire listing with `ControlMsg::Error { kind: ErrorKind::Internal }` per
  R-17MFR, breaking session listing for the whole host until the session is removed or replaced. Both reviewer records
  (`g13/f4` and cross-group confirmation `g17/c8`) hold. Not covered by any queued plan, BUGS.md, or FILTER.md (failure
  persists until deletion/replacement). No spec rule mandates the exact cap (1024 B vs 4096 B), so this is
  needs_decision.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Every other error path in the same protocol handler already
  clamps error text; clamping the two missed startup error paths and checkpoint restore is a tiny, low-risk fix that
  closes a host-wide listing outage.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Clamp the JSON-RPC error `message` in both `(Call::Initialize, Err(message))` and
  `(Call::NewSession, Err(message))` in `crates/farhelm-supervisor/src/direct_agent/acp.rs` (matching the existing
  `clamp_label` or `clamp_text` convention used by the other RPC error arms), and clamp `Phase::Failed { detail }` in
  `AcpDriver::restore()` so restored checkpoints are bounded too. Add unit tests verifying oversized `initialize` and
  `session/new` errors and restored `Phase::Failed` details are clipped. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-direct-agent-turn-end-strands-pending-ask.md`

- Outcome: `fix code`.
- Assessment: All 3 sub-items confirmed on current main (04a8d5a6): 1. Main finding (`g13/l1` — turn end leaves pending
  permissions stuck): Confirmed. `AcpDriver::end_turn` (crates/farhelm-supervisor/src/direct_agent/acp.rs:1650-1677)
  clears `self.state.turn`, cancels open tools, and calls `send_queued`, but never clears or withdraws
  `self.state.permissions`. `AcpDriver::on_input(DirectAgentInput::CancelTurn)` (acp.rs:2292-2310) returns `Ok(())`
  immediately if `self.state.turn` is `None`. `Core::status()` (runtime.rs:1299) sets
  `waiting: !view.pending_permissions.is_empty()` regardless of `turn`, leaving the session permanently
  `SessionStatus::Waiting` and causing `prompt_direct_agent` (service/core.rs:2359-2365) to refuse deliveries. Triggered
  cleanly when `CancelTurn` races an in-flight `session/request_permission` and the agent answers `session/prompt` with
  `cancelled`, or if the agent times out/aborts a permission request and finishes the turn. 2. Follow-up (`send/s2` —
  held prompt sent while permission pending and no turn open): Confirmed. `AcpDriver::takes_prompt_now`
  (acp.rs:1633-1635) returns `self.state.phase == Phase::Ready && (self.state.turn.is_none() || self.mid_turn_open())`.
  Because `self.state.permissions.is_empty()` is only checked inside `mid_turn_open()` (acp.rs:1620-1628), whenever
  `self.state.turn.is_none()` (including right inside `end_turn` when a permission request survived the turn),
  `takes_prompt_now()` short-circuits to `true` and immediately dispatches queued or incoming prompts while a permission
  request is still pending, contradicting `CONTRACT/harness-antigravity.md` R-7SXR6 ("While a permission request is
  pending, a prompt waits as for any agent"). 3. Follow-up (`send/s26` — permission request arriving after cancel_sent
  keeps turn waiting): Confirmed. `AcpDriver::on_request` (acp.rs:1927-1954) admits `session/request_permission` without
  checking `self.state.turn.as_ref().is_some_and(|t| t.cancel_sent)`. Combined with early interrupt in
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:1603-1625`, a question already written by the agent before it reads
  `session/cancel` lands in `self.state.permissions`, keeping the cancelled turn in `Waiting` until a second Esc/Ctrl+C
  (or forever if the turn finishes first per `g13/l1`). Note: `R-HCKBW` (direct_agent/CONTRACT.md:632-633) says a second
  cancel answers any permission request pending then, so auto-cancelling on `cancel_sent` vs settling at `end_turn` (and
  whether an agent can legitimately ask outside a turn, and whether `end_turn` sends a cancelled RPC reply or resolves
  locally) involves design choices. Not covered by `plans/queue/permission-request-integrity.md` (its 9 PRs cover tool
  identity, truncation, keyboard guards, stale shortcuts, multiline titles, history trim, checkpoint details, and
  cross-run tool lookup), BUGS.md, or FILTER.md (persisting stuck Waiting state is excluded from the rare-glitch and
  sub-second-race filters).
- Decision: Accepted Q1 per-item recommendation (`fix code`: The three issues stem from the same missing checks in the
  direct-agent turn/permission state machine and can be fixed cleanly together so sessions never strand stale Waiting
  prompts or send prompts past pending asks.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update `crates/farhelm-supervisor/src/direct_agent/acp.rs` so that: (1) `takes_prompt_now()`
  requires `self.state.permissions.is_empty()` whether or not a turn is open (matching R-7SXR6 / R-S4ME6); (2)
  `end_turn()` clears/withdraws any remaining `self.state.permissions` when a turn ends (deciding whether to send
  cancelled RPC replies or resolve locally); and (3) `on_request()` immediately cancels `session/request_permission`
  arriving while `turn.cancel_sent` is true (reconciling R-HCKBW wording if needed). Add scripted tests in
  `acp/tests.rs` covering cancel-vs-permission races, turn completion with leftover permissions, and held prompts when a
  permission is pending with no turn open. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 03: `trailing-direct-agent-connects-before-journal-replay.md`

- Outcome: `fix spec+code`.
- Assessment: Both the main finding (`g14/f3`, all 4 routes) and the follow-up (`clear/l23`) are confirmed on current
  main (04a8d5a6): - In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:2191-2211` (`serve()`), after decoding
  the checkpoint and calling `core.replay_until(info.end)` and `core.reconcile(&info)`, `serve()` immediately installs
  `state.core = Some(core)`, sets `Link::Connected` (line 2209), and calls `refresh(shared)` (line 2210) BEFORE reading
  any journal tail events between `checkpoint_offset` and `info.end`. - Inside the live loop (runtime.rs:2217-2290),
  `flush()` (line 2229) runs ahead of `connection.next_event()` (line 2260), and `tokio::select!` services
  `shared.wake.notified()` alongside single `AgentEvent`s. - Route 1 (prompts delivered into Waiting/Exited/Failed):
  `Core::status()` (runtime.rs:1284-1311) only withholds `conversation` when `self.replaying()` (line 1307); `phase`,
  `waiting`, `turn`, and `exit` come from the pre-replay checkpoint. `prompt_direct_agent` (service/core.rs:2352-2385)
  and `handle.input()` (runtime.rs:1791-1805) accept prompts while `replaying()` is true, before buffered
  `session/request_permission` or `Exited` records are replayed. - Route 2 (stale viewer snapshots & actions):
  `DirectAgentHandle::attach()` (runtime.rs:1765-1787) serves the pre-replay snapshot without checking `replaying()`,
  and `DirectSender::stream()` (service/direct_stream.rs:130-136) sends `ReplayComplete`. - Route 3 (spurious
  `SessionsChanged` / stale liveness): `refresh(shared)` publishes `Link::Connected` with pre-replay `CoreStatus`,
  causing `direct_evidence()` (service/status.rs:156) to report `Owned { dead: false }` before buffered
  `Exited`/`Failed` records are processed. - Route 4 (premature `caught_up` on zero-output exit): `caught_up()`
  (runtime.rs:2295-2297) checks only `core.offset() >= info.end`. When `info.end == 0 && info.child_exit.is_some()`,
  `caught_up()` returns `true` before `AgentEvent::Exited` is read, so `core.begin()` sends `initialize` to a dead
  child, which `agent-host` discards with `InputAck(Discarded)`, producing a spurious undelivered-message notice. -
  Follow-up (`clear/l23`): While `replaying()` on an idle checkpoint whose un-replayed tail holds a
  `session/request_permission`, `handle.input(NewConversation)` enters `AcpDriver::clear` (acp.rs:1254-1304), sees idle
  `Phase::Ready` with empty permissions, transitions to `Phase::Clearing`, and then when replay reaches the pre-existing
  `session/request_permission`, `on_request` (acp.rs:1933-1934) cancels it as arriving during a clear—contradicting
  R-QHC43 ("The command neither cancels work nor answers a question") and R-2G0T3. Not covered by
  `plans/queue/clear-and-restart.md` (its PRs cover checkpointing new conversation IDs, Restart decision cutoff,
  refusing Restart with held prompts, and preserving lost-prompt warnings). Not covered by BUGS.md or FILTER.md
  (state-changing `/clear` cancelling a waiting question or sending a prompt into a waiting/exited agent is not
  self-correcting). Note spec interaction: `R-K32D7` and `R-BQ832` (direct_agent/INTERNALS.md) currently describe
  `Core::replaying()`, and `R-KMFRF` forbids relying on a second `Info` around `Read`, so gating `Link::Connected` on
  replay (and handling `info.child_exit.is_some()` via the initial `Info` without a second `Info`) touches existing
  internals rules—hence needs_decision.
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: Finishing the buffered journal replay before
  publishing the session as connected eliminates all five failure routes (stale status, stale attaches, slipped prompts,
  `/clear` cancelling a waiting ask, and handshakes sent to a zero-output dead child) at the single source, matching how
  terminal hosts already wait to catch up.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, drain the initial host journal tail
  through `info.end` (and wait for the `Exited` record when the initial `Info` reports `child_exit.is_some()`, without
  requiring a second `Info` per R-KMFRF) on the local `Core` while `Link::Connecting` before installing `state.core`,
  publishing `Link::Connected`, or calling `core.begin()`. Update `R-K32D7` and `R-BQ832` if `replaying()` is superseded
  by keeping `Link::Connecting` through catch-up. Add tests for buffered permission requests, buffered `/clear`
  conflicts, and zero-output exited children on adoption. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-direct-agent-gap-before-begin-fails-startup.md`

- Outcome: `fix code`.
- Assessment: Partly correct on current main (04a8d5a6); 1 of 2 coupled failure mechanisms still holds and 1 was already
  mitigated: 1. Confirmed (`g13/f8` and `g14/f7` part 1): `serve()`
  (crates/farhelm-supervisor/src/direct_agent/runtime.rs:2224-2228) waits until `caught_up` before calling
  `core.begin()`, so `driver.phase()` is `DriverPhase::NotStarted` during initial journal catch-up. Because `agent-host`
  shares one journal cap (`DEFAULT_AGENT_JOURNAL_CAP` = 32 MiB, crates/farhelm-supervisor/src/hosts/spawn.rs:121;
  R-02TNB) across stdout and stderr, heavy pre-protocol stderr output (e.g. a noisy managed-checkout clone or post-clone
  script before first connect or across a supervisor restart before `begin()` is checkpointed) can emit
  `AgentEvent::Gap` while the driver is in `Phase::NotStarted`. `Core::on_gap` (runtime.rs:620-645) calls
  `self.driver.on_gap(...)`, and `AcpDriver::on_gap` (acp.rs:2391-2421) only special-cases `Phase::Ready`,
  `Phase::Failed`, and `Phase::Clearing`; `Phase::NotStarted` falls into
  `_ => self.fail("the agent's output was lost while its session was starting", out)`. Once `Phase::Failed` is set,
  `Core::begin()` (runtime.rs:535) skips `driver.begin()`, permanently failing startup before `initialize` is ever
  sent. 2. Already mitigated (`g14/f7` part 2): The feedback also claimed that `Core::on_gap` setting
  `self.stdout.skipping = true` (runtime.rs:627-630) would silently discard the agent's first `initialize` response and
  wedge startup even if `AcpDriver::on_gap` ignored `Phase::NotStarted`. On current main, commit `5d78ce0a6` ("feat:
  clear a direct agent's conversation in the running agent (#5280)") updated `Lines::feed` (runtime.rs:219-241, called
  with `whole_json = true` for stdout at line 557) so the first line after a gap is retained whenever
  `is_whole_json_object(&line)` is true (R-2G0T3). Thus the agent's `initialize` JSON-RPC reply would NOT be discarded.
  (Not setting `stdout.skipping = true` when `NotStarted` is still cleaner, though no longer a wedge.) Not covered by
  any plan in plans/queue/, BUGS.md, or FILTER.md (permanent startup failure is not self-correcting). No spec rule
  explicitly states pre-`begin` gap handling in so many words, so needs_decision.
- Decision: Accepted Q1 per-item recommendation (`fix code`: The remaining bug is a one-line oversight in a match arm
  (treating "not started yet" the same as "handshake in flight"), and fixing it prevents noisy checkout preparation from
  permanently failing session launch.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In `crates/farhelm-supervisor/src/direct_agent/acp.rs`, handle `Phase::NotStarted` as a no-op in
  `AcpDriver::on_gap` (`Phase::NotStarted | Phase::Failed { .. } => return`). Optionally in `Core::on_gap`
  (`runtime.rs`), avoid setting `self.stdout.skipping = true` and invoking `self.driver.on_gap` while
  `self.driver.phase() == DriverPhase::NotStarted` (still advancing offset, resetting stderr, and emitting `OutputGap`).
  Add unit tests in `acp/tests.rs` and `runtime/tests.rs` verifying that a gap before `begin()` emits `OutputGap` and
  still completes the `initialize` handshake normally. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-direct-agent-unavailable-link-serves-stale-state.md`

- Outcome: `fix code`.
- Assessment: Both reviewer records (`g14/l2` and `g16/f12`) are confirmed on current main (04a8d5a6): - In
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1953-1975` (`run()`), neither `Ended::Unusable` nor
  `Ended::Lost` clears `state.core`, updates `status.core`, or replaces `state.viewers`; on `Ended::Unusable` the task
  parks in `wait_closed(&shared).await` permanently. - `DirectStatus::session_status()` (runtime.rs:1500-1533) checks
  `core.exit` and `core.error`, then matches `(&self.link, &self.core)` as `(Link::Gone, _)`, `(_, None)`, and
  `(_, Some(core))`—completely ignoring `Link::Unavailable`, `Link::Connecting`, and `Link::Closed` whenever `self.core`
  is `Some`. - Consequence 1 (missed `SessionsChanged` hints, `g14/l2` + `g16/f12`):
  `service::status::direct_evidence()` (status.rs:146-165) maps
  `(Link::Connecting | Link::Unavailable { .. } | Link::Closed, _)` to `TerminalEvidence::Unattributed` ->
  `SessionStatus::Unknown` (for non-terminal runs). However, `watch_direct_status`
  (service/core/direct_agents.rs:975-993) detects changes via `listed_status(&status)` (direct_agents.rs:506-514), which
  compares `status.session_status()`, `status.host_missing()`, `status.yolo_latched()`, and `core.conversation`. Across
  `Connected <-> Unavailable` (and `Connecting`), all four fields stay identical, so `hints.mark()` is never
  called—contradicting `service/CONTRACT.md` R-MQYER and leaving the helm/UI showing stale status until the 30s backstop
  poll. - Consequence 2 (stale attach & stuck viewers on permanent `Ended::Unusable`): `DirectAgentHandle::attach()`
  (runtime.rs:1765-1787) inspects `status.link` only in the `None =>` arm of `match &state.core`. Once a core was
  restored, `Ended::Unusable` leaves existing viewers attached forever with no events, every input gets
  `"the agent's host is not connected right now; try again shortly"` despite `stopped: Some(_)`, and new `attach()`
  calls succeed with the stale snapshot and dead channel instead of refusing as unavailable (contradicting R-ZE9PQ and
  R-N0Z5E). - Consequence 3 (`prompt_direct_agent`, dormant per R-JWP00): `service/core.rs:2352-2385` checks
  `handle.status().session_status()`, bypassing its `Unknown` refusal and falling through to `handle.input()`'s
  misleading `"try again shortly"` error even when permanently unusable. Not covered by plans/queue/, BUGS.md, or
  FILTER.md (permanent `Ended::Unusable` leaves viewers and attaches stuck indefinitely). Not clearly_settled because
  `Ended::Lost` deliberately retains `state.core` so re-adoption can run `core.warn_about_lost_input(&old)`
  (runtime.rs:2204-2206, R-650Q4), so choosing whether transient disconnects refuse new attaches / detach existing
  viewers (vs only permanent `Ended::Unusable` doing so) is a design choice.
- Decision: Accepted Q1 per-item recommendation (`fix code`: This is a clean, small supervisor fix that brings the
  runtime's status, change hints, and attach handling into alignment with its own availability rules and pairs naturally
  with fixing dead-host viewer detachment.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: (1) Update `DirectStatus::session_status()` in
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs` to return `SessionStatus::Unknown` for
  `Link::Unavailable { .. } | Link::Connecting | Link::Closed` when no `exit` or `error` is recorded (matching
  `service/status.rs::direct_evidence`), so `watch_direct_status` / `listed_status` emits `SessionsChanged` hints across
  `Connected <-> Unavailable` transitions (R-MQYER) and `prompt_direct_agent` refuses as `Unknown`. (2) On
  `Ended::Unusable` in `run()`, clear `state.core` (and `status.core` as appropriate) and replace `state.viewers` so
  existing viewers detach and new `attach()` calls fail with `NotServing`. (3) In `DirectAgentHandle::attach()`, check
  `status.link` before serving `state.core` (while keeping `state.core` intact across transient `Ended::Lost` so
  `warn_about_lost_input` keeps working on reconnect). Add unit tests covering `DirectStatus::session_status()`,
  `listed_status()` transitions, and `attach()` / viewer detachment after `Ended::Unusable`. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-direct-agent-gone-host-leaves-viewers-stuck.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6). In
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1949-1952`, `run()` handles `Ended::Gone` with
  `set_link(&shared, Link::Gone); return;` without acquiring `shared.state.lock()`, clearing `state.core`, or replacing
  `state.viewers` (unlike `close_shared()` at runtime.rs:1986-1998 and `serve()` re-adoption at runtime.rs:2200-2201).
  Because `DirectAgentHandle` stays in `SessionEntry::direct` holding `Arc<Shared>`,
  `state.viewers: broadcast::Sender<DirectAgentOutput>` remains alive indefinitely. Consequently: 1. Any
  already-attached `DirectSender` (service/direct_stream.rs:138-155) stays blocked on `self.events.recv()` forever,
  never seeing `RecvError::Closed` and never detaching the viewer, so the viewer never re-attaches to receive
  `missing_agent_host` (service/handlers.rs:1803-1811). 2. Any viewer input hits `DirectAgentHandle::input()`
  (runtime.rs:1795-1799), which sees `link != Link::Connected` and returns
  `"the agent's host is not connected right now; try again shortly"` forever. 3. In `DirectAgentHandle::attach()`
  (runtime.rs:1765-1787), the `Link::Gone => "the agent's host is gone"` branch (line 1783) is only inside the `None =>`
  arm of `match &state.core`. If `Ended::Gone` fires between `handle_attach`'s `!handle.status().host_missing()` check
  (handlers.rs:1806) and `handle.attach()` (handlers.rs:1812), `attach()` returns `Ok` with the stale snapshot and dead
  channel instead of refusing (contradicting R-ZE9PQ). Note: `watch_direct_status` DOES see `host_missing()` flip to
  `true` and marks `SessionsChanged`, so the session list updates even while open viewers stay frozen. Not covered by
  plans/queue/, BUGS.md, or FILTER.md (frozen viewer state persists until manually closed/reopened). Needs maintainer
  decision rather than clearly_settled because R-05KGH / R-ZE9PQ do not literally name `Ended::Gone` viewer detachment,
  and there is a minor detail on whether `handle.attach()` should distinguish `Gone` (NotFound) from `Unavailable` and
  how it shares cleanup with `Ended::Unusable` (u_idx=15).
- Decision: Accepted Q1 per-item recommendation (`fix code`: Closing the viewer channel and clearing cached state on
  host death is a few lines matching how runtime shutdown already works, and immediately prevents permanently frozen
  session views.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: On `Ended::Gone` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs::run()`, lock
  `shared.state`, clear `state.core = None`, and replace `state.viewers = broadcast::channel(1).0` before returning (and
  check `link == Link::Gone` in `DirectAgentHandle::attach()` so concurrent attaches are refused cleanly rather than
  returning a stale snapshot). Add a runtime test attaching a viewer to a live host, killing/ending the host, and
  asserting the viewer's receiver observes `RecvError::Closed` and subsequent `handle.attach()` calls fail. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-direct-agent-unbounded-live-events-detach-viewers.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) across all parts of the finding (2 original records `g13/f6`,
  `g14/l4` plus 3 `/clear` follow-up records `queue/q23`, `clear/l32`, `clear/l33`): 1.
  `crates/farhelm-supervisor/src/direct_agent/transcript.rs:159-218` (`fit_event`) checks
  `encoded_len(&event) <= MAX_EVENT_BYTES` (128 KiB) and shrinks/splits only `AssistantTextDelta`, `ThoughtDelta`,
  `UserPrompt` (text only), `Notice`, and tool-call body text (`shrink_body`, lines 221-239). It falls through to
  `other => vec![other]` for `SessionMetaUpdated`, `PlanUpdated`, and `PermissionRequested`, and `shrink_body` never
  trims `locations` or `ToolBody::Diff.path`. 2. `crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2833`
  (`config_options`, `collect_choices`) permits up to `MAX_KEPT_LIST` (64) options × 64 choices (4,096 choices) with
  `id` <= 256 B and `name` <= `MAX_KEPT_LABEL` (1,024 B), plus 64 modes and 64 commands, with no total byte budget on
  `SessionMeta`. A single valid ACP message under `MAX_PARTIAL` (4 MiB) can produce a `SessionMetaUpdated` > 1 MiB.
  Likewise 64 `ToolLocation` paths + 64 `ToolBody::Diff` paths up to `DIRECT_AGENT_MAX_PATH_BYTES` (4 KiB, with
  `wire_path` only rejecting `\0`, so control chars can expand up to 6× in JSON) can exceed both 128 KiB and 1 MiB. 3.
  Live broadcast through `DirectSender::send` (`crates/farhelm-supervisor/src/service/direct_stream.rs:174-179`) calls
  `DirectAgentOutput::encode()` (`crates/farhelm-proto/src/direct_agent.rs:498-503`), which fails with
  `DirectAgentError::TooLarge` (> `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` = 1 MiB) and terminates every viewer attachment with
  `ForwarderEnd::StreamFailed`, including after `/clear` when carried settings confirm (`clear/l33`). 4.
  `transcript::snapshot()` (`transcript.rs:404-450`) progressively trims `state.meta` and `state.plan`, then iterates
  `transcript.events().rev()` and `break`s on the first event exceeding the remaining budget (`used + len > limit`), so
  an oversized `SessionMetaUpdated` or `ToolCall*` event hides all earlier transcript history, including `/clear`
  discard counts (`R-QHC43`, `queue/q23`) and the `R-650Q4` warning that discarded prompts may still run (`clear/l32`).
  5. `checkpoint::encode` (`crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:264-291`) never sheds `body.driver`
  (which holds `AcpState.meta`), and `checkpoint::restore_events` (`checkpoint.rs:462-491`) silently drops any event
  whose `encoded_len(&part) > MAX_EVENT_BYTES` after `fit_event`. Partial plan overlap:
  `plans/queue/permission-request-integrity.md` PR 08 (`trailing-checkpoint-permission-details.md`) enforces encoded
  event limits on tool-call history events when checkpointing/restoring permission details, but does NOT address
  `SessionMetaUpdated`, `PlanUpdated`, live viewer disconnection on large metadata, or `/clear` discard counts and
  lost-discard warnings hidden behind oversized metadata. Unverified: whether any currently shipped ACP agent actually
  advertises > 1 MiB of options/choices in practice; however, Farhelm explicitly treats agent metadata size as untrusted
  and already trims `state.meta` in `snapshot()`.
- Decision: Accepted Q1 per-item recommendation (`fix code`: The snapshot path already invests in trimming huge agent
  settings lists, so leaving live events and transcript entries untrimmed breaks the same boundary in an inconsistent
  way and also lets large settings lists erase required conversation-clear notices. Bounding live events and snapshots
  together is a straightforward, contained supervisor fix.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Ensure every event emitted into a direct-agent transcript and broadcast live fits
  `MAX_EVENT_BYTES` (and `DIRECT_AGENT_MAX_OUTPUT_MESSAGE` for `PermissionRequested`, consistent with `R-2G0T3` and
  `checkpoint::restore_events`): - Bound `SessionMetaUpdated` and `PlanUpdated` (using a bounded wire/display projection
  or byte cap that preserves carried-setting selection and avoids bloating unsheddable driver checkpoint state beyond
  `R-PS4ZX`). - Bound `ToolCall*` `locations` and `ToolBody::Diff` paths in `fit_event` (coordinating with
  `plans/queue/permission-request-integrity.md` PR 08 if landed first so pending permission details remain lossless). -
  Prevent oversized or redundant `SessionMetaUpdated` events in the transcript from crowding out `/clear` discard counts
  (`R-QHC43`) and lost-discard warnings (`R-650Q4`) in fresh snapshots. - Add regression tests in
  `crates/farhelm-supervisor/src/direct_agent/` covering large `configOptions` metadata live broadcast, post-`/clear`
  carried-setting confirmation, post-`/clear` snapshot retention of discard counts and warnings, large tool-call path
  lists, and `fit_event` outputs encoding cleanly under `DirectAgentOutput::encode()`. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-startup-write-discarded.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection of crates/farhelm-supervisor/src/direct_agent/acp.rs,
  runtime.rs, and crates/agent-host/CONTRACT.md. AcpDriver::begin (acp.rs:2170-2192) enters Phase::Initializing and
  sends initialize as OutboundKind::Protocol. If the agent closes stdin while staying alive with stdout still open,
  agent-host discards the write and resolves InputAck::Discarded (and sets StdinState::Closed, R-2EFTN: "Once stdin
  breaks, every later byte is discarded"). Core::acknowledged (runtime.rs:1266-1271) / settle_inherited
  (runtime.rs:1183-1191) removes the intent and calls lost(intent.kind) (runtime.rs:1197-1209), emitting a warning
  notice ("Protocol message was not delivered: the agent stopped reading its input") and calling
  driver.on_undelivered(kind, &mut out). AcpDriver::on_undelivered (acp.rs:2479-2488) only settles Phase::Clearing
  (NewConversation | ClearSetup) and ignores OutboundKind::Protocol during Initializing | Opening | Configuring. With no
  exit or closed stdout, direct_agent_phase() (runtime.rs:1326-1333) stays DirectAgentPhase::Starting indefinitely, and
  the desktop view continues queueing prompts locally that can never be sent. Note: R-650Q4 explicitly requires the
  warning (which occurs) and only mandates ending a clear on broken stdin; R-N0Z5E / R-8SQ2T cover failed starts and
  closed stdout but do not explicitly specify broken stdin during startup. Also note the doc comment at acp.rs:2473-2478
  deliberately limits on_undelivered to Clearing, and adding a new OutboundKind variant would touch checkpoint format
  compatibility (R-AE47K), whereas failing startup on any discarded write during Initializing/Opening/Configuring (since
  R-2EFTN guarantees stdin stays permanently closed once any byte is discarded) avoids a checkpoint bump. Unverified
  whether any real agent closes stdin while keeping stdout open during startup.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Once the agent's input pipe breaks during startup, the
  handshake can never succeed, and transitioning startup to Failed on a discarded startup write is a tiny,
  self-contained fix that avoids leaving the user typing into a dead queue.) on the 2026-12-12 triage page (submission
  1). The maintainer requires an actual-complexity gate.
- Completion criteria: When a direct agent's startup phase (Initializing, Opening, or Configuring) receives an
  undelivered-write notification from the runtime (meaning the agent's stdin permanently closed per R-2EFTN), transition
  the driver to Failed with a clear error message so the session enters Error/Failed instead of remaining stuck in
  Starting and accepting unsendable queued prompts, without breaking checkpoint format compatibility (R-AE47K). Update
  R-650Q4 / R-N0Z5E if clarifying broken stdin during startup, and add a runtime/driver regression test with discarded
  initialization while stdout stays open. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 09: `trailing-direct-agent-acp-protocol-parsing-and-limits.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) across all 4 of 4 sub-items in
  crates/farhelm-supervisor/src/direct_agent/acp.rs: 1. [g13/f5, confirmed] AcpDriver::opened (acp.rs:893-898) still
  stores result.session_id verbatim without length/empty/control-char checks (unlike new_conversation_opened for /clear
  at acp.rs:1359-1386, which checks non-empty and adapter.accepts_conversation). On session/new with omitted sessionId
  and plan.conversation == None, the driver enters Phase::Ready with session_id: None (sending "sessionId": null); an
  overlong sessionId (> 1 MiB, up to 4 MiB MAX_PARTIAL) breaks outbound RPCs and checkpoint decode_v1.
  AcpDriver::restore (acp.rs:621-715) also does not validate state.session_id. 2. [g13/f7, confirmed] AcpDriver::restore
  (acp.rs:621-715) does not guard state.next_id, state.next_turn, or state.next_permission against u64::MAX while
  request() (acp.rs:720), send_prompt() (acp.rs:1585), and on_request() (acp.rs:1995) use unchecked += 1; open_tools
  entries are count-bounded (acp.rs:637) but not ID-validated against DirectAgentOutput::ToolCallFinished::validate()
  (end_turn at acp.rs:1655 emits them, failing encode); unhandled/requests/startup strings are not length-bounded on
  restore. Relevant rule: R-HADPJ ("Restored blobs are untrusted... refused without a panic"). 3. [g13/f10, confirmed]
  AcpDriver::opened (acp.rs:921-943) still resolves both plan.model and plan.effort upfront against pre-model
  self.state.meta before SetConfig(model) executes, contradicting R-A6JEC / R-GXK7M / R-MM2GQ / R-GSEYX. Notably, /clear
  (new_conversation_opened at acp.rs:1424-1432 and StartupStep::Carry at acp.rs:1089-1109) already defers effort
  resolution until after the model change updates config_options (pinned by
  a_carried_effort_is_chosen_after_the_model_it_depends_on), whereas initial launch in opened() was never updated.
  Adding a new persisted StartupStep variant interacts with checkpoint format compatibility (R-AE47K). 4. [g13/f11,
  confirmed] parse<T> (acp.rs:2572-2574) still uses serde_json::from_value(value).unwrap_or_default(), and
  InitializeResult.agent_capabilities, AgentCapabilities.load_session, AgentCapabilities.session_capabilities,
  ModeState.available_modes, PermissionParams.tool_call, and PermissionParams.options (acp.rs:478-556) remain non-Option
  with #[serde(default)] only, so explicit JSON null zeroes the entire struct. on_line (acp.rs:2237-2245) still matches
  (_, Some(error)) without !error.is_null(), turning {"result": {...}, "error": null} into an RPC error. (Note:
  plans/queue/agent-launch-and-mode.md PR 06 covers the (None, None) incomplete-reply arm, not error: null or parse()
  null handling.) None of the 4 sub-items is covered by plans/queue/, BUGS.md, or FILTER.md.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Deferring launch effort after the model change fixes a
  concrete launch bug that conversation clear already handles properly, and the other three fixes are clean, localized
  hardening in the same driver file that bring initial open and checkpoint restore in line with existing invariants.) on
  the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/acp.rs: (1) defer resolving plan.effort until after
  SetConfig(model) updates config_options (preserving R-AE47K checkpoint compatibility for formats 1 and 2, adding a
  format bump and golden fixtures if a new persisted step variant is introduced); (2) validate result.session_id in
  opened() (rejecting empty/missing on session/new and overlong/control-char IDs) and validate state.session_id in
  restore(); (3) guard next_id/next_turn/next_permission overflow and validate open_tools IDs (plus bound
  unhandled/requests/startup strings) in restore(); (4) tolerate explicit JSON null per field in incoming ACP wire
  structs (InitializeResult, AgentCapabilities, ModeState, PermissionParams, etc.) and guard the error arm in on_line
  with !error.is_null(). Add unit tests in acp/tests.rs and checkpoint/tests.rs. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 10: `trailing-direct-agent-core-edge-cases.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) across all 3 of 3 sub-items and both follow-up routes from the f677bd92
  trailing review: 1. [g14/f4, confirmed] crates/farhelm-supervisor/src/direct_agent/runtime.rs:720-744
  Core::settle_closed_output and closed_output_grace_left check only !self.stdout_closed || self.exit.is_some() ||
  self.error.is_some(), omitting matches!(self.driver.phase(), DriverPhase::Failed(_)). Because Core::status
  (runtime.rs:1290-1297) prefers self.error over DriverPhase::Failed(detail), if a failed Restart or failed Guarded
  start leaves its agent running and stdout closes for 5s without exiting, self.error overwrites the original failure
  message (losing the conversation ID / recovery guidance), contradicting R-N0Z5E and R-A6JEC. 2. [g14/f5 + restore/r18,
  confirmed] AcpDriver::set_modes (acp.rs:1159-1176) accepts up to 64 availableModes without deduplicating by id, and
  transcript::snapshot (crates/farhelm-supervisor/src/direct_agent/transcript.rs:424-430) retains all entries with id ==
  current_mode without truncating to 1. With 64 duplicate current-mode entries carrying large escaped labels (~768+ KiB)
  plus up to 256 KiB of pending permissions, DirectAgentSnapshot exceeds DIRECT_AGENT_MAX_OUTPUT_MESSAGE (1 MiB),
  failing DirectAgentOutput::encode() on every viewer attach (including forced reattach after /clear), contradicting
  R-ZE9PQ and R-7KWMV. 3. [g14/f9 + restore/r16, confirmed] Under crates/agent-host/CONTRACT.md R-W8GJX, descendants
  inheriting stdout can emit output after the agent exits. Core::on_exited (runtime.rs:648-684) sets self.exit and emits
  DirectAgentOutput::Exited while AcpDriver::on_end (acp.rs:2456-2457) keeps Phase::Ready for a previously opened run.
  Core::on_output(Stream::Stdout, ...) (runtime.rs:545-581), on_stream_closed(Stream::Stdout, ...) (runtime.rs:687-702),
  and on_gap (runtime.rs:620-645) never check self.exit.is_some(). Post-exit descendant stdout continues advancing
  last_activity_ms (published by service/ticker.rs:1205), emitting warnings/protocol updates/YOLO latches/unanswerable
  permissions/outbound intents, and (restore/r16) can displace DirectAgentOutput::Exited from the bounded
  transcript/snapshot so GUI direct_agent/transcript.rs:257-298 rebuilds with exited=false and phase=Ready, showing an
  active editor that refuses every prompt (violating R-0HQSX / R-F20D9). Note: stopping post-exit stdout/gap processing
  in Core while keeping offset monotonic fixes both g14/f9 and restore/r16 without a wire change (Exited stays the last
  event in transcript and is always included in snapshot once g14/f5 is fixed). None of the 3 sub-items is covered by
  plans/queue/, BUGS.md, or FILTER.md.
- Decision: Accepted Q2 per-item recommendation (`fix code`: All three fixes are small, self-contained supervisor
  changes that need no wire-protocol bump: stopping post-exit stdout ingestion cleanly eliminates both the
  activity/mutation bugs and the risk of pushing the exit event out of catch-up snapshots.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: (1) In crates/farhelm-supervisor/src/direct_agent/runtime.rs, return early from
  settle_closed_output and closed_output_grace_left when matches!(self.driver.phase(), DriverPhase::Failed(_)). (2) In
  crates/farhelm-supervisor/src/direct_agent/transcript.rs::snapshot, truncate state.meta.modes to at most 1 entry after
  retaining current_mode, and deduplicate availableModes by id in AcpDriver::set_modes (acp.rs), pinning duplicate IDs
  in the largest-snapshot size test. (3) In Core::on_output (Stream::Stdout), on_stream_closed (Stream::Stdout), and
  on_gap (runtime.rs), continue advancing self.offset (and updating stderr_tail without checkout notices on
  Stream::Stderr) when self.exit.is_some(), but skip stdout protocol/notice/gap handling so Exited remains the terminal
  transcript event and last_activity_ms stops advancing; add unit tests for all three including reattach after post-exit
  descendant output. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

Reviewed the 10-PR `direct-agent-runtime-stability` draft plan against `outcomes.md` and the current checkout. PRs 01,
02, 04, 08, and 10 are already minimal and well-scoped (with a subtle 4096 B vs 1024 B restore-clamp guard noted for PR
01). Four concrete simplifications and reuse opportunities were found: (1) PR 03 can remove the superseded
`Core::replaying()` / `CarriedRun::replaying` machinery and share `apply_event` between pre-connect catch-up and live
handling (while keeping `warn_about_lost_input(&old)` pre-replay without taking `state.core` prematurely); (2) PR 07
should extract and reuse `transcript::snapshot()`'s existing meta/plan trimming order for `fit_event()` and
`AcpState.meta`, and skip storing `SessionMetaUpdated`/`PlanUpdated` in `Transcript::push` (live-only, since GUI
`rebuild()` overwrites both from `DirectAgentSnapshot`) to eliminate redundant transcript bloat and `/clear` notice
displacement at the root; (3) PR 05 and PR 06 should share a `clear_core_and_viewers` helper and `attach()` link gate
while keeping `status.core` clearing specific to `Ended::Unusable`; and (4) PR 09 can likely avoid a permanent
`FORMAT_V4` checkpoint bump by reusing current Format 3 `StartupStep::Carry` in `Phase::Configuring` (flagged as a close
reuse-vs-duplication call alongside adding `permission-request-integrity.md` and `clear-and-restart.md` to queue
dependencies).

PR 01: Reuse `transcript::clamp_label` (1024 B) in `acp.rs::on_response` for `(Call::Initialize, Err)` and
`(Call::NewSession, Err)`; clamp `Phase::Failed { detail }` in `AcpDriver::restore()` (and `fail()`) with
`transcript::clamp_text(&detail, 4096)` (not `clamp_label`, which would truncate legitimate ~3.2 KiB `cannot_continue`
Restart errors). PR 02: In `acp.rs`, require `self.state.permissions.is_empty()` in `takes_prompt_now()`, call existing
`withdraw_permissions(true, out)` in `end_turn()` when `how == TurnEnd::Over`, and add `turn.cancel_sent` to
`on_request()`'s existing `refusal` -> `cancel_permission()` path (reconcile `R-HCKBW` if touched). PR 03: In
`runtime.rs` and `service/core/direct_agents.rs`, extract
`apply_event(&mut Core, AgentEvent, u64, u64) -> Option<Ended>` shared by pre-connect catch-up and live `on_event()`; in
`serve()`, borrow `&old` (without `take()`) for `core.warn_about_lost_input(&old)` BEFORE draining the tail, then drain
`connection.next_event()` (selecting against `shared.wake` / `is_closed`) until
`core.offset() >= info.end && (info.child_exit.is_none() || core.exit.is_some())` while `Link::Connecting` before
installing `state.core`, replacing `state.viewers`, setting `Link::Connected`, and calling `core.begin()`; remove
superseded `Core::replay_end`, `replay_until()`, `replaying()`, `CarriedRun::replaying`, and `restart_carry`'s
`run.replaying` arm (updating `R-K32D7` and `R-BQ832` in `direct_agent/INTERNALS.md`). PR 04: In `acp.rs::on_gap`,
change `Phase::Failed { .. } => return` to `Phase::NotStarted | Phase::Failed { .. } => return`. Leave `Core::on_gap`
unchanged (`Lines::feed(..., whole_json: true)` already preserves complete post-gap JSON objects). PR 05: In
`runtime.rs`, align `DirectStatus::session_status()` arm-for-arm with `service::status::direct_evidence`; introduce a
private `clear_core_and_viewers(shared)` helper and invoke it on `Ended::Unusable` while also clearing
`status.core = None` (so old `exit`/`error` cannot override `Unknown` per R-HADPJ); check
`status.link != Link::Connected` before serving `state.core` in `DirectAgentHandle::attach()` (keeping `state.core`
intact across transient `Ended::Lost`). PR 06: In `runtime.rs`, reuse `clear_core_and_viewers(shared)` on `Ended::Gone`
(keeping `status.core` for recorded `exit`/`error` while setting `Link::Gone`); in `service/handlers.rs:1812-1822`,
re-check `handle.status().host_missing()` in the `attach()` `Err` arm to return `missing_agent_host(&entry)` without
expanding `NotServing`. PR 07: In `transcript.rs`, extract shared `trim_meta` / `trim_plan` helpers from
`transcript::snapshot()` and reuse them in `fit_event()` and `acp.rs` (bounding `AcpState.meta`/`plan` while preserving
`current_mode` and `Model`/`Effort` carried values for R-PS4ZX); add `SessionMetaUpdated` and `PlanUpdated` to
`Transcript::push`'s skip guard (live-only via `Core::fresh`, since `DirectAgentSnapshot` carries authoritative
`meta`/`plan` and GUI `Transcript::rebuild` overwrites both, preventing metadata from crowding out `/clear` discard
counts and warnings); extend `fit_event()`/`shrink_body()` to trim `ToolCall*` `locations` and `ToolBody::Diff` paths;
preserve untrimmed `PermissionRequested` up to `MAX_PENDING_PERMISSION_BYTES` in `checkpoint::restore_events`, and mark
`SessionMetaUpdated` and `PlanUpdated` as `true` in `transcript::cut_to_fit` so `checkpoint::restore_events` enforces
`MAX_EVENT_BYTES` on both once bounded (updating the supervisor checkpoint restore rule and test). PR 08: In
`acp.rs::on_undelivered`, add `Phase::Initializing | Phase::Opening | Phase::Configuring => self.fail(...)` (no new
`OutboundKind` or checkpoint bump; clarify `R-650Q4` / `R-N0Z5E` if needed). PR 09: In `acp.rs`, defer `plan.effort`
after `SetConfig(model)` (reusing current Format 3 `StartupStep::Carry` in `Phase::Configuring` unless `FORMAT_V4` is
chosen); validate `result.session_id` in `opened()` and `state.session_id` in `restore()` with non-empty +
`fits_agent_id` (not `adapter.accepts_conversation`, preserving `restart_carry`'s unrecordable-ID handling); guard
`next_id`/`next_turn`/`next_permission` overflow and bound `unhandled`/`requests`/`startup` strings in `restore()`
(tool-call ID validation on restore was already landed by `permission-request-integrity`, so confirm it remains intact
instead of duplicating it); add one small `null_as_default` serde deserializer for ACP wire structs (`acp.rs:476-556`)
and `!error.is_null()` in `on_line()`. PR 10: In `runtime.rs`, guard `settle_closed_output` and
`closed_output_grace_left` on `matches!(self.driver.phase(), DriverPhase::Failed(_))`, and when `self.exit.is_some()` in
`Core::on_output`, `on_stream_closed`, and `on_gap`, keep advancing `self.offset` and updating `self.stderr_tail`
(without `CheckoutPrep` notices) while skipping stdout protocol/gap/notice handling; in `acp.rs::set_modes`, deduplicate
`available_modes` by `id`, and in `transcript.rs::snapshot()` (or shared `trim_meta`), add `.truncate(1)` after
`modes.retain(...)`.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with
`cargo xtask records path plan/direct-agent-runtime-stability` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open
`plan/direct-agent-runtime-stability/*` PRs exist on GitHub, read the entire log, all open
`plan/direct-agent-runtime-stability/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against GitHub
(GitHub is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`,
"Executing one plan", step 7 before doing new work. If neither exists, this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/direct-agent-runtime-stability/*` PRs when resuming, after a
  careful rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/direct-agent-runtime-stability/<nn>-<short-name>` (for example
  `plan/direct-agent-runtime-stability/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/direct-agent-runtime-stability/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/direct-agent-runtime-stability executor -m 'push <bookmark>'`), then push
  the bookmark, and log the pushed commit ID in `plan/direct-agent-runtime-stability`'s `log.md`
  (`plans/.agents/executing.md`, step 9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-direct-agent-runtime-stability-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/direct-agent-runtime-stability`
  record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/direct-agent-runtime-stability`'s `log.md` as they happen with a
scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/direct-agent-runtime-stability/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/harness-antigravity.md crates/agent-host/CONTRACT.md crates/farhelm-proto/src/direct_agent.rs crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/checkpoint.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/transcript.rs crates/farhelm-supervisor/src/hosts/spawn.rs crates/farhelm-supervisor/src/service/direct_stream.rs crates/gui/farhelm-gui/src/direct_agent/view.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part durability-and-upgrades
python3 -B scripts/spec-for --part session-status-row
```

### Must honor

- R-158VX (CONTRACT/session-creation.md): User Stop during startup stays Exited with its annotation even if stdin closes
  before Exited arrives (PR 08).
- R-ZKTPS (CONTRACT/session-status-row.md): User Stop yields annotated Exited rather than startup Error (PR 08).
- R-BDDCN (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Startup early-end yields to a recorded Stop while
  pre-Stop failure keeps Error (PR 08, PR 10).
- R-P951M (CONTRACT/session-status-row.md): Observed YOLO stays latched for the rest of the run and never clears on
  Ended::Unusable or Ended::Gone (PR 05, PR 06).
- R-FFRWB (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Latched screen_yolo cannot clear mid-run when
  state.core/status.core clears (PR 05, PR 06).
- R-30RW7 (crates/farhelm-supervisor/src/service/status/CONTRACT.md): The YOLO latch resets only on Restart/Replace or
  supervisor restart (PR 05, PR 06).
- R-3CZP5 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): YOLO latch survives host link issues, Guarded errors
  stay intact, and bounded metadata preserves mode classification (PR 05, PR 06, PR 07, PR 10).
- R-N40W8 (CONTRACT/direct-agents.md): Bounding tool-call locations and diff paths in fit_event must not truncate
  details shown for a pending permission request (PR 07).
- R-7SXR6 (CONTRACT/harness-antigravity.md): Prompts wait while any permission request is pending, turn open or not (PR
  02).
- R-CGZ9J (CONTRACT/harness-antigravity.md): Antigravity (ACP) reports Waiting exactly while an active permission
  request is pending (PR 02, PR 03).
- R-QHC43 (CONTRACT/direct-agents.md): /clear never cancels a buffered waiting permission request and discard counts
  survive immediate switches in snapshots (PR 03, PR 07).
- R-0STE1 (CONTRACT/direct-agents.md): Startup transitions cleanly across connecting, starting, ready, and failed states
  (PR 03, PR 04, PR 08).
- R-0HQSX (CONTRACT/direct-agents.md): Transcript stays viewable after exit/stop/failure and Exited is not displaced by
  post-exit descendant output (PR 08, PR 10).
- R-VVYHG (CONTRACT/direct-agents.md): Journal evictions still produce an output-gap notice, including before begin()
  (PR 04, PR 07).
- R-RRTQ6 (CONTRACT/direct-agents.md): Supervisor restarts and reconnects preserve live turns and pending asks without
  interrupting the host (PR 03, PR 05, PR 09).
- R-A2BX8 (SHARED/running-sessions.md): Checkpoints written by earlier supervisors stay readable across upgrades (PR 01,
  PR 07, PR 08, PR 09).
- R-AE47K (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Format 1 and 2 checkpoints and goldens stay
  adoptable; any new frozen enum variant bumps to format 3 with its own goldens (PR 01, PR 08, PR 09).
- R-HADPJ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Restored checkpoints are untrusted and
  bounded/refused without panic, leaving unreadable hosts untouched (PR 01, PR 09).
- R-FTVTY (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Frozen checkpoint fields stay strict while
  stream-typed fields stay tolerant (PR 07, PR 09).
- R-KMFRF (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Adoption asks Info once and never relies on two
  Infos around Read (PR 03).
- R-PS4ZX (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Checkpoints stay under the 12 MiB budget and every
  event is cut to fit its bound (PR 01, PR 07).
- R-2G0T3 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Pending permissions survive reconnects within the
  8-request/256 KiB budget and the first whole JSON line after a gap is read (PR 02, PR 03, PR 04, PR 07).
- R-A6JEC (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Launch effort resolves after model updates
  config_options (preserving launch label-or-ID matching vs /clear ID-only matching), and failed-resume/load errors are
  not overwritten after 5 s (PR 07, PR 09, PR 10).
- R-BWGME (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): /clear preserves carried settings and Guarded checks
  under bounded metadata and never cancels a buffered permission request (PR 03, PR 07).
- R-S4ME6 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Prompts never go while a permission request is
  pending or after a cancel was sent on the open turn (PR 02).
- R-D4659 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Prompts from other agents are refused while waiting,
  ended, or Unknown (PR 02, PR 03, PR 05).
- R-8SQ2T (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Closed stdout without exit within 5 s is Error
  unless already failed, and stderr_tail updates post-exit without checkout notices (PR 10).
- R-MQYER (crates/farhelm-supervisor/src/service/CONTRACT.md): SessionsChanged hints fire across Connected <->
  Unavailable status transitions (PR 05).
- R-17MFR (crates/farhelm-supervisor/src/service/CONTRACT.md): Bounded startup errors keep SessionList inside the frame
  limit (PR 01).
- R-NNGTQ (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Unreadable hosts list unsettled sessions as Unknown and
  refuse attaches/prompts without durable outcomes (PR 03, PR 05).
- R-6EKEX (crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md): Unusable hosts keep unsettled sessions
  Unknown and refuse verbs (PR 05).
- R-F20D9 (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Ended/failed/lost sessions show the calm status line
  instead of an active editor (PR 08, PR 10).
- R-8XQ6X (crates/farhelm-supervisor/src/service/status/CONTRACT.md): last_activity_ms stops advancing after exit (PR
  10).
- R-48XTJ (INTERNALS.md): No per-harness branch in shared code (PRs 01-10).
- R-CR9TC (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Protocol and vendor differences stay behind the
  driver/adapter seam (PRs 01-10).
- R-7NVTN (INTERNALS.md): No new startup sweep or inter-process locking (PRs 01-10).
- R-0GZCQ (CONTRACT/global.md): Every failed operation surfaces a concrete, actionable error instead of breaking
  listings or returning misleading "try again shortly" text.
- R-Y06B7 (CONTRACT/global.md): Direct-agent sessions and their agent hosts outlive supervisor restarts without
  disturbing running hosts.
- R-VVQ91 (CONTRACT/global.md): Direct-agent session metadata and captured conversation identity remain durable with the
  supervisor across adoption and restart.
- R-BN9KY (CONTRACT/global.md): Agent-supplied RPC messages, metadata, paths, and restored checkpoint blobs are treated
  as untrusted input.
- R-48XTJ (INTERNALS.md): Keep per-harness logic in exhaustive harness/adapter seams with no per-harness branches in
  shared code.
- R-7NVTN (INTERNALS.md): Add no unapproved start-up sweep or inter-process locking/ownership marker.
- R-3BX7G (INTERNALS.md): Keep helm-supervisor wire messages compatible with no unbumped wire schema or semantic breaks.
- R-6D400 (INTERNALS.md): Keep agent-host adoption/replay and checkpoint formats compatible across builds; bump
  checkpoint format with golden fixtures and manifest [[owns]] claims if adding a persisted StartupStep variant.
- R-ZM4W8 (INTERNALS.md): Preserve what survives supervisor restarts in agent checkpoints without breaking existing
  formats.
- R-QMPWJ (INTERNALS.md): Running agent hosts carrying format-1/format-2 checkpoints from older builds must still
  restore cleanly under tightened restore checks (clamp rather than reject valid older fields; keep session_id: None
  valid pre-open).
- R-02TNB (crates/agent-host/CONTRACT.md): Respect the single shared stdout/stderr output stream and monotonic offset
  across gaps and post-exit output.
- R-W8GJX (crates/agent-host/CONTRACT.md): Keep child exit and pipe EOF distinct; ignore post-exit descendant stdout
  protocol/gap effects while continuing to advance offsets.
- R-G7KCV (crates/agent-host/CONTRACT.md): Treat a journal gap before begin() as normal under the shared journal cap
  (emit OutputGap, do not fail startup).
- R-7ZG3F (crates/agent-host/CONTRACT.md): Keep encoded checkpoints within MAX_CHECKPOINT (16 MiB) and monotonically
  advancing with output offset.
- R-00SKY (crates/agent-host/CONTRACT.md): Adopt with Info then Read from checkpoint_offset, relying on Exited being
  delivered once in the stream even past the offset.
- R-BEYC2 (crates/agent-host/CONTRACT.md): Account for InfoReply.child == 1 arriving before Exited finishes exit drain
  by waiting for Exited when child_exit.is_some().
- R-2EFTN (crates/agent-host/CONTRACT.md): Treat an undelivered write during startup as permanent stdin closure and
  transition startup to Failed.
- R-44FSA (crates/agent-host/CONTRACT.md): Stay within MAX_CHECKPOINT (16 MiB) and MAX_INPUT (1 MiB) ceilings on
  checkpoints and outbound RPCs.
- R-069ZK (crates/farhelm-proto/CONTRACT.md): Keep direct-agent error strings bounded so ControlMsg::SessionList never
  exceeds MAX_FRAME_LEN (8 MiB).
- R-1RGP7 (crates/farhelm-proto/CONTRACT.md): Never drop agent events to relieve backpressure; bound oversized
  metadata/plan/tool events so live broadcasts stay encodable.
- R-5T2HF (crates/farhelm-proto/CONTRACT.md): SessionInfo.last_activity_at advances only on observed protocol events
  from the agent, never on post-exit descendant stdout.
- R-GHG95 (crates/farhelm-proto/CONTRACT.md): Introduce no unbumped non-additive wire changes on the helm-supervisor
  protocol.
- R-MG4R6 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep the direct-agent stream protocol-neutral and honor
  allowed phase transitions (starting -> ready | failed, ready -> lost | failed).
- R-119V8 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): new_conversation (/clear) acts only on an up-to-date
  ready run, never cancelling a buffered waiting permission request.
- R-6A50T (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Serve catch-up snapshots only from post-replay state,
  keep them within the output bound, and keep Exited at the tail of the transcript.
- R-77XBE (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Enforce hardened decode bounds on all emitted
  identifiers, labels, paths, and lists (including restored open_tools IDs and deduplicated modes).
- R-7KWMV (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Ensure every live and snapshot DirectAgentOutput encodes
  within the 1 MiB output ceiling.
- R-4DZA6 (crates/farhelm-helm/src/sessions/CONTRACT.md): Keep outbound direct-agent frames within the helm's 1 MiB
  per-frame relay limit.
- R-G31KT (crates/farhelm-helm/src/sessions/CONTRACT.md): Preserve agent events on the relay and detach viewers cleanly
  on host death/unusable/reset so reattach starts from fresh state or explicit refusal.
- R-NVPBC (crates/farhelm-helm-client/CONTRACT.md): Close the viewer broadcast channel on Ended::Unusable and
  Ended::Gone so clients reattach and surface the real failure.
- R-E7RV8 (CONTRACT/notifications-alerts.md): Antigravity (ACP) reports Waiting only while an active permission request
  is pending, never stranded after turn end or cancel.
- R-5M4P1 (CONTRACT/notifications-alerts.md): Waiting ntfy alerts fire only for active waits and clear promptly when a
  turn ends or cancels.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-HCKBW` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > A second cancel for the same turn sends no second protocol cancel (Antigravity (ACP): `session/cancel`); like the
  > first, it answers as cancelled any permission request pending then.

- **Approved / planned new text:**

  > Once a cancel has been sent for the open turn, any permission request arriving for it is answered cancelled
  > immediately; a second cancel for the same turn sends no second protocol cancel (Antigravity (ACP): `session/cancel`)
  > and still answers as cancelled any permission request remaining pending (such as from an earlier checkpoint). When a
  > turn finishes, any leftover pending permission requests are withdrawn.

#### 2. `R-K32D7` in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > The conversation is read again once the claim is held, and a runtime rebuilt at a reconnect reports none until it
  > has replayed the host's output up to where it stood at adoption: until then it holds the stored checkpoint's
  > conversation, which can be one a clear already left.

- **Approved / planned new text:**

  > The conversation is read again once the claim is held; a runtime adopting or reconnecting to a host stays connecting
  > and reports no conversation (and publishes no core) until it has drained the host's journal through the adoption
  > `Info`'s end (and processed the `Exited` record when that `Info` reported `child_exit`), so a stored checkpoint's
  > pre-clear conversation is never committed or exposed.

#### 3. `R-BQ832` in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: Restart is refused while the run cannot be carried safely (an earlier launch's host that may still run, a
  > runtime unsure whether its agent runs, still connecting or replaying, or done retrying its host, an unnamed Restart
  > whose run is in another conversation; detail); else it settles earlier launches' agent hosts, stops the old agent's
  > process tree, starts a fresh agent host whose initial checkpoint carries the old transcript and the conversation to
  > continue, publishes it, and ends the old host; shell tabs stay. Detail: One still connecting or reconnecting is
  > refused with "try again shortly", as Stop refuses it, and so is one still replaying the output after its checkpoint
  > (R-K32D7) while its host can still catch up; once the host is gone, nothing will finish that replay, so Restart goes
  > ahead from the captured or named conversation and carries no transcript rather than part of one.

- **Approved / planned new text:**

  > Summary: Restart is refused while the run cannot be carried safely (an earlier launch's host that may still run, a
  > runtime unsure whether its agent runs, still connecting (which includes draining the host's journal tail), or done
  > retrying its host, an unnamed Restart whose run is in another conversation; detail); else it settles earlier
  > launches' agent hosts, stops the old agent's process tree, starts a fresh agent host whose initial checkpoint
  > carries the old transcript and the conversation to continue, publishes it, and ends the old host; shell tabs stay.
  > Detail: One still connecting or reconnecting—including while draining the host's journal tail after its checkpoint
  > through adoption's `Info` end and any reported exit (R-K32D7)—is refused with "try again shortly", as Stop refuses
  > it; once the host is gone, the runtime clears its core and Restart goes ahead from the captured or named
  > conversation carrying no transcript.

#### 4. `R-05KGH` in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > A viewer's snapshot and its receiver of later events are taken under one lock; a re-adoption replaces the state and
  > the event channel together, ending every receiver of the old one, and a transcript replay, a conversation clear or
  > its discard of a nonempty supervisor queue replaces the channel.

- **Approved / planned new text:**

  > A viewer's snapshot and its receiver of later events are taken under one lock; a re-adoption replaces the state and
  > the event channel together, ending every receiver of the old one, and a transcript replay, a conversation clear, its
  > discard of a nonempty supervisor queue, permanent host unusability, or host disappearance replaces the channel (the
  > last two also clearing the core).

#### 5. `R-ZE9PQ` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > A viewer that falls more than the runtime's backlog behind, whose runtime re-adopts its host, whose transcript a
  > `session/load` replay or a conversation clear (R-BWGME) replaces, or whose supervisor discards a nonempty queue for
  > that clear, is detached and attaches again for a fresh snapshot. An attach to a session whose agent host has ended,
  > or that no runtime here drives, is refused as not found, with the way out, like an attach to a missing terminal; one
  > the runtime cannot serve yet is refused as unavailable, to retry.

- **Approved / planned new text:**

  > A viewer that falls more than the runtime's backlog behind, whose runtime re-adopts its host, whose host goes away
  > or becomes permanently unusable, whose transcript a `session/load` replay or a conversation clear (R-BWGME)
  > replaces, or whose supervisor discards a nonempty queue for that clear, is detached (and attaches again when the
  > host can still serve). An attach to a session whose agent host has ended, or that no runtime here drives, is refused
  > as not found, with the way out, like an attach to a missing terminal; one whose host is disconnected, reconnecting,
  > still catching up, or unusable is refused as unavailable.

#### 6. `R-650Q4` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > A conversation clear's request (R-BWGME) is one of these messages: it asks for a checkpoint at once, and lost (to a
  > broken stdin, an agent that ended, or a replacement that never held it) it is a warning like a lost prompt's. A
  > clear whose request, or setup step, is lost to a broken stdin, seen live or by an adoption, ends there (R-BWGME).

- **Approved / planned new text:**

  > A conversation clear's request (R-BWGME) is one of these messages: it asks for a checkpoint at once, and lost (to a
  > broken stdin, an agent that ended, or a replacement that never held it) it is a warning like a lost prompt's. A
  > clear whose request, or setup step, is lost to a broken stdin, seen live or by an adoption, ends there (R-BWGME). A
  > startup protocol message lost to a broken stdin while the session is still starting fails the start (R-N0Z5E), while
  > preserving a user's Stop during startup as Exited (R-BDDCN, R-158VX).

#### 7. `R-N0Z5E` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Error is the product's Error for a directly integrated agent (R-NDD3T, R-158VX): the run could not open its protocol
  > session (a failed start) or lost it (stdout closing with no exit, R-8SQ2T). Its failure report ranks above the
  > agent's exit (R-BDDCN), so the session keeps showing Error, with the message naming the cause, after the process
  > ends. A user's Stop while the session was still starting, before any failure, is not a failure: the session is
  > Exited with the stop's annotation (R-158VX, R-BDDCN). A run that had already failed keeps its Error after a Stop.

- **Approved / planned new text:**

  > Error is the product's Error for a directly integrated agent (R-NDD3T, R-158VX): the run could not open its protocol
  > session (a failed start, including a startup protocol write discarded by a closed stdin while the agent stays alive)
  > or lost it (stdout closing with no exit, R-8SQ2T). Its failure report ranks above the agent's exit (R-BDDCN), so the
  > session keeps showing Error, with the message naming the cause, after the process ends. A user's Stop while the
  > session was still starting, before any failure, is not a failure—even if stopping the agent closes its stdin before
  > it is reaped—and the session is Exited with the stop's annotation (R-158VX, R-BDDCN). A run that had already failed
  > keeps its Error after a Stop.

#### 8. `R-AE47K` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Format 2 is what this build writes. Its body is format 1's, field for field; it is a new number because the driver's
  > state and the record's message kinds can hold values format 1's readers refuse, those of a conversation clear in
  > progress (R-BWGME). Format 1 is still read and adopted; a blob under format 1's header that holds such a value is
  > refused as unreadable (R-HADPJ), since no format-1 writer produced one.

- **Approved / planned new text:**

  > (Only if PR 09 adds a new persisted StartupStep variant; `permission-request-integrity` already took Format 3)
  > Format 4 is what this build writes, adding the deferred launch-config startup step beside formats 1, 2, and 3;
  > formats 1, 2, and 3 remain read and adopted with their existing golden blobs untouched, a blob under a format 1, 2,
  > or 3 header carrying a newer variant is refused as unreadable (R-HADPJ), and format 4 adds its own golden fixtures
  > beside them.

### Planning spec-compliance findings carried into execution

- PR 08 (trailing-startup-write-discarded.md): preserve R-158VX / R-ZKTPS / R-N0Z5E / R-BDDCN when a user Stop during
  startup kills the child and closes stdin (emitting InputAck::Discarded) before Exited arrives, so the session records
  Exited with its stop annotation rather than Error; add a regression test.
- PR 05 & PR 06 (trailing-direct-agent-unavailable-link-serves-stale-state.md,
  trailing-direct-agent-gone-host-leaves-viewers-stuck.md): keep yolo_latched sticky on DirectStatus independent of
  status.core so clearing state.core / status.core on Ended::Unusable or Ended::Gone never un-latches screen_yolo
  mid-run (R-P951M, R-FFRWB, R-30RW7, R-3CZP5); add a regression test.
- PR 02: add an explicit spec-edit step updating R-HCKBW (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) for
  immediate cancellation of permission requests arriving after cancel_sent and withdrawal of leftover permissions at
  end_turn.
- PR 03: add explicit spec-edit steps updating R-K32D7 and R-BQ832
  (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md) for keeping Link::Connecting through initial journal
  catch-up (and ensure a retained pre-disconnect core does not expose its stale conversation or snapshot while
  Link::Connecting).
- PR 05 & PR 06: add explicit spec-edit steps updating R-05KGH (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md)
  and R-ZE9PQ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) to cover viewer detachment and core clearing on
  Ended::Unusable / Ended::Gone, and distinguish Link::Gone (NotFound) from Link::Unavailable/Connecting (Unavailable)
  on attach().
- PR 08: add explicit spec-edit steps updating R-650Q4 and R-N0Z5E
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) to document startup failure on broken stdin (while keeping
  user Stop during startup as Exited).
- PR 07: once `SessionMetaUpdated` and `PlanUpdated` are bounded in `fit_event()`, add both to `transcript::cut_to_fit`
  so `checkpoint::restore_events` holds them to `MAX_EVENT_BYTES` on restore, and update the matching supervisor
  checkpoint restore rule and test.
- PR 09: drop the duplicate tool-call ID validation step in `AcpDriver::restore()` (already landed by
  `permission-request-integrity`). If deferring `plan.effort` introduces a new persisted `StartupStep` variant, bump
  checkpoint format to 4 (format 3 is already in use on `main`), keep formats 1, 2, and 3 readable with untouched golden
  blobs, reject format-4 values under format 1/2/3 headers, add format-4 golden fixtures and `[[owns]]` claims, update
  `R-AE47K` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), and record the format change in
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** Yes (bounds/behavior on existing messages; no wire format or protocol version change).
  PR 01 bounds direct-agent startup error strings carried in SessionInfo on SessionList (R-069ZK); PR 07 and PR 10
  tighten bounds on emitted DirectAgentOutput messages (R-7KWMV, R-77XBE); PR 08 emits existing DirectAgentPhase::Failed
  (R-MG4R6); PR 10 stops post-exit descendant stdout from advancing SessionInfo::last_activity_at (R-5T2HF). Already
  caught by supervisor-wire trigger.
- **R-6D400 (terminal and agent host wire):** Yes (supervisor adoption/replay and agent checkpoints; agent-host and
  terminal-host binaries/protocols themselves are unchanged). PR 03 drains the host journal through info.end and Exited
  when info.child_exit.is_some() (R-00SKY, R-BEYC2, R-W8GJX) before going live; PR 01/07/09 harden checkpoint restore
  and bounds (R-7ZG3F, R-44FSA); if PR 09 introduces a new persisted StartupStep variant, it must bump the checkpoint
  format to v4, keep formats 1, 2, and 3 readable forever (R-AE47K), and add v4 golden fixtures plus manifest [[owns]]
  claims. Already caught by agent-host-wire and running-sessions triggers.
- **R-RDJKN (release site and web):** No. None of the 10 PRs touches update checks, notices, announcements, feedback
  endpoints, or fetches from get.farhelm.io / farhelm.io.
- **R-ZM4W8 (persisted state):** Yes (in-memory agent-host checkpoints surviving supervisor restarts/upgrades; SQLite
  schemas and state-directory layout are unchanged). PR 01/07/09 tighten checkpoint restore and size invariants, PR 08
  preserves checkpoint format compatibility, and PR 09 bumps to format 4 with v1/v2/v3 backward readability and golden
  fixtures only if adding a persisted step variant. Already caught by checkpoint.rs routing and running-sessions
  trigger.
- **R-QMPWJ (running sessions):** Yes (running agent hosts started by older builds hold format-1/format-2/format-3
  checkpoints adopted by this build). PR 01 clamps restored Phase::Failed detail; PR 09's AcpDriver::restore() hardening
  (session_id, counter overflow, string bounds; tool-call ID validation already landed in permission-request-integrity)
  must continue to decode every valid format-1, format-2, and format-3 checkpoint written by older builds (keeping
  session_id: None valid in pre-open phases and all v1/v2/v3 golden fixtures passing). Already caught by
  running-sessions trigger.
- **R-C5698 (installer and updater layout):** No. None of the 10 PRs changes installer, updater, Mac bundle, uninstall,
  or release publishing layout.
- **Path-independent: older/newer component wire, protocol, persisted format, defaults, or snapshot fixtures:** Yes.
  Agent-host checkpoint restore hardening (PR 01, PR 09) and optional checkpoint format 4 + golden fixtures if PR 09
  adds a persisted StartupStep variant; no helm-supervisor wire protocol bump or DB schema change.
- **Path-independent: what survives a restart or what a running session needs after an update:** Yes. PR 03 finishes
  journal catch-up on supervisor restart/reconnect before going live; PR 04 prevents pre-begin buffer overflow on
  restart mid-prep from failing startup; PR 09 keeps format-1/format-2/format-3 checkpoints from running sessions
  readable across supervisor upgrades.
- **Path-independent: installer/updater layout, Mac bundle, or release site:** No. Touches no installer, updater, Mac
  bundle, or release site layout.
- **Path-independent: CLI surface agents are taught or what an agent sees in its terminal:** No. No CLI commands, flags,
  help text, or terminal output surface changes.
- **Path-independent: outbound connection, credential flow, trust decision, or destructive action:** No. Adds no
  outbound connections, credential flows, trust decisions, or destructive actions; PR 02 and PR 03 strengthen existing
  permission-ask gating.
- **Path-independent: per-harness or per-provider branch outside AGENTS.md Code rules:** No. All changes stay inside the
  ACP driver (acp.rs) and protocol-neutral direct_agent runtime/transcript/checkpoint modules with no per-harness or
  per-provider branches in shared code.

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.
