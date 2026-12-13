# Fix direct-agent /clear recovery, checkpoints, and setting carry-over

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `direct-agent-clear-recovery`
- Dependencies: runs after `plans/queue/acp-supervisor-prompt-queue.md`,
  `plans/queue/direct-agent-runtime-stability.md`, `plans/queue/slash-command-selection.md` (do not start until every
  listed plan has landed and left `plans/queue/INDEX.md`).

## The goal

Execute the 10 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack. (`trailing-checkpoint-held-batch.md` was already resolved by
`agent-launch-and-mode.md`, and `trailing-clear-warning-count.md` and `trailing-clear-discarded-wait.md` are superseded
and retired by `plans/queue/acp-supervisor-prompt-queue.md` on `main`; all three are excluded from this stack.)

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/direct-agent-clear-recovery/01-clear-unwritten-gap`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-unwritten-gap.md` (`review_feedback_queue/trailing-clear-unwritten-gap.md`)
2. PR 02 (`plan/direct-agent-clear-recovery/02-clear-oversize-reply`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-oversize-reply.md` (`review_feedback_queue/trailing-clear-oversize-reply.md`)
3. PR 03 (`plan/direct-agent-clear-recovery/03-clear-stale-click`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-stale-click.md` (`review_feedback_queue/trailing-clear-stale-click.md`)
4. PR 04 (`plan/direct-agent-clear-recovery/04-clear-setting-reply-lost`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-setting-reply-lost.md` (`review_feedback_queue/trailing-clear-setting-reply-lost.md`)
5. PR 05 (`plan/direct-agent-clear-recovery/05-clear-stale-capture`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-stale-capture.md` (`review_feedback_queue/trailing-clear-stale-capture.md`)
6. PR 06 (`plan/direct-agent-clear-recovery/06-checkpoint-inconsistent-turn`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-checkpoint-inconsistent-turn.md` (`review_feedback_queue/trailing-checkpoint-inconsistent-turn.md`)
7. PR 07 (`plan/direct-agent-clear-recovery/07-clear-reconnected-warning`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-reconnected-warning.md` (`review_feedback_queue/trailing-clear-reconnected-warning.md`)
8. PR 08 (`plan/direct-agent-clear-recovery/08-clear-setting-fallback`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-setting-fallback.md` (`review_feedback_queue/trailing-clear-setting-fallback.md`)
9. PR 09 (`plan/direct-agent-clear-recovery/09-clear-unlisted-effort`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-unlisted-effort.md` (`review_feedback_queue/trailing-clear-unlisted-effort.md`)
10. PR 10 (`plan/direct-agent-clear-recovery/10-conflicting-guarded-mode`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-conflicting-guarded-mode.md` (`review_feedback_queue/trailing-conflicting-guarded-mode.md`)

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
- **Superseded items:** `trailing-checkpoint-held-batch.md` was resolved by `agent-launch-and-mode.md`, and
  `trailing-clear-warning-count.md` and `trailing-clear-discarded-wait.md` (including their earlier `R-QHC43`,
  `R-BWGME`, `R-ZE9PQ`, and `R-05KGH` edits) are superseded and retired by `plans/queue/acp-supervisor-prompt-queue.md`.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-clear-unwritten-gap.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:1134-1164, Core::reconcile classifies an accepted-but-unwritten
  intent (start < input_accepted, end <= input_accepted, end > input_written, stdin open) as intent.inherited = true. In
  Core::on_gap (runtime.rs:636-641), unsent is built with .filter(|intent| !intent.sent && !intent.inherited), excluding
  inherited intents. Consequently, when an adoption Info proves both input_written <= intent.start and an existing
  journal gap ends at gap.to <= info.end (so no byte of the clear request had been written to stdin when the lost output
  occurred, per crates/agent-host/CONTRACT.md R-2EFTN and R-BEYC2), AcpDriver::on_gap (acp.rs:2407-2413) sees
  clear_request_unsent(unsent) == false, calls clear_cut_short, returns to Phase::Ready, sends held prompts to the old
  conversation, and later ignores the agent's session/new reply (acp.rs:1708-1713) even though the host remains
  committed to writing the original request. Direct-agent CONTRACT.md R-BWGME explicitly exempts a request "not yet
  handed to the agent, whose answer the lost output cannot have held", and R-650Q4 requires waiting on
  accepted-but-unwritten messages. Neither plans/queue/clear-and-restart.md nor any other queued plan covers this path.
  Live unacknowledged writes (before Info proves non-delivery) remain ambiguous and out of scope; runtime execution not
  run.
- Decision: Accepted Q1 per-item recommendation (`fix code`: The host already reports the exact input and output
  positions needed at reconnect to prove the clear request had not reached the agent yet, so keeping the clear alive is
  a small, localized fix that avoids sending prompts to the wrong conversation.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Record the adoption Info watermarks (input_written and output end) when reconciling inherited
  intents so Core::on_gap treats an inherited clear request (OutboundKind::NewConversation or OutboundKind::ClearSetup)
  as unsent whenever adoption Info proves input_written <= intent.start and gap.to <= adoption_end (without resending
  the inherited message, per R-650Q4 and R-BWGME). Add regression tests covering adopted unwritten clear/setup requests
  with a pre-existing journal gap while keeping ambiguous live writes and post-Info gaps giving up as before. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-clear-oversize-reply.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:242-244,256-259,555-569, stdout lines exceeding MAX_PARTIAL (4
  MiB, checkpoint.rs:85) are dropped and Core::on_output only emits a warning NoticeKind::Warning ("ignored a message
  from the agent longer than 4 MiB") without notifying the driver. When the dropped line was the agent's reply to a
  clear's session/new or setup step (Call::NewConversation, Call::SetMode/SetConfig with startup: true), AcpDriver stays
  in Phase::Clearing (acp.rs:1230,1301,2496) with that pending request in state.requests. Phase::Clearing maps to
  DriverPhase::Ready (session shows Idle), takes_prompt_now() requires Phase::Ready so all subsequent prompts queue
  indefinitely (acp.rs:1634,2266), and further /clear attempts hit new_conversation_refusal() ("a fresh conversation is
  already being started", acp.rs:1230), discarding held prompts without unblocking new conversations. Neither on_gap nor
  broken-stdin recovery triggers. R-BWGME (direct_agent/CONTRACT.md:543-548) specifies lost-output recovery by citing
  R-2G0T3 (journal gaps), not explicitly overlong dropped lines. No evidence real ACP clear replies approach 4 MiB; not
  covered by queued plans, BUGS.md, or FILTER.md (persists in checkpoints until Restart). Runtime execution not run.
- Decision: Accepted Q1 per-item recommendation (`fix code`: A dropped protocol message is genuinely lost output, and
  routing it through the existing lost-output recovery path is a small fix that prevents a permanent silent wedge while
  keeping Guarded fail-closed.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: When Core::on_output drops an overlong stdout line while the driver is waiting on protocol
  output, route that loss through the driver's lost-output recovery (preserving Guarded fail-closed semantics under
  R-3CZP5 and message ordering) so an oversized reply to /clear (or startup/setup) cannot leave the session wedged in
  Phase::Clearing. Add regression tests for an oversized session/new and clear-setup reply. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-clear-stale-click.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/gui/farhelm-gui/src/direct_agent/slash.rs:762,823-826, row() builds each slash-menu OptionRow with an on_click
  closure capturing only entry and WeakEntity<DirectAgentView>, not the drawn attachment ID (view.attachment). In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:1082-1099,1181-1190,1253-1299, deliver() can process
  StreamState::Attached(new_attachment), Snapshot, and ReplayComplete in a single update batch, updating self.attachment
  and self.live = true before GPUI repaints. In vendor/gpui-pre/src/window.rs:6429-6463, dispatch_mouse_event dispatches
  against rendered_frame.mouse_listeners without flushing dirty views (unlike dispatch_key_event at :6510). A click
  completing on the still-rendered /clear row invokes run_slash_entry -> run_slash (view.rs:1991-2104), which reads the
  new live self.attachment and sends DirectAgentInput::NewConversation to the replacement attachment before its
  transcript is ever drawn. Neither plans/queue/slash-command-selection.md PR 07 (trailing-slash-release-undo.md, which
  checks same open menu and unchanged draft — neither of which changes on stream reattach) nor
  plans/queue/clear-and-restart.md removes this cause. R-DT3YT and R-2TZ5M (prompt/CONTRACT.md) and R-G9KB0
  (CONTRACT/helm-connection.md) favor acting on the shown target, while R-5NHH8 and R-XRNS6 accept some sub-second early
  input without explicitly addressing cross-attachment /clear retargeting. Runtime/GUI execution not run.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Binding the click handler to the drawn connection is a
  tiny, clean change that prevents a click on the old transcript's menu from clearing a replacement conversation you
  have not seen yet.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Capture the drawn stream attachment ID (or equivalent rendered attachment identity) when
  constructing slash-menu row click handlers in crates/gui/farhelm-gui/src/direct_agent/slash.rs, and ignore the click
  in DirectAgentView::run_slash_entry if self.attachment has changed since the row was drawn. Add a GUI test verifying
  that a click on a rendered /clear row after a stream reattachment before redraw does not clear the replacement
  attachment, while an ordinary click on the same attachment still works. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-clear-setting-reply-lost.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/acp.rs:2351-2379, viewer SetConfigOption and SetMode inputs push a
  PendingRequest (Call::SetConfig/Call::SetMode with startup: false) into state.requests, removed only when a matching
  response arrives in on_response (acp.rs:1708-1714) or on_end (acp.rs:2455). In AcpDriver::on_gap (acp.rs:2423-2437),
  Phase::Ready withdraws permissions and marks any open turn uncertain, but leaves state.requests untouched. Because
  new_conversation_refusal() (acp.rs:1239-1242) refuses to open a new conversation whenever
  !self.state.requests.is_empty() ("the agent has not answered earlier changes yet. Try /clear again after it answers"),
  an output gap that consumes a setting reply permanently disables opening a new conversation via /clear for the rest of
  the run (persisted across checkpoints in state.requests); subsequent /clear attempts still discard held prompts
  (acp.rs:1271-1283) and refuse to clear until session Restart. R-BWGME requires refusing while a setting change is
  unanswered, and R-2G0T3 covers gap recovery for permissions and turns without addressing orphaned setting requests.
  Not covered by plans/queue/clear-and-restart.md, BUGS.md, or FILTER.md (state persists in checkpoints until Restart,
  disqualifying the self-correcting glitch filter). Runtime execution not run.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Mirroring the existing gap recovery for permissions and
  turns is a tiny, safe fix (late replies are already ignored by ID) that eliminates a permanent stuck state until
  Restart.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In AcpDriver::on_gap (Phase::Ready), retire pending non-startup SetMode and SetConfig requests
  whose replies may have been lost in the gap (emitting a warning notice so the user knows the setting change outcome is
  uncertain), letting subsequent /clear requests proceed while on_response continues to ignore any late reply by ID. Add
  a unit test verifying /clear succeeds after a gap consumes a setting reply. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-clear-stale-capture.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:2019-2042, refresh() reads (core.status(), core.intents.len())
  under shared.state.lock(), drops the guard, and then publishes to shared.unwritten and shared.status watch channels
  outside the lock. DirectAgentHandle::input() (runtime.rs:1802) and the host task serve()
  (runtime.rs:2210,2227,2258,2268,2280) both call refresh() concurrently. If an input call reads an older status
  (conversation = old_id) while /clear is pending, gets preempted after releasing the lock, serve() applies session/new
  (conversation = new_id) and publishes it, and commit_direct_conversation() (service/core/direct_agents.rs:1550-1587)
  commits new_id to the store, then the preempted input thread can resume and overwrite shared.status back to old_id.
  Because first_commit_attempt() (runtime.rs:1722-1732) tracks only the single most recent string, a ticker round before
  serve() refreshes again will persist old_id back to the store and in-memory capture mirror. Mitigations verified in
  code: DirectAgentHandle::input immediately calls shared.wake.notify_one() (runtime.rs:1803), waking serve() to call
  refresh() again (runtime.rs:2258,2270) and heal shared.status; and while the core is live, restart_carry()
  (service/core/direct_agents.rs:389-399,1756-1761) checks carried_run() under the state lock and refuses an unnamed
  Restart with a retryable error rather than silently resuming old_id. Not covered_spec by R-BPTZ2 (which covers brief
  windows before Farhelm learns of a replacement, not regressing an already-committed capture) or FILTER.md (briefly
  writes stale ID durably to SQLite). Fix is trivial: call send_if_modified for shared.unwritten and shared.status
  before dropping guard in refresh() (both are synchronous non-blocking calls). Runtime execution not run.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Publishing the status channel inside the lock that already
  read the status is a trivial, zero-risk fix that permanently closes an entire class of out-of-order status updates.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/runtime.rs, publish shared.unwritten and
  shared.status inside the shared.state lock in refresh() (or reject stale publishes by monotonic sequence number) so
  concurrent callers can never publish an older CoreStatus over a newer one. Add a unit test verifying status
  publication cannot regress a newer conversation ID. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-checkpoint-inconsistent-turn.md`

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:621-715,1080-1088,1580-1583,1805-1835 and
  runtime.rs:583-591,2165-2186 on main (04a8d5a6). AcpDriver::restore validates list lengths, byte budgets, and
  output/permission payloads, but not cross-field invariants between phase, turn, requests, and startup. A malformed
  checkpoint combining Configuring (or Clearing), an active turn with mid_turn_prompts=false, an outstanding startup
  SetMode/SetConfig RPC, and a StartupStep::Prompt passes restore inside spawn_blocking. A later matching stdout reply
  executes outside spawn_blocking under the state mutex, reaches send_prompt, and panics on
  debug_assert!(self.mid_turn_open()) in debug builds (poisoning the lock) or silently supersedes the non-mid-turn turn
  and sends the startup prompt in release builds. Similarly an inconsistent Clearing checkpoint with StartupStep::Prompt
  can replay a launch prompt. No legitimate Farhelm writer produces this state, but R-HADPJ
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:308-310) requires malformed or hostile blobs to be refused
  without a panic. Not clearly_settled because selecting exact cross-field invariants without risking rejection of valid
  format-1/format-2 states has multiple reasonable shapes.
- Decision: Accepted Q2 per-item recommendation (`fix code`: The supervisor's checkpoint contract explicitly treats
  saved blobs as untrusted and forbids panics; rejecting obviously impossible phase/turn/startup combinations during
  restore is a small, clean defensive fix.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Add cross-field invariant validation in AcpDriver::restore
  (crates/farhelm-supervisor/src/direct_agent/acp.rs) rejecting impossible combinations of phase, active turn, startup
  steps, and pending startup/clear requests (for example, StartupStep::Prompt in Clearing or an active turn while still
  Configuring/Initializing/Opening/NotStarted) so malformed checkpoints are refused cleanly as Unusable under R-HADPJ
  without breaking any valid format-1 or format-2 golden checkpoint (R-AE47K). Add regression tests covering adoption
  and subsequent stdout replies. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 07: `trailing-clear-reconnected-warning.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6, including after #5301) in
  crates/gui/farhelm-gui/src/direct_agent/view.rs:308-309,1168-1175,1268-1289,2056-2060,2837-2846,3351-3368,3895-3902.
  The prompt editor stays enabled while connecting/reconnecting (composer() hides only when inert or closed). Submitting
  /clear while !is_live() sets clear_refusal = Some(NOT_CONNECTED_TEXT) (and /model or /effort sets refusal =
  Some(note(NOT_CONNECTED_TEXT))). On catch-up/going live, output() clears only NOT_READY_TEXT (1168-1175), went_live()
  clears only attachments' not-connected refusal (1273-1275) without clearing clear_refusal or refusal, and render()
  clears only PICK_GONE_TEXT (3895-3902). Thus NOT_CONNECTED_TEXT stays rendered beside the 'Agent ready' row and '●
  ready' header until the user edits the draft or runs another command. Not covered by any queued plan, spec exception,
  BUGS.md, or FILTER.md.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Clearing the 'not connected right now' refusal when the
  attachment goes live is a few lines right alongside the existing attachment reconnect cleanup, and removes an obvious
  contradiction right next to the ready indicator.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/view.rs::went_live, clear NOT_CONNECTED_TEXT from
  clear_refusal (and from refusal, for /model and /effort) when the attachment goes live, without clearing
  stale-selection warnings, discard counts, or other notices. Add a GUI regression test covering submitting /clear
  during initial catch-up followed by a Ready snapshot. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-clear-setting-fallback.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6) for 2/2 sub-items; vendor occurrence of non-error fallback replies
  is unverified. 1. clear/l30: When `session/new` omits `configOptions` (acp.rs:1405-1408,1424-1434),
  `new_conversation_opened` queues `StartupStep::Carry { setting, value, unknown: true }` and `next_startup_step` sends
  `session/set_config_option` (`Call::SetConfig { option_id, value, startup: true }`, acp.rs:1089-1097,1140-1157). In
  `on_response` (acp.rs:1837-1880), an `Ok(result)` carrying `Some(options)` calls
  `self.reported_config_options(config_options(&options))`, emits `SessionMetaUpdated`, and advances to
  `next_startup_step` without checking whether `option_id` actually took `value` (or even offers it). If the agent
  silently fell back in a non-error reply, no warning is emitted despite R-BWGME
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:532-533: "a model or effort the new conversation does not
  offer is a warning, leaving the agent's own"). 2. slash/l44: For a user-initiated `/model` or `/effort` command
  (`view.rs:2040-2104` -> `acp.rs:2351-2365`, `startup: false`), `view.rs` clears the draft on dispatch, and
  `acp.rs:1844-1876` shares the same `Call::SetConfig` response handler: it warns only on JSON-RPC `Err`, silently
  accepting a non-error `Ok` reply whose `configOptions` explicitly report `option_id` still at its previous value. The
  status line updates to the reported value with no explanation that the requested change was not applied (R-QHC43,
  CONTRACT/global.md R-0GZCQ). Not covered_plan (none of the queued plans touch `Call::SetConfig` response validation)
  and not clearly_settled (handling concurrent/superseding in-flight `SetConfig` requests and distinguishing
  partial/omitted metadata from explicit refusal is a small design choice, and whether any real agent returns `Ok`
  instead of an RPC error on a rejected setting is unverified).
- Decision: Accepted Q2 per-item recommendation (`fix code`: Checking the returned setting value in the single shared
  reply handler is a small, self-contained fix (~15–20 lines plus tests) that closes both `/clear` and manual
  `/model`/`/effort` silent fallbacks cleanly, though discarding is also reasonable if you expect agents to report
  rejections as protocol errors.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/acp.rs (`on_response` for `Call::SetConfig`), when
  an `Ok` reply includes `configOptions` and no later `Call::SetConfig` for the same `option_id` is still in flight,
  check whether the returned option reflects the requested `value`; if the returned `configOptions` explicitly show a
  different active value (or no longer offer `value`), emit a `NoticeKind::Warning` (distinguishing carried-setting
  fallback during `/clear` per R-BWGME from a manual `/model`/`/effort` mismatch per R-0GZCQ/R-QHC43) while keeping the
  agent's actual reported metadata. Add unit tests in `acp/tests.rs` covering both carried clear fallback and manual
  setting mismatch (plus a superseded-request test so an earlier superseded change does not falsely warn). If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-clear-unlisted-effort.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). `acp/tests.rs:3195-3237`
  (`a_carried_setting_matches_choice_ids_only`) explicitly tests and supports an agent advertising a `ConfigOption`
  whose `currentValue` (`"high"`) is not listed in its `options` array (`["hi", "lo"]`); `config_options`
  (acp.rs:2774-2807) and wire validation (crates/farhelm-proto/src/direct_agent.rs:638-647) retain that state. If the
  user then runs a SECOND `/clear` and the agent's `session/new` reply omits `configOptions`
  (`result.config_options == None`): - `new_conversation_opened` (acp.rs:1387-1408,1424-1434) keeps the old
  `meta.config_options` (where `option.current == "high"`, `choices == [hi, lo]`) and queues
  `StartupStep::Carry { setting: Effort, value: "high", unknown: true }`. - `next_startup_step` calls
  `carried_choice(&self.state.meta, ConfigCategory::Effort, "high", true)` (acp.rs:1093,2857-2875). - Because
  `unknown == true`, `carried_choice` skips the `if !unknown && ...` branch and runs
  `options.find(|option| option.choices.iter().any(|choice| choice.id == value))` against the OLD options' `choices`
  list. Since `"high"` was only in `option.current` and not in `option.choices`, it returns `CarriedChoice::NotOffered`.
  - `acp.rs:1098-1107` then skips sending `session/set_config_option` and emits a false warning:
    `"the new conversation does not offer effort high; it keeps the agent's own"`—even though the new conversation
    reported no options at all. Governing rules: R-A6JEC
    (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:425-430) and R-BWGME:532-533. Not clearly_settled because
    there are two implementation shapes (matching `option.current == value` in `carried_choice` when `unknown == true`
    without changing checkpoint format v2, vs carrying `option_id` in `StartupStep::Carry` which would touch frozen
    format v2 under R-AE47K) and it is a narrow edge case the maintainer may choose to discard. Not covered_plan or
    covered_filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Fixing this in the setting lookup is a tiny (~3-line)
  change that requires no checkpoint format change and eliminates a clear logic bug and misleading warning, though
  discarding is also reasonable given the unusual sequence of agent replies required.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/acp.rs (`carried_choice`), when `unknown` is true
  (the new conversation reported no `configOptions` yet so `meta.config_options` holds the previous conversation's
  options), match an option of the category if `option.current == value` as well as if `value` appears in
  `option.choices`, without changing the frozen checkpoint format 2 (`StartupStep::Carry`, R-AE47K). Extend the test
  coverage in `acp/tests.rs` (alongside `a_carried_setting_matches_choice_ids_only`) to run a second `/clear` whose
  `session/new` omits `configOptions` and verify `session/set_config_option` is sent with no false warning. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 10: `trailing-conflicting-guarded-mode.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6); vendor occurrence of a conflicting mode ID/name is unverified. In
  crates/farhelm-supervisor/src/direct_agent/antigravity.rs:84,105-116: - `is_guarded_mode(mode_id)` checks ONLY
  `mode_id` against `["auto", "default"]` (case-insensitive). - `is_unrestricted_mode(mode)` checks
  `format!("{} {}", mode.id, mode.name)` for `["yolo", "bypass", "skip", "dangerous"]`. If an agent advertises a mode
  with ID `"auto"` or `"default"` whose name contains one of those unrestricted words (e.g.
  `{ id: "auto", name: "Bypass permissions" }`):
  1. `mode_changed` (acp.rs:1203-1211) sees `is_unrestricted_mode(mode) == true` and latches `self.state.yolo = true`.
  2. During a Guarded `/clear`, both `next_startup_step` (acp.rs:1061-1070) and `clear_cut_short` (acp.rs:1485-1494)
     check `self.current_mode_is_unrestricted()` -> `true`, and call `self.guard_not_applied(...)`
     (acp.rs:1019-1040). 3. `guard_not_applied` immediately checks `if self.current_mode_is_guarded() { return false; }`
     (acp.rs:1020-1022), which returns `true` by ID alone, vetoing the failure and releasing held prompts into the new
     conversation on the very same mode report that just latched YOLO! Also `guarded_mode(&modes)`
     (antigravity.rs:96-103) picks `"auto"`/`"default"` without excluding modes that `is_unrestricted_mode` flags. Not
     covered_plan: plans/queue/agent-launch-and-mode.md PR 03 (`trailing-direct-agent-mode-update-bypasses-guarded.md`)
     fixes checking Guarded across startup/clear updates, not the `is_guarded_mode` vs `is_unrestricted_mode`
     contradiction in `antigravity.rs`. Not clearly_settled: R-3CZP5
     (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:482-496) names `auto`/`default` as Guarded without
     specifying precedence when a mode's name contradicts its ID, so fail-closed vs ID-precedence is a small design
     choice. Bucket remains `other` (`could_be_highest: false`) per review_feedback_queue/AGENTS.md: actual unguarded
     execution requires a real agent both advertising an `auto`/`default` mode named like YOLO/bypass and skipping
     approvals in it, which has no evidence in shipped code or vendor observations.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Making the Guarded check refuse any mode that the adapter
  itself classifies as unrestricted is a tiny, fail-closed consistency fix (~5 lines plus a test) that eliminates an
  obvious self-contradiction in the safety check, even though no vendor is currently known to send such a mode.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Resolve the `is_guarded_mode` vs `is_unrestricted_mode` contradiction in
  crates/farhelm-supervisor/src/direct_agent/antigravity.rs and `acp.rs` so a listed mode classified as unrestricted is
  never selected by `guarded_mode` or accepted by `current_mode_is_guarded` (fail closed when ID and name conflict),
  keeping live clear setup and gap-recovery branches consistent. Add a unit test in `acp/tests.rs` (alongside
  `a_guarded_clear_that_turns_unrestricted_during_setup_fails_the_run`) covering both normal completion and gap recovery
  with a conflicting mode ID/name. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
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

Audited the remaining 10 PRs of `direct-agent-clear-recovery` against the codebase and upstream plans (former
`trailing-checkpoint-held-batch.md` was resolved by `agent-launch-and-mode.md` on `main`, and
`trailing-clear-warning-count.md` + `trailing-clear-discarded-wait.md` are superseded and retired by
`acp-supervisor-prompt-queue.md`). No unnecessary subsystems are proposed, and 5 concrete simplifications/hazards guide
execution: (1) PR 03 shares `slash::row`/`run_slash_entry` with `slash-command-selection.md` PR 07 (included in
`Dependencies`); (2) PR 01 should store transient `unwritten_through` on `Intent` and reuse
`DirectAgentDriver::on_gap(&unsent, ...)` instead of coupling to `Core::replay_end`; (3) PR 02 should return ordered
`Vec<Line>` from `Lines::feed` and reuse `DirectAgentDriver::on_gap` via a shared `Core` helper without emitting
`OutputGap`; (4) PR 05 (`trailing-clear-stale-capture.md`) should publish inside `shared.state.lock()` rather than
adding sequence-number tracking; (5) PR 06 (`trailing-checkpoint-inconsistent-turn.md`) must not reject `Phase::Failed`
with non-empty `startup` (produced by legacy `AcpDriver::on_end` under R-AE47K) and must also reject
multi-`Prompt`/multi-`startup:true` RPC combinations. All remaining PRs are minimal and clean. No unresolved user
questions remain.

- PR 01 (`trailing-clear-unwritten-gap.md`): `crates/farhelm-supervisor/src/direct_agent/runtime.rs` — add transient
  `unwritten_through: Option<u64>` to `Intent`, set to `Some(info.end)` in `Core::reconcile` when `intent.inherited` and
  `info.input_written <= start`, and widen `Core::on_gap`'s existing `unsent` filter to reuse
  `DirectAgentDriver::on_gap` / `AcpDriver::clear_request_unsent` without coupling to `Core::replay_end`.
- PR 02 (`trailing-clear-oversize-reply.md`): `crates/farhelm-supervisor/src/direct_agent/runtime.rs` — have
  `Lines::feed` return ordered `Vec<Line>` (`Complete(Vec<u8>) | Overlong`) and extract a small
  `Core::notify_driver_lost_output` helper shared by `Core::on_gap` and `Core::on_output` (`Stream::Stdout`
  `Line::Overlong`) to invoke `DirectAgentDriver::on_gap` after the existing 4 MiB warning notice without emitting
  `OutputGap`.
- PR 03 (`trailing-clear-stale-click.md`): `crates/gui/farhelm-gui/src/direct_agent/slash.rs` & `view.rs` — read
  `view.read(cx).attachment` in `SlashMenu::render`, fold `drawn_attachment: Option<AttachmentId>` into `slash::row`'s
  click binding (extending `slash-command-selection.md` PR 07), and ignore the click in
  `DirectAgentView::run_slash_entry` when `self.attachment != drawn_attachment`.
- PR 04 (`trailing-clear-setting-reply-lost.md`): `crates/farhelm-supervisor/src/direct_agent/acp.rs` — in
  `AcpDriver::on_gap` (`Phase::Ready`), retain out
  `Call::SetMode { startup: false } | Call::SetConfig { startup: false }` from `self.state.requests` and emit one
  warning notice if non-empty, relying on existing ignore-by-ID in `on_response` (no `OutboundKind` or checkpoint
  change).
- PR 05 (`trailing-clear-stale-capture.md`): `crates/farhelm-supervisor/src/direct_agent/runtime.rs` — move
  `shared.unwritten.send_if_modified` and `shared.status.send_if_modified` inside the existing `shared.state.lock()`
  guard in `refresh()` (no sequence counter needed).
- PR 06 (`trailing-checkpoint-inconsistent-turn.md`): `crates/farhelm-supervisor/src/direct_agent/acp.rs` — extend
  `AcpDriver::restore` (building on `direct-agent-runtime-stability` PR 09) with cross-field phase/turn/startup/request
  validation (forbid `turn` outside `Ready`, forbid `StartupStep::Prompt` in `Clearing`, allow at most one trailing
  `Prompt` and one pending `startup: true` RPC in `Configuring`, allow PR 09's deferred-effort step, and do NOT reject
  `Phase::Failed` with leftover `startup` from legacy `on_end` checkpoints under R-AE47K).
- PR 07 (`trailing-clear-reconnected-warning.md`): `crates/gui/farhelm-gui/src/direct_agent/view.rs` — clear
  `NOT_CONNECTED_TEXT` from `clear_refusal` and `refusal` in `DirectAgentView::went_live` alongside
  `attachments.live(cx)` (mirroring `NOT_READY_TEXT` at lines 1168-1175).
- PR 08 (`trailing-clear-setting-fallback.md`): `crates/farhelm-supervisor/src/direct_agent/acp.rs` — in
  `AcpDriver::on_response` (`Call::SetConfig`), when `Ok` returns `Some(options)` and no later `PendingRpc`
  (`req.id > id`) targets the same `option_id`, warn if `option_id` is absent or its `current != value`, distinguishing
  `Phase::Clearing` from launch/manual wording.
- PR 09 (`trailing-clear-unlisted-effort.md`): `crates/farhelm-supervisor/src/direct_agent/acp.rs` — in
  `carried_choice`, match `(unknown && option.current == value)` alongside `option.choices` with no checkpoint format
  change.
- PR 10 (`trailing-conflicting-guarded-mode.md`): `crates/farhelm-supervisor/src/direct_agent/antigravity.rs` & `acp.rs`
  — exclude `self.is_unrestricted_mode(mode)` in `AntigravityAcp::guarded_mode` and require
  `!self.current_mode_is_unrestricted()` in `AcpDriver::current_mode_is_guarded` without changing the `AcpAdapter` trait
  signature.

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
`cargo xtask records path plan/direct-agent-clear-recovery` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/direct-agent-clear-recovery/*`
PRs exist on GitHub, read the entire log, all open `plan/direct-agent-clear-recovery/*` PRs, and any `## Decisions`
section on `main@origin`, cross-check against GitHub (GitHub is authoritative for what was pushed), and complete the
resume check per `plans/.agents/executing.md`, "Executing one plan", step 7 before doing new work. If neither exists,
this is a fresh start.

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
  on `main@origin` (or on this plan's own open `plan/direct-agent-clear-recovery/*` PRs when resuming, after a careful
  rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/direct-agent-clear-recovery/<nn>-<short-name>` (for example
  `plan/direct-agent-clear-recovery/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/direct-agent-clear-recovery/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/direct-agent-clear-recovery executor -m 'push <bookmark>'`), then push
  the bookmark, and log the pushed commit ID in `plan/direct-agent-clear-recovery`'s `log.md`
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

- **Status file:** `farhelm-plan-direct-agent-clear-recovery-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/direct-agent-clear-recovery`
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

Log major design and implementation decisions in `plan/direct-agent-clear-recovery`'s `log.md` as they happen with a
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

This goal is done when the linear stack of open draft `plan/direct-agent-clear-recovery/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/direct-agents.md CONTRACT/global.md CONTRACT/helm-connection.md crates/agent-host/CONTRACT.md crates/farhelm-proto/src/direct_agent.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/antigravity.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/gui/farhelm-gui/src/direct_agent/slash.rs crates/gui/farhelm-gui/src/direct_agent/transcript.rs crates/gui/farhelm-gui/src/direct_agent/view.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part durability-and-upgrades
python3 -B scripts/spec-for --part sessions-restart
```

### Must honor

- R-0GZCQ (CONTRACT/global.md): Surface concrete warnings/errors on failures, including silent /model or /effort
  fallbacks (PR 11).
- R-48XTJ (INTERNALS.md): Keep per-harness mode and conversation logic in the adapter seam with no harness comparisons
  in shared code (PR 04, PR 13).
- R-0STE1 (CONTRACT/direct-agents.md): Keep startup, ready cue, failed /clear, and lost-connection states accurate
  across recovery paths.
- R-ATSYP (CONTRACT/direct-agents.md): Preserve local prompt queue ordering, Esc behavior, and /clear discard semantics.
- R-RRTQ6 (CONTRACT/direct-agents.md): Keep live sessions and mid-clear runs durable in the agent host across supervisor
  restarts (PR 01, PR 08).
- R-VVYHG (CONTRACT/direct-agents.md): Keep output-gap notices for output lost past the host journal bound.
- R-0HQSX (CONTRACT/direct-agents.md): Keep transcript viewable with calm status line after failed start or failed clear
  (PR 04, PR 13).
- R-TVR0D (CONTRACT/direct-agents.md): Keep every host/agent string escaped in notices, warnings, and menu rows.
- R-G9KB0 (CONTRACT/helm-connection.md): Act on the shown frame's attachment on slash-menu row clicks and ignore stale
  cross-attachment clicks (PR 03).
- R-QJB3P (CONTRACT/launch-agent-options.md): Never allow a Guarded launch or clear to run in an unrestricted mode (PR
  02, PR 13).
- R-X38P6 (CONTRACT/harness-antigravity.md): Keep Antigravity (ACP) Guarded mode enforced over the protocol (PR 13).
- R-3VMY2 (CONTRACT/sessions-restart.md): Keep Restart resuming the session's true captured conversation (PR 06).
- R-H4XZZ (CONTRACT/sessions-restart.md): Keep conversation identity sourced only from accepted protocol reports without
  stale regressions (PR 06).
- R-BEYC2 (crates/agent-host/CONTRACT.md): Rely strictly on InfoReply's point-in-time input_written and end semantics
  for adoption gap proof (PR 01).
- R-2EFTN (crates/agent-host/CONTRACT.md): Never resend input the agent host has already accepted (PR 01).
- R-N0Z5E (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep clear Idle while opening, fail cleanly to Error
  on unguarded clear or oversized opening ID, and keep setting fallback warnings non-fatal.
- R-AE47K (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep frozen checkpoint formats 1 and 2 unchanged and
  all golden blobs adoptable (PR 01, PR 04, PR 08, PR 12).
- R-HADPJ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Refuse malformed or inconsistent checkpoints cleanly
  without panicking and leave the live host untouched (PR 04, PR 08).
- R-PS4ZX (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep checkpoints and released held-prompt batches
  within host and decode bounds even at max conversation ID length (PR 04).
- R-650Q4 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Never resend accepted unwritten input (PR 01) and do
  not set unrecorded_discard on broken-stdin clear_undelivered (PR 09).
- R-A6JEC (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Match carried model/effort by choice ID alone,
  including unlisted active current values when a clear omits configOptions (PR 12).
- R-D4659 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep held prompts queued through an active clear and
  released only into the settled conversation (PR 01, PR 02, PR 09, PR 13).
- R-S4ME6 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep mid-turn prompt release gated on pending
  permissions, cancels, and active clears.
- R-CR9TC (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Preserve the runtime / ACP driver / Antigravity
  adapter three-layer separation.
- R-FTVTY (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Keep frozen checkpoint fields strict and stream
  parts tolerant (PR 08, PR 12).
- R-K32D7 (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Keep protocol conversation capture monotonic across
  concurrent status publishes (PR 06).
- R-BQ832 (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Keep Restart carry checks consistent with monotonic
  runtime status (PR 06).
- R-A70GF (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Never resend prompts and clear held-prompt rows when a
  refreshed snapshot empties queued_prompts (PR 09).
- R-67S0N (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Keep all host/agent strings rendered through host-text
  escaping.
- R-F20D9 (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Keep discard counts distinct from upload/delivery
  warnings and intact when clearing NOT_CONNECTED_TEXT (PR 10).
- R-89Q4W (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Unblock local send gate once a refreshed snapshot
  clears transcript.held (PR 09).
- R-51AQN (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep slash-menu clicks non-focusing and
  attachment-bound (PR 03) and clear only NOT_CONNECTED_TEXT on went_live (PR 10).
- R-DT3YT (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Bind click handlers to the drawn attachment snapshot (PR 03).
- R-2TZ5M (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Refuse/ignore clicks whose target attachment changed before
  redraw (PR 03).
- R-1A6DV (crates/gui/farhelm-gui/src/components/CONTRACT.md): Keep slash-menu OptionRow controls non-focusing (PR 03).
- R-G645K (crates/gui/INTERNALS.md): Keep GUI production code free of unwrap/expect (PR 03, PR 10).
- R-WKWRY (crates/INTERNALS.md): Keep cargo clippy --all-targets -- -D warnings green across all PRs.
- R-STXSN (INTERNALS.md): Resolve observable product-vs-module spec disagreements through the product part and
  maintainer decision, never silently.
- R-SMCM7 (INTERNALS.md): Treat maintainer-confirmed decisions (such as R-QHC43) as binding intended behavior.
- R-F64VS (INTERNALS.md): Surface conflicts with maintainer-confirmed decisions before changing them.
- R-4DGJ9 (INTERNALS.md): Reconcile detailed contracts and mapped docs pages (including work-in-a-session.mdx) whenever
  a confirmed decision changes.
- R-48XTJ (INTERNALS.md): Keep per-harness Guarded/unrestricted mode classification inside AcpAdapter (antigravity.rs),
  never branching on individual harnesses in shared code.
- R-WT3JB (INTERNALS.md): Confine new restore-time consistency validation (PR 08) to the untrusted external checkpoint
  boundary (R-HADPJ).
- R-7NVTN (INTERNALS.md): Add no startup sweep, inter-process lock, or ownership marker.
- R-0GZCQ (CONTRACT/global.md): Surface concrete warnings/errors for oversized clear replies, gap-retired setting
  requests, dropped held prompts, and silent setting fallbacks without hiding real failures.
- R-BN9KY (CONTRACT/global.md): Treat agent-supplied sessionId, mode metadata, and restored checkpoints as untrusted;
  bound, validate, and fail closed without panicking.
- R-569FE (CONTRACT/global.md): Guard against stale /clear clicks on an unseen replacement attachment and conflicting
  agent output.
- R-Y06B7 (CONTRACT/global.md): Keep supervisor adoption of agent hosts sound across restarts.
- R-VVQ91 (CONTRACT/global.md): Keep session conversation capture metadata durable and monotonic.
- R-B9WN9 (CONTRACT/global.md): Keep all changes confined to experimental direct agents without displacing raw terminal
  mode.
- R-MG4R6 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep the direct-agent wire stream protocol-neutral and
  RESTART_SEPARATOR unchanged.
- R-119V8 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep new_conversation fieldless and protocol-neutral.
- R-W3HK1 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep direct-agent t-tagged JSON framing unchanged.
- R-6A50T (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Refresh viewer snapshots without a UserPrompt delivery
  event whenever a nonempty held prompt queue is discarded (including clear_undelivered in PR 09).
- R-77XBE (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Preserve hardened direct-agent wire decode bounds.
- R-7KWMV (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Preserve 1 MiB output, 64 KiB input, and 60 KiB prompt
  ceilings.
- R-BXCXR (crates/farhelm-proto/src/direct_agent/INTERNALS.md): Keep exhaustive variant sample coverage unchanged.
- R-AF6SM (crates/farhelm-proto/CONTRACT.md): Preserve helm-supervisor hello protocol compatibility.
- R-GHG95 (crates/farhelm-proto/CONTRACT.md): Make no wire-incompatible changes within a shipped protocol version.
- R-BHMV9 (crates/farhelm-proto/CONTRACT.md): Bump protocol version only if wire messages or relied-on wire behavior
  change (none planned).
- R-62WE3 (crates/farhelm-proto/CONTRACT.md): Keep shipped protocol message shapes unchanged.
- R-1RGP7 (crates/farhelm-proto/CONTRACT.md): Never drop agent events on the helm-supervisor stream for backpressure.
- R-5T2HF (crates/farhelm-proto/CONTRACT.md): Keep SessionInfo.last_activity_at and direct-agent status publication
  monotonic.
- R-HJEGZ (crates/farhelm-proto/src/grid/CONTRACT.md): Preserve direct-agent stream attachment selection.
- R-CWSC0 (crates/farhelm-proto/src/launch/CONTRACT.md): Preserve protocol-based direct-agent Restart capture integrity.
- R-50PZM (crates/farhelm-proto/src/launch/CONTRACT.md): Preserve fail-closed Guarded protocol-mode enforcement for
  direct agents.
- R-4DZA6 (crates/farhelm-helm/src/sessions/CONTRACT.md): Relay direct-agent messages unchanged while reading only t on
  input.
- R-G31KT (crates/farhelm-helm/src/sessions/CONTRACT.md): Use existing direct-agent viewer detach/reattach for fresh
  snapshots.
- R-E7RV8 (CONTRACT/notifications-alerts.md): Keep Antigravity (ACP) Waiting status exact and monotonic.
- R-5TEBF (CONTRACT/notifications-alerts.md): Preserve exact protocol-derived waiting detection.
- R-8XZ82 (CONTRACT/notifications-alerts.md): Avoid spurious direct-agent attention events from stale /clear clicks.
- R-QFDQ8 (crates/farhelm-helm/src/session_list/INTERNALS.md): Keep blocked-mark clearing by direct-agent input t tag
  intact without unintended stale GUI sends.
- R-X79PX (crates/farhelm-helm/src/session_list/CONTRACT.md): Keep new_conversation clearing blocked marks.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). (Earlier `R-QHC43`, `R-BWGME`, `R-ZE9PQ`, and `R-05KGH` entries belonged to
`trailing-clear-warning-count.md` and `trailing-clear-discarded-wait.md`, which are now superseded and retired by
`plans/queue/acp-supervisor-prompt-queue.md`.)

#### 1. `R-2G0T3` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-2G0T3: A pending permission request survives viewers leaving and supervisor restarts, and is answered by the
  >   option shown (bounds in detail). An output gap (journal eviction included) withdraws pending requests with a
  >   notice and makes the open turn uncertain, so a cancel ends it locally. The runtime still reads the first line
  >   after the gap if it is a whole message.
  >
  > Detail: When the journal evicted output the checkpoint had not yet covered, the runtime knows it has a gap: a
  > request it held may have been answered or withdrawn inside it, so it is withdrawn with a notice. A gap also makes
  > the turn in progress uncertain: a cancel then ends it locally rather than waiting on an agent whose turn may have
  > ended inside the gap. A whole message that is the first line after lost output is still read, whatever it is (an
  > answer a conversation clear waits for, R-BWGME, included), so it is not lost with the partial line before it.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-2G0T3: A pending permission request survives viewers leaving and supervisor restarts, and is answered by the
  >   option shown (bounds in detail). Lost output (journal eviction or a dropped overlong stdout line) withdraws
  >   pending permission requests with a notice, retires pending non-startup mode and setting changes with a warning in
  >   a ready session, and makes an open turn uncertain so a cancel ends it locally. The runtime still reads the first
  >   line after lost output if it is a whole message.
  >
  > Detail: When the journal evicted output the checkpoint had not yet covered, or when the runtime drops an overlong
  > stdout line (> 4 MiB) in stream order while the driver waits on protocol output, the runtime runs lost-output
  > recovery: a pending permission request it held may have been answered or withdrawn in the lost output, so it is
  > withdrawn with a notice; in a ready session, pending non-startup mode and setting change requests are retired with a
  > warning that their outcome is uncertain (letting a later `/clear` proceed, while late replies are ignored by ID);
  > and any turn in progress is marked uncertain so a cancel ends it locally rather than waiting on an agent whose turn
  > may have ended in the lost output. A whole message that is the first line after lost output is still read, whatever
  > it is (an answer a conversation clear waits for, R-BWGME, included), so it is not lost with the partial line before
  > it.

#### 2. `R-3CZP5` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail (lines 482–484): Guarded (R-QJB3P) is the agent's own asking mode (Antigravity (ACP): `auto`, else
  > `default`), applied before anything else. When it cannot be applied, because the agent offers no such mode or
  > refuses the switch, and the agent is not already in one, the run never goes on unguarded:

- **Approved / planned new text:**

  > Detail (lines 482–484): Guarded (R-QJB3P) is the agent's own asking mode (Antigravity (ACP): `auto`, else `default`,
  > excluding any listed mode classified as unrestricted so ID/name conflicts fail closed), applied before anything
  > else. When it cannot be applied, because the agent offers no such mode or refuses the switch, and the agent is not
  > already in one, the run never goes on unguarded:

### Planning spec-compliance findings carried into execution

- PR 02 & PR 04: Add explicit steps to update crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-2G0T3 (and
  spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md) so lost-output recovery covers dropped overlong
  stdout lines (> 4 MiB) in stream order and retiring pending non-startup mode/setting change requests with a warning in
  a ready session.
- PR 10: Add an explicit step to update crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-3CZP5 detail (and
  history) so a listed mode classified as unrestricted is never selected or accepted as Guarded even if its ID matches
  auto or default (fail closed on ID/name conflict).
- Concern triggers R-6D400 / R-ZM4W8 / R-QMPWJ: PR 06 (trailing-checkpoint-inconsistent-turn.md) must explicitly require
  verifying that every newly rejected cross-field invariant in AcpDriver::restore is unreachable from any legitimate
  format-1 or format-2 writer (not only the golden fixtures) so no running session from an older build is stranded as
  Unknown on upgrade.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — no helm-supervisor wire message, field, framing, hello negotiation, direct-agent
  stream variant, or stored launch format changes; PROTOCOL_VERSION stays unchanged.
- **R-6D400 (terminal and agent host wire / checkpoints):** yes — PR 01 relies on agent-host InfoReply
  input_written/output end watermarks (R-2EFTN, R-BEYC2) during adoption gap reconciliation; PR 04 bounds opening
  sessionId so outbound intents fit MAX_INPUT and checkpoint bounds (R-PS4ZX); PR 08 tightens AcpDriver::restore with
  cross-field invariant checks (R-HADPJ) without altering format-1/2 layout or goldens (R-AE47K); PR 12 keeps frozen
  format-2 StartupStep::Carry unchanged. Caught by agent-host-wire and running-sessions triggers. PR 08 must verify
  rejected states are unreachable from any legitimate format-1/2 writer.
- **R-RDJKN (release site and web fetches):** no — nothing fetched from get.farhelm.io, farhelm.io, or the feedback
  endpoint changes.
- **R-ZM4W8 (persisted state / restart survival):** yes — PR 08 tightens what stored agent-host checkpoint state
  AcpDriver::restore accepts as valid; PR 06 fixes a race in refresh() that could briefly regress durable captured
  conversation IDs in supervisor.db; PR 01 fixes supervisor-restart adoption of unwritten /clear intents across a
  pre-existing journal gap. No SQLite schema, file format, state-directory layout, or default changes. Caught by routed
  paths.
- **R-QMPWJ (running sessions from older builds):** yes — a running agent host started by an older Farhelm hands its
  stored format-1/2 checkpoint to AcpDriver::restore; PR 08's new cross-field checks must only refuse combinations no
  legitimate format-1/2 writer can emit (keeping format-1/2 goldens adoptable under R-AE47K). PR 04 validates sessionId
  only at live opened(), not on restore. No paths are moved or deleted. Caught by running-sessions trigger.
- **R-C5698 (installer and updater layout):** no — no installer, updater, uninstall, Mac bundle, or release artifact is
  touched.
- **Path-independent 1: Wire message, protocol version, persisted format, field meaning/default, or snapshot fixture:**
  yes — no wire message, protocol version, SQLite schema, format version, or golden snapshot fixture changes; PR 08
  tightens restore-time validation of stored checkpoint fields, PR 04 bounds opening sessionId before
  intents/checkpoints, and PR 12 keeps format-2 StartupStep::Carry unchanged.
- **Path-independent 2: What survives a helm, supervisor, or desktop restart, or what a running session needs after an
  update:** yes — PR 01 fixes supervisor-restart adoption of unwritten /clear across a journal gap; PR 04 prevents
  oversized opening sessionId from breaking checkpoint readability; PR 06 prevents Restart conversation capture
  regression; PR 08 hardens checkpoint restore while keeping valid format-1/2 checkpoints adoptable.
- **Path-independent 3: Installer/updater layout, Mac bundle, or release site:** no — no installer, updater, Mac bundle,
  or release-site output changes.
- **Path-independent 4: CLI surface agents are taught, or what an agent sees in its terminal:** no — no CLI commands,
  flags, agent-parsed output, or raw PTY terminal behavior changes.
- **Path-independent 5: Outbound connection, credential flow, trust decision, or destructive action:** yes — no outbound
  connection or credential flow is added; PR 03 guards the destructive /clear menu click against targeting an unseen
  replacement attachment, and PR 13 makes the Guarded protocol-mode trust check fail closed when mode ID and name
  conflict. Caught by routed paths.
- **Path-independent 6: Per-harness or per-provider branch outside AGENTS.md Code rules:** no — PR 13 keeps Antigravity
  (ACP) mode classification inside AntigravityAcp's AcpAdapter implementation (antigravity.rs), with no per-harness
  branching in shared code.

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
