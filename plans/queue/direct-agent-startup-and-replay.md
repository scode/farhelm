# Fix direct-agent Restart transcript carry, startup ordering, and replay notices

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `direct-agent-startup-and-replay`
- Dependencies: runs after `plans/queue/clear-and-restart.md` (do not start until every listed plan has landed and left
  `plans/queue/INDEX.md`).

## The goal

Execute the 9 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack. (`trailing-startup-prompt-order.md` is already owned and retired by
`plans/queue/acp-viewer-step-order.md` on `main` and is excluded from this stack.)

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/direct-agent-startup-and-replay/01-direct-agent-restart-carries`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-restart-carries-earlier-run-state.md`
   (`review_feedback_queue/trailing-direct-agent-restart-carries-earlier-run-state.md`)
2. PR 02 (`plan/direct-agent-startup-and-replay/02-prompt-echo-acknowledgment`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-prompt-echo-acknowledgment.md` (`review_feedback_queue/trailing-prompt-echo-acknowledgment.md`)
3. PR 03 (`plan/direct-agent-startup-and-replay/03-launch-prompt-same-text`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-launch-prompt-same-text.md` (`review_feedback_queue/trailing-launch-prompt-same-text.md`)
4. PR 04 (`plan/direct-agent-startup-and-replay/04-replay-startup-notices`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-replay-startup-notices.md` (`review_feedback_queue/trailing-replay-startup-notices.md`)
5. PR 05 (`plan/direct-agent-startup-and-replay/05-checkout-hook-output`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-checkout-hook-output.md` (`review_feedback_queue/trailing-checkout-hook-output.md`)
6. PR 06 (`plan/direct-agent-startup-and-replay/06-ready-scroll-position`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-ready-scroll-position.md` (`review_feedback_queue/trailing-ready-scroll-position.md`)
7. PR 07 (`plan/direct-agent-startup-and-replay/07-approval-replay-caption`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-approval-replay-caption.md` (`review_feedback_queue/trailing-approval-replay-caption.md`)
8. PR 08 (`plan/direct-agent-startup-and-replay/08-thought-after-restart`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-thought-after-restart.md` (`review_feedback_queue/trailing-thought-after-restart.md`)
9. PR 09 (`plan/direct-agent-startup-and-replay/09-ready-after-closure`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-ready-after-closure.md` (`review_feedback_queue/trailing-ready-after-closure.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 1 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-direct-agent-restart-carries-earlier-run-state.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6) as narrowed on 2026-12-11 (after `acp-agent-ready-cue`, commit
  `9b2ddc5f8` #5287): - Routes 1 and 2 ARE fixed in the desktop app:
  `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:504-509` resets `self.exited = false`, `self.turn = None`, and
  `self.last_turn = None` upon replaying `RESTART_SEPARATOR`, and `Transcript::rebuild` (transcript.rs:288-289) restores
  `self.plan = snapshot.plan` and `self.meta = snapshot.meta` after replaying `snapshot.transcript`. - What remains
  confirmed on main: 1. Supervisor carried events: `DirectAgentHandle::carried_run()`
  (crates/farhelm-supervisor/src/direct_agent/runtime.rs:1861-1875) copies `core.transcript_events()`
  (runtime.rs:1360-1362) verbatim, and `restart_direct_session` (service/core/direct_agents.rs:1756-1778) captures it
  before stopping/closing the old run and appends `RESTART_SEPARATOR`. Thus the new run's `snapshot.transcript` still
  contains prior-run `Exited`, `SessionMetaUpdated`, `PlanUpdated`, and unclosed `ToolCallStarted` events verbatim
  (`SessionMetaUpdated` and `PlanUpdated` also consume transcript event/byte budget despite drawing no rows). Note that
  `restart-carried.blob` / `restart-carried.view.json` are permanent golden fixtures under R-AE47K, so older checkpoints
  will still contain carried `Exited`. 2. Route 3 (open tool calls draw as running above Restart separator): Confirmed
  in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:498-510,924-925,1075-1076`. Replaying `RESTART_SEPARATOR`
  does not close earlier `Item::Tool` rows with `outcome == None`, so tool calls that were in progress when a live
  Restart happened keep drawing with `Mark::Running` and status `"running"` above the separator indefinitely. Not
  covered by `plans/queue/permission-request-integrity.md` PR 09 (`trailing-approval-previous-run.md` only restricts
  live permission-detail lookup to the current run, without closing open tool rows or filtering carried events),
  BUGS.md, or FILTER.md. Bucket should be lowered from `high` to `other` now that the prompt-editor lockout and
  clobbered plan/metadata are fixed; only the stale "running" indicator on pre-Restart tool calls and stream cleanliness
  remain.
- Decision: Accepted Q1 per-item recommendation (`fix code`: Fixing open tool calls to close on Restart and dropping
  redundant metadata/plan updates from the carried history is straightforward and keeps carried transcripts accurate,
  though discarding is also reasonable given the remaining impact is minor.) on the 2026-12-12 triage page (submission
  1). The maintainer requires an actual-complexity gate.
- Completion criteria: When building Restart's carried transcript (in `DirectAgentHandle::carried_run` /
  `restart_direct_session`, and/or on `RESTART_SEPARATOR` in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`),
  close any open tool calls from the previous run as `Cancelled` before the Restart separator and filter prior-run
  `SessionMetaUpdated` / `PlanUpdated` (and optionally `Exited`, while keeping desktop handling for older golden/pre-fix
  checkpoints under R-AE47K). Add regression tests for restarting a run with an open tool call. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-prompt-echo-acknowledgment.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). `crates/farhelm-supervisor/src/direct_agent/acp.rs:2221-2232` admits
  `session/update` whenever `sessionId` matches or is absent, regardless of whether a `session/load` is in progress, and
  `acp.rs:2027-2032` unconditionally maps `"user_message_chunk"` to
  `DirectAgentOutput::UserPrompt { text, attachments: Vec::new() }` with no paired `TurnStarted`. That contradicts
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md` `R-6A50T` ("A prompt's `UserPrompt` comes when the prompt goes to
  the agent, directly followed by its turn's `TurnStarted`, with no event between them ... A `session/load` replay
  carries the conversation's earlier prompts as `UserPrompt` events too, with no `TurnStarted` after them, and runs only
  while the phase is starting"). In `crates/gui/farhelm-gui/src/direct_agent/view.rs:1126-1140`, receiving a
  `UserPrompt` while ready clears a matching `sending` prompt and sets `self.turn_pending = true` until the next
  `TurnStarted`, `TurnFinished`, `Exited`, or `Snapshot`. That suppresses the `Agent ready` cue, can hold a between-turn
  prompt queue (not current Antigravity, which sets `mid_turn_prompts`), and lets `view.rs:1649-1650` send `CancelTurn`
  on Escape/Ctrl+C in an idle session (a no-op at the agent per `R-HCKBW`, though counted as user attention under
  `R-KAMR0`). Unverified whether any real ACP agent emits `user_message_chunk` outside `session/load`, though the ACP
  driver is a protocol boundary over untrusted agent output (`R-BN9KY`, `R-GB1W8`). Not covered by `plans/queue/`,
  `BUGS.md`, or `review_feedback_queue/FILTER.md`. Not `clearly_settled` because handling unexpected
  `user_message_chunk` outside load has design choices (ignore vs. `unhandled` notice per `R-GB1W8` vs. separate
  non-acknowledging event).
- Decision: Accepted Q2 per-item recommendation (`fix code`: Guarding the protocol parser so replay-only updates are
  only accepted during conversation load is a tiny, defensive fix at the untrusted agent boundary that keeps the wire
  invariant intact.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In `crates/farhelm-supervisor/src/direct_agent/acp.rs`, emit `DirectAgentOutput::UserPrompt` for
  `user_message_chunk` only while a `session/load` replay is in progress (during startup); outside `session/load`, treat
  `user_message_chunk` as an unhandled update (`self.unhandled("user_message_chunk", out)` per `R-GB1W8`) or ignore it,
  so `R-6A50T` holds on the wire. Add a supervisor unit test verifying a ready-phase `user_message_chunk` produces no
  `UserPrompt`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-launch-prompt-same-text.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (`04a8d5a68`). In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:333-342`,
  `Transcript::settle_held` matches only `held.text == text` (ignoring attachments and not distinguishing the launch
  initial prompt from a supervisor-held prompt). When the launch prompt runs at the end of startup
  (`acp.rs:944-946, 1597-1601`) and a supervisor-held prompt has the same text (remaining queued behind a pending
  permission request or in a between-turn driver restored from a pre-mid-turn checkpoint), `UserPrompt` + `TurnStarted`
  removes the held prompt from `self.held`, hiding it from the UI (even if it carries different attachments) and letting
  `can_send()` (`view.rs:1418`) treat the supervisor's held queue as empty.
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` `R-89Q4W` (lines 100-105) says "each leaves the held list when
  its `UserPrompt` comes" and contains NO accepted gap for this case — only a code comment at `transcript.rs:333-337`
  calls it an "Accepted gap". Note that the desktop app does not send prompts while `Starting` (`view.rs:1416`), and
  agent-to-agent prompt delivery (`R-D4659`) is dormant (`R-JWP00`), so reaching a held prompt during startup currently
  requires another client, an upgrade carrying a pre-`9b2ddc5f8` queue, or future activation of `R-D4659`. Also note
  `TODO.md` Immediate has "Reconsider where ACP prompts queue" (single helm queue), which is not in `Planned` or
  `plans/queue/`. Not covered by `BUGS.md` or `plans/queue/`.
- Decision: Accepted Q2 per-item recommendation (`fix spec`: The code already explicitly documents this as a deliberate
  tradeoff to avoid extra wire state, normal desktop use cannot trigger it today, and the dual-queue design is already
  queued for reconsideration—so recording the accepted gap in the spec (or discarding) avoids wasted wire work.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Document the existing accepted gap in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
  `R-89Q4W` (matching the rationale already in `transcript.rs:333-337`: a launch prompt with the exact text of a
  supervisor-held prompt settles the held entry early in the viewer, while every prompt still delivers once in order),
  or if `fix code` is chosen instead, distinguish launch-prompt delivery from held-prompt settlement and compare
  attachments. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-replay-startup-notices.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:1010-1025, when `session/load` begins (`Rehydrate::Begin`),
  `current_run_checkout_notices(&carried)` are pushed to the oldest end (front) of the replacement `self.transcript`,
  and replayed history messages are appended after them (`acp.rs:2017-2033` -> `runtime.rs:1077`). When `session/load`
  finishes (`Rehydrate::Done`), `self.set_aside` is dropped, and `opened()` may then fail Guarded setup (transitioning
  to `Phase::Failed`). When any viewer attaches or reattaches, `transcript::snapshot`
  (crates/farhelm-supervisor/src/direct_agent/transcript.rs:404-450) iterates `transcript.events().rev()` (newest first)
  up to `DIRECT_AGENT_MAX_OUTPUT_MESSAGE - SNAPSHOT_SLACK` (~1 MiB) or `DIRECT_AGENT_MAX_SNAPSHOT_EVENTS` (4096) —
  smaller than `Transcript`'s 2 MiB / 8192-event retention (and a replay over 2 MiB also trims the front of `Transcript`
  itself). Thus a long replay pushes the current run's `NoticeKind::CheckoutPrep` notices out of the snapshot during
  `Starting` and `Failed` phases. Existing test `a_load_keeps_the_runs_own_checkout_notices_ahead_of_its_replay`
  (runtime/tests.rs:698-798) only replays one message and checks `transcript_events()` rather than `snapshot()`. Note on
  practical scope: under R-TNJT3 (CONTRACT/checkouts.md:902), Restart after a completed checkout skips cloning and the
  post-clone hook, so the `CheckoutPrep` notices on a Restart come from pre-handshake startup stderr (login shell /
  `agy acp` startup output, R-8SQ2T), and the setup failure error notice itself is emitted at the newest end of the
  transcript so it stays visible. Governing rules: R-20EX4 (CONTRACT/checkouts.md:677-680) and R-A6JEC
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:405-407) require current-run notices to stay while starting
  and on failure including during replay, while R-VVYHG and R-ZE9PQ bound the transcript and snapshot without explicitly
  accepting omission of current startup notices. Not clearly_settled because preserving a bounded prefix of startup
  notices in Starting/Failed snapshots (and potentially across 2 MiB transcript trims) requires choosing a budget/policy
  and may clarify R-ZE9PQ. Not covered_plan or covered_filter.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Because Restart skips checkout cloning and hooks, the
  notices that can be pushed out are only pre-handshake stderr lines, while the actual setup failure message sits at the
  end of the transcript and remains visible. Still, pinning a small bounded prefix of startup notices in Starting/Failed
  snapshots is straightforward if you want the rule to hold strictly for long conversations.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/transcript.rs (`snapshot`) and `runtime.rs` (if
  protecting against 2 MiB transcript trim during load), reserve a bounded prefix for the current run's
  `NoticeKind::CheckoutPrep` notices ahead of the newest-suffix replayed history while the phase is `Starting` or
  `Failed`, keeping the snapshot within R-7KWMV / R-ZE9PQ bounds. Add a regression test in `runtime/tests.rs` verifying
  that `snapshot()` retains current-run startup notices after a >1 MiB `session/load` replay and a subsequent Guarded
  setup failure. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-checkout-hook-output.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). `CONTRACT/checkouts.md` `R-20EX4` (lines 676-679) states: "their output
  reaches the session's surface as notices before the agent takes over the pipes. The notices show while the agent
  starts and stay when a stage or the agent's own setup fails, since they then say what went wrong".
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-8SQ2T` (lines 275-276) likewise promises stderr lines show
  as checkout-preparation notices while starting. However, in
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:89, 608-615`, `Core::on_stderr_line` caps startup notices at
  `STARTUP_STDERR_NOTICES = 40` nonblank lines and silently stops emitting `NoticeKind::CheckoutPrep` notices past line
  40 (with no omission indicator). Lines past 40 still feed `self.stderr_tail`, which is excerpted (at most 500 bytes)
  into the session list's `Error` status string (`runtime.rs:1290-1297`), but `on_exited` (`runtime.rs:648-684`) never
  emits the trailing stderr excerpt to the transcript. Thus, when a managed checkout's post-clone hook outputs more than
  40 lines before failing, the transcript keeps only the first 40 progress lines and omits the failure message itself.
  Not covered by queued plans, `BUGS.md`, or `review_feedback_queue/FILTER.md`. Not `clearly_settled` because
  `STARTUP_STDERR_NOTICES = 40` is a deliberate bound in code and there are multiple reasonable solutions (emitting an
  omission notice + trailing excerpt on startup failure, switching to a bounded rolling tail of notices, documenting the
  40-line cap in `R-20EX4`/`R-8SQ2T`, or discarding).
- Decision: Accepted Q2 per-item recommendation (`fix code`: The supervisor already keeps the trailing error lines in
  memory for the session list's error excerpt; appending an omission note and that tail to the transcript on startup
  failure is a small change that makes the transcript actually show why the hook failed.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: When a direct-agent run fails or ends before opening after hitting `STARTUP_STDERR_NOTICES` (40
  lines) in `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, emit an omission notice and the bounded trailing
  stderr lines (`stderr_tail`) into the transcript so the failure reason appears on the session surface as `R-20EX4`
  promises (without removing the bounded startup notice cap). Add a regression test for a verbose (>40 line) failing
  startup/post-clone output. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

#### PR 06: `trailing-ready-scroll-position.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (`04a8d5a68`). In `crates/farhelm-supervisor/src/direct_agent/acp.rs:2108-2130`, a
  replayed completed `Read` (or `Search`/`Fetch`/`Think`) during `session/load` emits `ToolCallStarted` (open by
  default) immediately followed by `ToolCallFinished` (which folds it), and when load finishes with no remaining setup
  steps, `PhaseChanged { phase: Ready }` can arrive in the same GUI delivery batch (`view.rs:1060-1097`). In
  `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:539-580` (`update_tool`), even when the completed read is the
  newest item appended _since the last draw_ (`watched == false`), folding it yields `folded != 0`, and line 577
  (`if folded != 0 || (watched && rows_before != rows_after)`) unconditionally clears `self.since_draw = None`. When
  `PhaseChanged { Ready }` then hides startup notices above a scrolled-up reader (`transcript.rs:373-374`),
  `self.left(shown)` becomes a no-op and `view.rs:3545-3554` falls back to trim-only compensation (zero shift), so
  surviving rows jump upward by the height of the hidden startup notices.
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` `R-Q76YA` (lines 195-207) explicitly accepts the same
  scroll-jump consequence for a `session/load` tool update in the same frame as `Ready`, but its wording assumes that
  takes "a call that is not the newest item" (`watched == true`). Thus it is NOT strictly `covered_spec`, and does not
  match `review_feedback_queue/FILTER.md`'s "Rare, self-correcting glitches" because the displaced scroll position does
  not self-correct on refresh. Needs maintainer decision: either widen `R-Q76YA`'s accepted gap by half a sentence to
  include a newly appended read finishing in that same frame, fix line 577 in `transcript.rs` not to clear `since_draw`
  for an item added since the last draw, or discard.
- Decision: Accepted Q2 per-item recommendation (`fix spec`: The scroll rule already explicitly accepts this exact
  one-time scroll jump for other same-frame conversation-load updates; noting the newly appended read case in that same
  sentence avoids extra tracking state for a tiny single-frame glitch.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Update `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` `R-Q76YA` so its existing accepted
  gap for a same-frame `session/load` + `Ready` scroll jump also notes a newly appended read finishing and folding in
  that frame (or, if `fix code` is chosen, preserve `since_draw` in `transcript.rs:577` when `folded != 0` happens on an
  item appended after `mark_drawn` and add a regression test). Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-approval-replay-caption.md`

- Outcome: `fix code`.
- Assessment: Confirmed in crates/gui/farhelm-gui/src/direct_agent/transcript.rs:272-298,456-472,499-509 and
  crates/farhelm-supervisor/src/direct_agent/acp.rs:457,1956-1968,2342-2345. On Restart with session/resume (R-TK73X),
  the supervisor carries the prior transcript separated by RESTART_SEPARATOR while starting a fresh AcpDriver whose
  next_permission resets to 0, so both runs assign request_id "p0" and option_id "o0". When the bounded snapshot
  (crates/farhelm-supervisor/src/direct_agent/transcript.rs:435-449) trims the prior run's PermissionRequested("p0")
  while retaining its PermissionResolved("p0", Selected { option_id: "o0" }), and the new run's "p0" is pending on
  reattach, GUI Transcript::rebuild() seeds self.seen_asks from snapshot.pending_permissions at lines 272-275 before
  replaying snapshot.transcript at lines 284-286 (whereas plan, meta, held, turn, and asks are applied after replay at
  lines 288-297), and RESTART_SEPARATOR at lines 504-509 does not clear seen_asks. Replaying the earlier
  PermissionResolved therefore looks up the new pending "p0" and renders an Item::Permission row above the Restart
  separator with the new question's title and option label. Does not affect live approval dispatch or
  plans/queue/permission-request-integrity.md PR 09 (which scopes live tool-detail lookup, not historical
  PermissionResolved labels). R-F20D9 requires one record line per answered permission request without prescribing
  fallback text when the original request was trimmed.
- Decision: Accepted Q2 per-item recommendation (`fix code`: The fix is tiny and directly matches how the rest of
  snapshot replay already installs current-run state only after replaying history, preventing confusing false history
  lines without any wire or spec change.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/direct_agent/transcript.rs, clear seen_asks at RESTART_SEPARATOR
  and seed seen_asks from snapshot.pending_permissions only after replaying snapshot.transcript (so live resolutions of
  trimmed current-run requests still resolve their labels without relabelling prior-run resolutions). Add a regression
  test for a snapshot containing a clipped prior-run PermissionResolved("p0", "o0"), a RESTART_SEPARATOR, and a pending
  current-run PermissionRequest("p0") with different title/option labels. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-thought-after-restart.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed in
  crates/gui/farhelm-gui/src/direct_agent/transcript.rs:122-125,194,257-298,401-410,504-509,819-855 and
  crates/farhelm-supervisor/src/direct_agent/acp.rs:459. FoldKey::Thought { turn: Option<u64>, ordinal: usize } and
  Transcript::thoughts do not separate runs across Restart, while AcpState::new() restarts turn numbering at 1
  (next_turn: 1) and RESTART_SEPARATOR resets turn/last_turn without distinguishing runs. When a resumed run carries a
  prior run's turn 1 with one thought (ordinal 0), the new run's turn 1 thoughts receive ordinals 1, 2, etc. Opening the
  new run's first thought stores FoldKey::Thought { turn: Some(1), ordinal: 1 } => true. Once the earlier run's turn 1
  ages out of the bounded snapshot (crates/farhelm-supervisor/src/direct_agent/transcript.rs:435-449) and the desktop
  reconnects, rebuild() assigns the new run's turn 1 thoughts ordinals 0 and 1, collapsing the first thought and opening
  the second. R-W4Y0S (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:160-165) currently states thoughts are keyed
  by "a thought's turn and place" while promising "a snapshot's rebuild carries it over, so the defaults never undo a
  choice." Fixing requires choosing a run-stable key (e.g., including TurnStarted's started_at_ms alongside turn and
  ordinal, which avoids a wire change, vs. carrying a run ID) and updating R-W4Y0S accordingly.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: Using the turn's existing start timestamp alongside
  turn number and ordinal is a small, wire-compatible fix that keeps the promise that reconnects never undo a user's
  fold choice, and only needs a brief update to the internal fold rule.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: Update FoldKey::Thought and turn tracking in
  crates/gui/farhelm-gui/src/direct_agent/transcript.rs so thought fold keys distinguish runs stably even after earlier
  runs and the Restart separator age out of a snapshot (for example by pairing turn number with TurnStarted's
  started_at_ms, or an equivalent run-stable key), update R-W4Y0S in
  crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md to describe the key, and add a regression test rebuilding from a
  suffix snapshot after a Restart with repeated turn numbers. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-ready-after-closure.md`

- Outcome: `fix code`.
- Assessment: Confirmed in
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:529-531,687-702,797-800,1055-1058,1326-1333 and
  crates/farhelm-supervisor/src/direct_agent/acp.rs:893-921,1060-1073. In Core::on_stream_closed(Stream::Stdout), line
  693 sets self.stdout_closed = true — making self.ended() return true so Core::on_input() immediately refuses every
  input with "the agent is no longer running" (lines 798-800) — before flushing an unterminated final stdout line at
  lines 695-696. If that final line completes startup with no further step or launch prompt, the driver transitions to
  DriverPhase::Ready while self.error remains None during the 5-second CLOSED_OUTPUT_GRACE_MS window (R-8SQ2T), so
  direct_agent_phase() returns DirectAgentPhase::Ready and publishes PhaseChanged { Ready }. The desktop app then shows
  green ready and sends its oldest locally queued prompt, which the supervisor immediately refuses (leaving it showing
  sending… under R-A70GF's accepted gap until Exited or the 5-second grace expires and closes the pane, dropping the
  queue and naming that first prompt). Whether any installed ACP agent emits an unterminated final opening JSON-RPC line
  before closing stdout is unverified. R-0STE1 states ready shows "once it takes prompts", while R-8SQ2T and R-ZE9PQ
  keep an already-ready session in Ready during the 5-second grace.
- Decision: Accepted Q2 per-item recommendation (`fix code`: A tiny guard in the supervisor prevents falsely flashing
  Ready and releasing a queued prompt into an immediate refusal while preserving the five-second grace for sessions that
  had already opened normally.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/direct_agent/runtime.rs, prevent a run that has not yet become
  Ready from announcing DirectAgentPhase::Ready once self.stdout_closed is already true (keeping an already-Ready run's
  5-second grace behavior under R-8SQ2T/R-ZE9PQ intact). Add a runtime unit test feeding a final unterminated opening
  response at Stdout StreamClosed while the process stays alive through the grace period, verifying no Ready phase
  change is published. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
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

Scope review found concrete reuse opportunities and trap-avoidance simplifications across PRs 01, 02, 03, 05, 06, 09,
and 10, plus two missing paths in `draft.md`'s `spec-for` command. None of the 10 PRs require a checkpoint format bump
(R-AE47K), wire protocol change, or new `DirectAgentDriver` trait method. Key findings: keep visible `Exited` rows in PR
01 and scan carried events in `restart_carry` plus GUI `RESTART_SEPARATOR`; weigh step-batch broadcast
(`Arc<[DirectAgentOutput]>`, recommended per `outcomes.md`) vs. a 1-file post-`UserPrompt` `try_recv()` in PR 02; reuse
`Call::LoadSession` in-flight check in PR 03; share `current_run_checkout_notices` and protect startup notices in-memory
in `Transcript::trim`/`snapshot` in PR 05; reuse checkpointed `stderr_notices` + `stderr_tail` via a single
`Core::apply` transition hook in PR 06; reuse `TurnStarted.started_at_ms` while keeping `last_turn` in PR 09; and guard
`Core::on_stream_closed` (skipping `stdout.finish()` while starting) instead of gating `direct_agent_phase()` on
non-checkpointed `told_phase` in PR 10. All product decisions are already settled in `outcomes.md`, so no user decisions
are needed.

- PR 01 (`trailing-direct-agent-restart-carries-earlier-run-state.md`): In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`restart_carry`, before `restart_direct_session`
  appends `RESTART_SEPARATOR`), filter only non-display `SessionMetaUpdated`/`PlanUpdated` (keep visible `Exited` rows)
  and scan carried events for unclosed `ToolCallStarted` IDs to append
  `ToolCallFinished { id, outcome: ToolOutcome::Cancelled, body: None }` (no new `DirectAgentDriver` method). In
  `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` (`Transcript::add`, existing `if separator` block), also close
  earlier `Item::Tool` rows with `outcome.is_none()` to `Some(ToolOutcome::Cancelled)` so older checkpoints under
  R-AE47K render accurately.
- PR 02 (`trailing-prompt-echo-acknowledgment.md`): In `crates/farhelm-supervisor/src/direct_agent/acp.rs`, extract
  `is_loading(&self) -> bool` from `abandon_load`'s existing `self.state.requests` `Call::LoadSession` check; in
  `on_update`, map `"user_message_chunk"` to `UserPrompt` only when `self.is_loading()` and otherwise route to
  `self.unhandled("user_message_chunk", out)` (no `AcpState`/checkpoint change).
- PR 03 (`trailing-launch-prompt-same-text.md`): Spec-only edit to `R-89Q4W` in
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` documenting the accepted gap already noted in
  `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` (`settle_held`). (If
  `plans/queue/acp-supervisor-prompt-queue.md` has already landed and retired `R-89Q4W` and `settle_held`, retire this
  feedback file and graduate its `TRIAGE_OUTCOMES.md` entry as moot.)
- PR 04 (`trailing-replay-startup-notices.md`): Move `current_run_checkout_notices` from
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs` into
  `crates/farhelm-supervisor/src/direct_agent/transcript.rs` so `Rehydrate::Begin` and `transcript::snapshot` share one
  helper. In `transcript.rs`, protect a bounded leading prefix of current-run `CheckoutPrep` notices both in
  `Transcript::trim` while starting/rehydrating (`VecDeque::remove(prefix_len)`) and in `snapshot()` when trimmed while
  `Starting`/`Failed` (bounded prefix cap within `R-7KWMV`, no duplicates, exact order preserved when full transcript
  fits, no checkpoint change).
- PR 05 (`trailing-checkout-hook-output.md`): In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, keep
  incrementing existing checkpointed `Core::stderr_notices` (`saturating_add(1)`) past `STARTUP_STDERR_NOTICES` while
  still capping live notices at 40, and emit the omission count + non-duplicated lines from existing checkpointed
  `Core::stderr_tail` as `NoticeKind::CheckoutPrep` once in `Core::apply` on the `told_phase == Starting` ->
  `DriverPhase::Failed(_)` transition (after `match rehydrate`, before `for event in events`; no checkpoint change).
- PR 06 (`trailing-ready-scroll-position.md`): Spec-only edit to `R-Q76YA` in
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` widening the same-frame `session/load` + `Ready` accepted gap
  to include a newly appended read/search/fetch/think folding on finish.
- PR 07 (`trailing-approval-replay-caption.md`): In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, clear
  `self.seen_asks` in the `RESTART_SEPARATOR` branch of `Transcript::add` and move `snapshot.pending_permissions`
  seeding of `self.seen_asks` in `Transcript::rebuild` to after the `snapshot.transcript` replay loop.
- PR 08 (`trailing-thought-after-restart.md`): In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, key
  `FoldKey::Thought` and `self.thoughts` by `Option<(u64, u64)>` (`(turn, started_at_ms)` from existing
  `TurnStarted`/`ActiveTurn`), track `last_started_turn: Option<(u64, u64)>` separately from `last_turn: Option<u64>`,
  and clear `last_started_turn` and `thoughts` on `RESTART_SEPARATOR`. Update `R-W4Y0S` in
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`.
- PR 09 (`trailing-ready-after-closure.md`): In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`
  (`Core::on_stream_closed`, `Stream::Stdout`), drain `self.stdout.finish()` and feed it to `self.on_stdout_line` only
  when `!matches!(self.driver.phase(), DriverPhase::NotStarted | DriverPhase::Starting)` so starting runs never
  transition to `Ready` after stdout closes while already-`Ready` runs keep their 5-second grace and checkpoint
  consistency.
- Routing note: add `crates/farhelm-supervisor/src/service/core/direct_agents.rs` to `draft.md`'s `spec-for` paths
  command. (Former PR 02 `trailing-startup-prompt-order.md` is owned by `plans/queue/acp-viewer-step-order.md`.)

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
`cargo xtask records path plan/direct-agent-startup-and-replay` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open
`plan/direct-agent-startup-and-replay/*` PRs exist on GitHub, read the entire log, all open
`plan/direct-agent-startup-and-replay/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against
GitHub (GitHub is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`,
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
  on `main@origin` (or on this plan's own open `plan/direct-agent-startup-and-replay/*` PRs when resuming, after a
  careful rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/direct-agent-startup-and-replay/<nn>-<short-name>` (for example
  `plan/direct-agent-startup-and-replay/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/direct-agent-startup-and-replay/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/direct-agent-startup-and-replay executor -m 'push <bookmark>'`), then
  push the bookmark, and log the pushed commit ID in `plan/direct-agent-startup-and-replay`'s `log.md`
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

- **Status file:** `farhelm-plan-direct-agent-startup-and-replay-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/direct-agent-startup-and-replay` record directory.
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

Log major design and implementation decisions in `plan/direct-agent-startup-and-replay`'s `log.md` as they happen with a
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

This goal is done when the linear stack of open draft `plan/direct-agent-startup-and-replay/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/checkouts.md crates/farhelm-proto/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/transcript.rs crates/farhelm-supervisor/src/service/direct_stream.rs crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md crates/gui/farhelm-gui/src/direct_agent/transcript.rs crates/gui/farhelm-gui/src/direct_agent/view.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part durability-and-upgrades
python3 -B scripts/spec-for --part session-view
```

### Must honor

- R-STXSN (INTERNALS.md): Product parts govern observable behavior; surface any conflict rather than silently diverging.
- R-F64VS (INTERNALS.md): Raise conflicts with maintainer-confirmed decisions (R-20EX4) before editing them.
- R-BN9KY (CONTRACT/global.md): Treat agent protocol output as untrusted at the ACP parser boundary (PR 03).
- R-P2FZ3 (CONTRACT/direct-agents.md): Keep user-toggled folds as the user left them across Restart and reconnects (PR
  09).
- R-0STE1 (CONTRACT/direct-agents.md): Show ready state and ready cue only once the agent actually takes prompts, never
  after stdout closed (PR 03, PR 10).
- R-N40W8 (CONTRACT/direct-agents.md): Keep live pending permission prompts untruncated and bound to their shown options
  (PR 08).
- R-ATSYP (CONTRACT/direct-agents.md): Preserve local prompt queue order and Esc behavior without false stalls or
  premature releases (PR 02, PR 03, PR 04, PR 10).
- R-TVR0D (CONTRACT/direct-agents.md): Escape every piece of host or agent text shown on the direct-agent surface (PR
  06, PR 08).
- R-07RYQ (CONTRACT/security.md): Escape invisible and direction-changing characters in all host-supplied text on the
  direct-agent transcript (PR 06, PR 08).
- R-67S0N (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Route every agent/host string (including omission
  notices, stderr tails, and captions) through HostText (PR 06, PR 08).
- R-VVYHG (CONTRACT/direct-agents.md): Keep host transcripts bounded in memory only (PR 05, PR 06).
- R-0HQSX (CONTRACT/direct-agents.md): Keep transcripts viewable with a calm closing line after exit, failed setup, or
  lost connection (PR 05, PR 06, PR 10).
- R-TK73X (CONTRACT/sessions-restart.md): Keep Restart's carried transcript accurate above the separator and replaced
  cleanly by session/load replay (PR 01, PR 05, PR 08, PR 09).
- R-5519D (CONTRACT/durability-and-upgrades.md): Preserve supervisor-restart session survival with no disruption (PR 01,
  PR 05, PR 06, PR 10).
- R-5V0X2 (CONTRACT/durability-and-upgrades.md): Keep the helm–supervisor wire protocol unchanged and add no
  cross-version shims.
- R-N0Z5E (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Preserve runtime status precedence across failed
  start, Stop during startup, ordinary exit, and lost session (PR 10).
- R-BDDCN (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Keep direct-agent failure reports ranked below
  launch errors and above exits, yielding unopened stops to recorded Stop (PR 10).
- R-AE47K (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep existing format-1/format-2 checkpoint goldens
  untouched and readable; keep PR 06 and PR 10 on format 2 without altering frozen fields.
- R-FTVTY (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Do not rename, retype, or add frozen runtime/driver
  checkpoint fields in format 2 without bumping to format 3 and adding goldens (PR 06, PR 10).
- R-A6JEC (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Keep current-run checkout-preparation notices ahead
  of session/load replay and retain carried transcripts on failed load (PR 05).
- R-GB1W8 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Surface unexpected user_message_chunk outside
  session/load once via self.unhandled("user_message_chunk", out) rather than silently ignoring it (PR 03).
- R-HCKBW (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Deliver viewer refusals between runtime steps
  without detaching the viewer (PR 02).
- R-05KGH (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Take snapshot and live receiver under one lock and
  replace the event channel on re-adoption, replay, clear, or nonempty discard (PR 02).
- R-BQ832 (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Keep Restart's carry, refusal, and host-handover
  invariants intact (PR 01).
- R-F20D9 (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Keep transcript defaults, startup-notice hiding per
  run, closed-surface wording, and single-line permission records intact (PR 01, PR 05, PR 06, PR 08, PR 09, PR 10).
- R-DBDAA (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Preserve Escape/Ctrl+C interrupt confirmation on
  startup prompts without spurious idle cancels (PR 02, PR 03).
- R-9AFFA (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Preserve GUI transcript item/byte bounds and row
  caching (PR 01, PR 08, PR 09).
- R-MG4R6 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep direct-agent stream events protocol-neutral,
  preserve RESTART_SEPARATOR verbatim, and enter Ready only when the agent can take prompts.
- R-W3HK1 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Send every DirectAgentOutput as one t-tagged JSON object
  per data frame (keep PR 02 step batching internal to the supervisor).
- R-6A50T (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep UserPrompt directly followed by TurnStarted with no
  intervening event (PR 02), emit replay-only UserPrompt only during session/load while starting (PR 03), and forbid
  nested snapshots or phase changes in snapshots.
- R-77XBE (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep all synthesized or retained events within hardened
  decode bounds.
- R-7KWMV (crates/farhelm-proto/src/direct_agent/CONTRACT.md): Keep every snapshot (including PR 05 pinned startup
  notices and PR 06 stderr tail) within the 1 MiB output ceiling.
- R-BXCXR (crates/farhelm-proto/src/direct_agent/INTERNALS.md): Add no wire variant without round-trip sample coverage
  and helm attention tag coverage.
- R-1RGP7 (crates/farhelm-proto/CONTRACT.md): Never drop agent events for backpressure on direct-agent streams; keep
  per-viewer refusals bounded and preserve pause/resume behavior in PR 02.
- R-AF6SM (crates/farhelm-proto/CONTRACT.md): Keep hello protocol compatibility intact with no unbumped incompatible
  wire change.
- R-GHG95 (crates/farhelm-proto/CONTRACT.md): Keep all changes wire-compatible within the current protocol version.
- R-BHMV9 (crates/farhelm-proto/CONTRACT.md): Do not introduce an unbumped incompatible change to relied-on wire
  behavior.
- R-62WE3 (crates/farhelm-proto/CONTRACT.md): Do not add non-additive fields or tagged variants to a shipped protocol
  version.
- R-4DZA6 (crates/farhelm-helm/src/sessions/CONTRACT.md): Keep direct-agent outbound frames within 1 MiB and one message
  per frame.
- R-9Z1BY (crates/farhelm-helm/src/sessions/CONTRACT.md): Keep helm-owned pause/resume flow control intact on
  direct-agent streams.
- R-G31KT (crates/farhelm-helm/src/sessions/CONTRACT.md): Keep pause buffering and detach-on-lag snapshot recovery
  intact when batching steps in PR 02.
- R-8XZ82 (CONTRACT/notifications-alerts.md): Prevent unexpected ready-phase user_message_chunk from causing spurious
  CancelTurn attention signals (PR 03).
- R-X79PX (crates/farhelm-helm/src/session_list/CONTRACT.md): Prevent unexpected ready-phase user_message_chunk from
  clearing blocked marks via spurious CancelTurn (PR 03).
- R-BN9KY (CONTRACT/global.md): Treat agent/hook output and replayed records as untrusted across PRs 03, 06, and 08.
- R-0GZCQ (CONTRACT/global.md): Surface actionable startup and post-clone failure context in the direct-agent transcript
  (PRs 05, 06).
- R-48XTJ (INTERNALS.md): Add no per-harness branch in shared code outside the exhaustive dispatch maps.
- R-7NVTN (INTERNALS.md): Add no start-up sweep or inter-process locking.
- R-STXSN (INTERNALS.md): Keep module spec updates consistent with governing root product parts.
- R-Y07XH (INTERNALS.md): Document maintainer-approved accepted gaps (PRs 04, 07) accurately without over-claiming.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-20EX4` in `CONTRACT/checkouts.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-20EX4: Cache refresh, clone, configured post-clone command and agent run in that order in the session terminal
  >   (for a directly integrated agent, non-interactively with output shown as notices while starting and on failure,
  >   and hidden once the agent is ready); a failed stage stops later stages and keeps partial content.
  >
  > Detail: A directly integrated agent's session has no terminal to show them in, and its agent's protocol owns the
  > pipes once the agent starts. Its stages therefore run non-interactively, with Git's terminal prompts off
  > (`GIT_TERMINAL_PROMPT=0`), so a clone that needs credentials fails instead of waiting for input nobody can give;
  > their output reaches the session's surface as notices before the agent takes over the pipes. The notices show while
  > the agent starts and stay when a stage or the agent's own setup fails, since they then say what went wrong; once the
  > agent is ready, or Farhelm loses its connection to an agent that was, they are hidden. After a Restart, the notices
  > of the earlier run are hidden and only the new run's show while it starts, also when the agent continues its
  > conversation by replaying it into the transcript.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-20EX4: Cache refresh, clone, configured post-clone command and agent run in that order in the session terminal
  >   (for a directly integrated agent, non-interactively with bounded output shown as notices while starting and on
  >   failure — plus an omission notice and trailing lines when capped output fails — and hidden once the agent is
  >   ready); a failed stage stops later stages and keeps partial content.
  >
  > Detail: A directly integrated agent's session has no terminal to show them in, and its agent's protocol owns the
  > pipes once the agent starts. Its stages therefore run non-interactively, with Git's terminal prompts off
  > (`GIT_TERMINAL_PROMPT=0`), so a clone that needs credentials fails instead of waiting for input nobody can give;
  > their output reaches the session's surface as bounded notices before the agent takes over the pipes. The notices
  > show while the agent starts and stay when a stage or the agent's own setup fails, since they then say what went
  > wrong; if startup output exceeds the live notice bound and startup fails or ends before opening, an omission notice
  > and the trailing output lines are appended so the failure reason still appears. Once the agent is ready, or Farhelm
  > loses its connection to an agent that was, they are hidden. After a Restart, the notices of the earlier run are
  > hidden and only the new run's show while it starts, also when the agent continues its conversation by replaying it
  > into the transcript (a bounded prefix is kept ahead of long replays).

#### 2. `R-8SQ2T` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-8SQ2T: Stdout closing with no exit within five seconds is an Error quoting the last stderr lines; stderr closing
  >   is not; while the protocol starts, stderr lines also show as checkout-preparation notices.
  >
  > Detail: The Error quotes an excerpt of stderr: its last few nonblank lines, at most 500 bytes, as for a terminal
  > agent that never started (R-XSS0B). A process closes its stdout as it ends, before its host has reaped it, so the
  > stream closing is an error only when no exit follows within five seconds; an exit within them (a Stop's signal, say)
  > is an ordinary exit. While the protocol is starting, stderr lines also show as checkout-preparation notices, so a
  > login shell's or managed checkout's output is visible as it happens.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-8SQ2T: Stdout closing with no exit within five seconds is an Error quoting the last stderr lines; stderr closing
  >   is not; while the protocol starts, up to 40 nonblank stderr lines show as checkout-preparation notices, and
  >   failing or ending before opening past that cap appends an omission notice and the bounded trailing stderr lines.
  >
  > Detail: The Error quotes an excerpt of stderr: its last few nonblank lines, at most 500 bytes, as for a terminal
  > agent that never started (R-XSS0B). A process closes its stdout as it ends, before its host has reaped it, so the
  > stream closing is an error only when no exit follows within five seconds; an exit within them (a Stop's signal, say)
  > is an ordinary exit. While the protocol is starting, the first 40 nonblank stderr lines also show as
  > checkout-preparation notices, so a login shell's or managed checkout's output is visible as it happens. If startup
  > output exceeds that cap and the run fails or ends before opening, an omission notice and the bounded trailing stderr
  > lines are appended to the transcript so the failure reason appears on the surface (R-20EX4).

#### 3. `R-PS4ZX` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-PS4ZX: A checkpoint fits the host's 16 MiB slot with room to spare: the transcript, bounded (2 MiB, 8192
  >   events), drops its oldest events first, marking the drop, and is shed first; messages not yet written to the agent
  >   are bounded too, and new input is refused past the bound (detail).
  >
  > Detail: The host refuses a checkpoint over 16 MiB, and a refused checkpoint would stall write-ahead delivery
  > (R-650Q4), so the budget (12 MiB) stays well below that. A checkpoint that would exceed its budget is a bug, never a
  > reason to stop checkpointing: the oldest transcript, which is only display history, is shed until it fits, ahead of
  > the state the agent's protocol needs. A single event is cut to fit its own bound.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-PS4ZX: A checkpoint fits the host's 16 MiB slot with room to spare: the transcript, bounded (2 MiB, 8192
  >   events), drops its oldest events first (retaining a bounded current-run startup-notice prefix while starting or
  >   failed: detail), marking the drop, and is shed first; messages not yet written to the agent are bounded too, and
  >   new input is refused past the bound (detail).
  >
  > Detail: The host refuses a checkpoint over 16 MiB, and a refused checkpoint would stall write-ahead delivery
  > (R-650Q4), so the budget (12 MiB) stays well below that. While the run is starting or failed, trimming the
  > transcript past its 2 MiB / 8192-event bound retains a bounded prefix of the current run's checkout-preparation
  > notices and drops the oldest events after them, marking the drop. A checkpoint that would exceed its budget is a
  > bug, never a reason to stop checkpointing: the oldest transcript, which is only display history, is still shed first
  > until it fits, ahead of the state the agent's protocol needs. A single event is cut to fit its own bound.

#### 4. `R-ZE9PQ` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail (phase and snapshot paragraphs): The snapshot carries where the agent's protocol session stands (R-MG4R6's
  > phase): starting until the session opens and its startup configuration steps finish (a model or effort the agent
  > refuses or does not offer is a warning, not a failure, so it does not hold the phase back), ready from then on,
  > failed when the run fails, and lost when a session that opened loses its protocol stream while the agent still runs
  > (R-8SQ2T's Error). ...
  >
  > The snapshot (R-6A50T) must fit the stream's bound (R-7KWMV) with room for recent transcript. When the state would
  > take more than half the output bound, the commands, configuration choices other than the current ones, the plan's
  > tail, modes other than the current one and the configuration options' tail give way, in that order; pending requests
  > and held prompts never do.

- **Approved / planned new text:**

  > Detail (phase and snapshot paragraphs): The snapshot carries where the agent's protocol session stands (R-MG4R6's
  > phase): starting until the session opens and its startup configuration steps finish (a model or effort the agent
  > refuses or does not offer is a warning, not a failure, so it does not hold the phase back), ready from then on,
  > failed when the run fails, and lost when a session that opened loses its protocol stream while the agent still runs
  > (R-8SQ2T's Error). A run whose stdout has already closed before it became ready never moves to ready (staying
  > starting until exit or the grace period fails it, still derived from checkpoint state so a re-adopting runtime
  > serves the same phase; an already-ready run keeps its five-second grace, R-8SQ2T). ...
  >
  > The snapshot (R-6A50T) must fit the stream's bound (R-7KWMV) with room for recent transcript. While the phase is
  > starting or failed, the snapshot reserves a bounded prefix within that bound for the current run's
  > checkout-preparation notices ahead of the newest-suffix transcript. When the state would take more than half the
  > output bound, the commands, configuration choices other than the current ones, the plan's tail, modes other than the
  > current one and the configuration options' tail give way, in that order; pending requests and held prompts never do.

#### 5. `R-A70GF` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail (accepted gap): Accepted gap: a lost prompt whose text equals the last prompt the agent did get reads as
  > delivered.

- **Approved / planned new text:**

  > Detail (accepted gaps): Accepted gap: a lost prompt whose text equals the last prompt the agent did get reads as
  > delivered.
  >
  > Accepted gap: when a prompt held by the supervisor while the agent starts has the exact text of the launch prompt
  > (even with different attachments), the launch prompt's `UserPrompt` and `TurnStarted` remove that held entry from
  > the displayed queued-at-the-agent list early (R-89Q4W); every prompt still delivers once in order.

#### 6. `R-89Q4W` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-89Q4W: The oldest queued prompt goes out only while the attachment is live, the surface usable, the agent ready
  >   and not ended, no prompt in flight and none held by the supervisor, and either, when the session's metadata says
  >   the agent takes a prompt mid-turn, no permission request pending, or otherwise no turn running and no prompt
  >   relayed to the ready agent without its turn's start.
  >
  > Detail: The gate also stays closed while a snapshot shows prompts the supervisor holds for the agent's next turn
  > (`DirectAgentSnapshot::queued_prompts`): they go first, and each leaves the held list when its `UserPrompt` comes,
  > unless a clear discards it and a fresh snapshot replaces the list (R-BWGME). Dispatch alone never releases the gate.
  > While the agent starts, a `UserPrompt` settles a held prompt only once its `TurnStarted` follows: one without (a
  > load's replay, R-6A50T) is history, and taking a held prompt with the same text off the list would let the gate open
  > while the supervisor still holds it.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-89Q4W: The oldest queued prompt goes out only while the attachment is live, the surface usable, the agent ready
  >   and not ended, no prompt in flight and none held by the supervisor (accepted gap in detail), and either, when the
  >   session's metadata says the agent takes a prompt mid-turn, no permission request pending, or otherwise no turn
  >   running and no prompt relayed to the ready agent without its turn's start.
  >
  > Detail: The gate also stays closed while a snapshot shows prompts the supervisor holds for the agent's next turn
  > (`DirectAgentSnapshot::queued_prompts`): they go first, and each leaves the held list when its `UserPrompt` comes,
  > unless a clear discards it and a fresh snapshot replaces the list (R-BWGME). Dispatch alone never releases the gate.
  > While the agent starts, a `UserPrompt` settles a held prompt only once its `TurnStarted` follows: one without (a
  > load's replay, R-6A50T) is history, and taking a held prompt with the same text off the list would let the gate open
  > while the supervisor still holds it. Accepted gap: the launch prompt is sent apart from the held list, and its
  > `UserPrompt` and `TurnStarted` match a held prompt by text alone (ignoring attachments); when a prompt held while
  > the agent starts has the launch prompt's exact text, the launch prompt takes it off this list early, so the view
  > treats the supervisor's held queue as empty and may send locally queued prompts on to the supervisor where Escape
  > can no longer take them back, while every prompt is still delivered once and in order.

#### 7. `R-Q76YA` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: Accepted gap: since a call that changes how many rows it makes loses the whole record, one that grows below
  > the reader in the same frame as the move to ready also leaves the startup notices hidden above the reader
  > unaccounted for, and the rows under the reader move up by their height. That takes a `session/load` replay's tool
  > update to a call that is not the newest item, landing in that one frame.

- **Approved / planned new text:**

  > Detail: Accepted gap: since a call that changes how many rows it makes loses the whole record, one that grows or
  > folds below the reader in the same frame as the move to ready also leaves the startup notices hidden above the
  > reader unaccounted for, and the rows under the reader move up by their height. That takes a `session/load` replay's
  > tool update to a call that is not the newest item, or a newly appended read, search, fetch or think call finishing
  > and folding, landing in that one frame.

#### 8. `R-W4Y0S` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: Beyond R-P2FZ3 (a fold the user changes stays as they left it): the fold state lives in the transcript model
  > keyed by the tool call's ID, or a thought's turn and place, and a snapshot's rebuild carries it over, so the
  > defaults never undo a choice. A thought outside any turn (one from before the first `TurnStarted`, or whose turn the
  > bound cut away) is keyed by no turn at all, so it never shares a key with a real turn's thought.

- **Approved / planned new text:**

  > Detail: Beyond R-P2FZ3 (a fold the user changes stays as they left it): the fold state lives in the transcript model
  > keyed by the tool call's ID, or a thought's run-stable turn identity (turn number paired with `TurnStarted`'s start
  > timestamp) and its ordinal within that turn, and a snapshot's rebuild carries it over, so repeated turn numbers
  > across Restart stay distinct even after earlier runs and the Restart separator age out of a snapshot and the
  > defaults never undo a choice. A thought outside any turn (one from before the first `TurnStarted`, or whose turn the
  > bound cut away) is keyed by no turn at all, so it never shares a key with a real turn's thought.

#### 9. `R-6A50T` in `crates/farhelm-proto/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: An attach's catch-up is one snapshot of the session's phase, state and most recent transcript, then live
  > events with nothing replayed between; a snapshot never nests another or a phase change, which is live only; held
  > prompts appear in it until sent or discarded (reattach on discard in detail), a prompt's `UserPrompt` comes when it
  > goes to the agent and is directly followed by its turn's `TurnStarted`, a prompt the step that makes the agent ready
  > sends comes with its `TurnStarted` before the move to ready, and a load's replayed prompts come while starting with
  > no turn (detail).
  >
  > Detail (paragraph 1): The snapshot holds the session's phase (R-MG4R6), the advertised modes and choices, the plan,
  > the turn in progress, every pending permission request, the prompts the supervisor still holds, and the most recent
  > transcript that fits, with a flag when earlier events were dropped. It holds these within the output bound
  > (R-7KWMV); what gives way first is the supervisor's (R-ZE9PQ).

- **Approved / planned new text:**

  > Summary: An attach's catch-up is one snapshot of the session's phase, state and most recent transcript (while
  > starting or failed, with a bounded prefix of the current run's checkout-preparation notices pinned ahead of the
  > newest suffix that fits), then live events with nothing replayed between; a snapshot never nests another or a phase
  > change, which is live only; held prompts appear in it until sent or discarded (reattach on discard in detail), a
  > prompt's `UserPrompt` comes when it goes to the agent and is directly followed by its turn's `TurnStarted`, a prompt
  > the step that makes the agent ready sends comes with its `TurnStarted` before the move to ready, and a load's
  > replayed prompts come while starting with no turn (detail).
  >
  > Detail (paragraph 1): The snapshot holds the session's phase (R-MG4R6), the advertised modes and choices, the plan,
  > the turn in progress, every pending permission request, the prompts the supervisor still holds, and the most recent
  > transcript that fits — pinning a bounded prefix of the current run's checkout-preparation notices ahead of the
  > newest suffix while the phase is starting or failed — with `earlier_omitted` set whenever events were dropped before
  > or between. It holds these within the output bound (R-7KWMV); what gives way first is the supervisor's (R-ZE9PQ).

### Planning spec-compliance findings carried into execution

- PR 03 (trailing-prompt-echo-acknowledgment.md): Settle the ambiguous completion criteria on calling
  self.unhandled("user_message_chunk", out) per R-GB1W8 outside session/load and drop the "or ignore it" branch, which
  would violate R-GB1W8.
- PR 04 (trailing-launch-prompt-same-text.md): Add an explicit spec edit for R-A70GF
  (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md) alongside R-89Q4W
  (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md), and point R-89Q4W's summary to "(accepted gap in detail)" so
  both summaries stay conservative.
- PR 05 (trailing-replay-startup-notices.md): Add explicit spec edits for R-PS4ZX and R-ZE9PQ
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) covering the bounded current-run checkout-preparation notice
  prefix retained across transcript trims and in Starting/Failed snapshots.
- PR 06 (trailing-checkout-hook-output.md): Add explicit spec edits for R-8SQ2T
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) and, once approved by the maintainer, R-20EX4
  (CONTRACT/checkouts.md); preserve checkpoint format 2 under R-AE47K/R-FTVTY by reusing the existing stderr_notices u32
  counter rather than adding a frozen field without a format bump.
- PR 10 (trailing-ready-after-closure.md): Add an explicit spec edit for R-ZE9PQ
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) stating that a run whose stdout already closed before opening
  never moves to Ready; keep phase derived purely from checkpoint state under R-ZE9PQ/R-AE47K/R-FTVTY (do not advance
  driver.phase() to Ready after stdout_closed rather than relying on an uncheckpointed in-memory flag).
- Update R-6A50T (summary and first detail paragraph) in crates/farhelm-proto/src/direct_agent/CONTRACT.md in PR 05
  (with a dated entry in spec-lore/crates/farhelm-proto/HISTORY.md and enforcing tests) to state that Starting/Failed
  catch-up snapshots pin a bounded prefix of the current run's checkout-preparation notices ahead of the newest suffix
  that fits (with earlier_omitted set when events were dropped before or between), and preserve the GUI blast-radius
  invariant that pinned notices are strictly current-run and never precede a surviving RESTART_SEPARATOR.
- Add crates/farhelm-supervisor/src/service/core/direct_agents.rs (targeted by PR 01's restart_direct_session) to the
  plan's spec-for paths routing command so crates/farhelm-supervisor/src/service/core/INTERNALS.md is routed
  automatically.
- Manifest honesty: add "sessions-restart" and "durability-and-upgrades" to implements in
  crates/farhelm-proto/src/direct_agent/CONTRACT.md (since R-MG4R6 pins RESTART_SEPARATOR across restarts and
  checkpoints and R-6A50T specifies Restart session/load replay ordering).
- Comment scope: in PR 04, update the comment at crates/gui/farhelm-gui/src/direct_agent/transcript.rs:333-337 to cite
  R-89Q4W instead of carrying standalone spec-authority "Accepted gap:" prose.

### Concern checklist answers

- **R-3BX7G (supervisor wire): Does it change what an older or newer helm or supervisor sends or accepts (messages,
  framing, the hello, the grid and direct-agent streams, stored launches)?:** yes — PRs 01, 02, 03, 05, 06, and 10
  refine which existing DirectAgentOutput events and orderings are emitted on the direct-agent stream (filtering
  prior-run metadata/plan/exit and closing open tool calls before RESTART_SEPARATOR; atomic step delivery ahead of
  per-viewer refusals; blocking ready-phase user_message_chunk from emitting UserPrompt; pinning bounded current-run
  CheckoutPrep notices in Starting/Failed snapshots; emitting omission + stderr tail notice on verbose startup failure;
  suppressing Ready after stdout_closed). No wire type, variant tag, framing, or protocol version changes. Caught
  automatically by supervisor-wire trigger; R-6A50T is made stale by PR 05 (fix in this work).
- **R-6D400 (terminal and agent host wire): Does it change what a running terminal or agent host, its client tag, the
  client's hello negotiation, adoption and replay, or a stored terminal snapshot or agent checkpoint means to a newer or
  older build?:** yes (narrowly for agent-host checkpoint replay/adoption) — PR 01 changes what events a new Restart
  carries into its agent-host checkpointed transcript, and PRs 05/10 adjust snapshot/replay handling, while keeping
  agent-host wire protocol v1, checkpoint format 2, and all v1/v2 golden fixtures untouched and readable (R-AE47K).
  Caught automatically by running-sessions trigger; complies.
- **R-RDJKN (release site and web): Does it change what the app or helm fetches from get.farhelm.io or farhelm.io, or
  what the feedback endpoint accepts?:** no — none of the 10 PRs touch get.farhelm.io, farhelm.io, whats-new.json,
  announcements, or the feedback endpoint.
- **R-ZM4W8 (persisted state): Does it change what survives a restart, or what an older or newer build reads back (a
  schema, a file format, a state-directory layout, the meaning of stored data; a changed default counts)?:** yes
  (narrowly for in-memory agent-host checkpoints across supervisor restarts; no for SQLite schemas, files on disk, or
  defaults) — PRs 01, 05, and 06 change which existing DirectAgentOutput events sit in a new run's checkpointed
  transcript without altering checkpoint format 2, helm.db/supervisor.db schemas, or stored defaults. Caught by routing;
  complies.
- **R-QMPWJ (running sessions): Could a session started by an older farhelm, or a resumed conversation, hand this build
  something it no longer accepts, or reach a path this change moves or deletes?:** yes — an agent host started by an
  older build (or golden fixture restart-carried.blob) can still hold carried Exited and unclosed ToolCallStarted events
  above RESTART_SEPARATOR; PR 01 retains desktop RESTART_SEPARATOR handling (including closing open tool calls) so older
  checkpoints stay readable and clean, while PR 08/PR 09 rely only on existing PermissionResolved and
  TurnStarted.started_at_ms fields. Caught automatically by running-sessions trigger; complies.
- **R-C5698 (installer and updater layout): Does it change what the installer writes, what the updater or uninstall
  reads, what a release publishes, or what an older installer or app expects to find?:** no — none of the 10 PRs touch
  installer, updater, uninstall, Mac bundle layout, or release artifacts.
- **Path-independent 1: Does it change what an older or newer component sees: a wire message, a protocol version, a
  persisted row or file format, a field's meaning or default? If a snapshot fixture pins the format, did it change with
  it?:** yes — semantic changes to direct-agent stream events and checkpointed transcript contents (see R-3BX7G,
  R-6D400, R-ZM4W8); no wire schema change, protocol bump, or database migration; golden checkpoint fixtures (v1/, v2/)
  stay frozen and untouched (R-AE47K). Caught by supervisor-wire and running-sessions triggers.
- **Path-independent 2: Does it change what survives a restart of the helm, the supervisor or the desktop app, or what a
  running session needs after an update?:** yes — PRs 01, 05, 08, and 09 refine what survives Restart and
  reattach/adoption without breaking older checkpoints or running sessions (R-AE47K). Caught by running-sessions
  trigger; complies.
- **Path-independent 3: Does it change the installer's or updater's layout, the Mac bundle, or what the release site
  serves?:** no — none of these surfaces are touched.
- **Path-independent 4: Does it change the CLI surface agents are taught, or what an agent sees in its terminal?:** no —
  none of the 10 PRs change farhelm agent CLI commands/flags, injected agent instructions, or PTY terminal output.
- **Path-independent 5: Does it add an outbound connection, a credential flow, a trust decision or a destructive
  action?:** no — no new outbound connection, credential flow, trust relaxation, or destructive action (PR 03 tightens
  untrusted agent-output parsing; PR 08 fixes historical permission display only).
- **Path-independent 6: Does it add a per-harness or per-provider branch outside the places AGENTS.md, Code rules,
  names?:** no — all edits stay inside protocol-neutral direct_agent modules and the existing acp.rs protocol driver
  (R-48XTJ).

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
