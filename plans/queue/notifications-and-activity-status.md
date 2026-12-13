# Fix blocked-agent notifications, unread activity hold, and attention rules

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `notifications-and-activity-status`
- Dependencies: none.

## The goal

Execute the 7 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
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

1. PR 01 (`plan/notifications-and-activity-status/01-activity-hold-marks-watched`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-activity-hold-marks-watched-unseen.md`
   (`review_feedback_queue/trailing-activity-hold-marks-watched-unseen.md`)
2. PR 02 (`plan/notifications-and-activity-status/02-notify-reason-limit-messages`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-notify-reason-limit-messages-disagree.md`
   (`review_feedback_queue/trailing-notify-reason-limit-messages-disagree.md`)
3. PR 03 (`plan/notifications-and-activity-status/03-notify-accepts-invalid-asking`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-notify-accepts-invalid-asking-id.md`
   (`review_feedback_queue/trailing-notify-accepts-invalid-asking-id.md`)
4. PR 04 (`plan/notifications-and-activity-status/04-blocked-mark-click-needs`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-blocked-mark-click-needs-mouse-reporting.md`
   (`review_feedback_queue/trailing-blocked-mark-click-needs-mouse-reporting.md`)
5. PR 05 (`plan/notifications-and-activity-status/05-notify-abort-stores-mark`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-notify-abort-stores-mark-without-wake.md`
   (`review_feedback_queue/trailing-notify-abort-stores-mark-without-wake.md`)
6. PR 06 (`plan/notifications-and-activity-status/06-switch-before-row-update`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-switch-before-row-update-sends-no-attention.md`
   (`review_feedback_queue/trailing-switch-before-row-update-sends-no-attention.md`)
7. PR 07 (`plan/notifications-and-activity-status/07-waiting-alert-attention-counted`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-waiting-alert-attention-counted-from-listing.md`
   (`review_feedback_queue/trailing-waiting-alert-attention-counted-from-listing.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 8 proposed product-rule edits
  recorded in `## Spec compliance` verbatim (`R-Q43TG`, `R-8XZ82`, `R-KAMR0` in the initial 2026-12-13 planning
  submission, plus `R-S6QD9`, `R-ZYMSN`, `R-G6GBH`, `R-PB3GC`, and `R-M47XV` in the 2026-12-13 follow-up submission).

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **How should Farhelm stop batched activity updates from marking an already-watched or marked-read running session as
  unread?** Settled choice: Track when the helm marked the session seen (one extra timestamp column in the helm
  database) — keeps marking strictly local to the helm with no supervisor protocol bump, accepting minor clock-skew
  inaccuracy across machines Context: To save CPU on large fleets, a supervisor holds back minor activity timestamp
  updates for running sessions and flushes them in batches. When you watch a running session finish and switch away, or
  manually Mark read / unmute it, the next batched flush can arrive with an older timestamp that looks newer than what
  the helm knew and falsely lights up the blue unread dot.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-activity-hold-marks-watched-unseen.md`

- Outcome: `fix code`.
- Assessment: Confirmed in current code on main (04a8d5a6). In
  `crates/farhelm-supervisor/src/service/ticker.rs:1587-1593, 1744-1793`, working-session activity crossings past the
  one-minute quantum are stored in `held_activity_at` and not written to `last_activity_at` until either a hinting
  transition (such as working -> idle via `publish_held_activity`), session exit (`publish_held_for_ended`), or the
  once-per-quantum fleet flush (`flush_held_activity`). Meanwhile, all three seen-marking paths record the currently
  published `last_activity_at`: automatic open-session marking
  (`crates/gui/farhelm-gui/src/session_list/selection.rs:279-300`), manual Mark read
  (`crates/gui/farhelm-gui/src/session_list/seen.rs:101-110`), and mute expiry/unmute
  (`crates/farhelm-helm/src/session_mute.rs:29-55`). When a session has worked past a quantum without flushing, any seen
  mark taken before the idle sample or flush records the older published stamp P; once idle or the flush publishes the
  held stamp F > P, `R-ZYMSN` turns the row unseen (blue) for output that predates the mark. This contradicts `R-QCJP5`
  ("only subsequent activity can make it unseen again") and is not covered by `R-88N50`'s accepted gap (which only
  accepts working-row age lag and states the unseen dot is not delayed). Real-world hit frequency depends on fleet size
  and timing (unverified).
- Decision: Accepted Q1 per-item recommendation (`fix code`: False unread dots directly undermine the signal users rely
  on to spot sessions needing attention and clearly break the unmute rule, so fixing the behavior while keeping
  fleet-wide batching intact is worthwhile; the choice of mechanism needs maintainer sign-off.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Prevent held activity timestamps from turning an already-watched, manually marked-read, or newly
  unmuted session back into unseen (blue) when published later, while preserving the once-per-minute fleet-wide batching
  for steady working drift (`R-3YG7J`) and respecting `R-ZYMSN` and `R-QCJP5`. Add regression tests covering switching
  away after watching output finish, manual Mark read on a working session, and mute expiry while held activity is
  pending. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-notify-reason-limit-messages-disagree.md`

- Outcome: `fix code`.
- Assessment: Confirmed in current code on main (04a8d5a6). `validate_agent_verb`
  (`crates/farhelm-supervisor/src/service/handlers.rs:3820-3830`) rejects `AgentVerb::Notify` when
  `reason.len() > AGENT_NOTIFY_REASON_CAP * 4` (2000 bytes) with
  `"the reason is {len} bytes, more than the 2000 a notification may carry; keep it to one short sentence"`. Meanwhile
  `notify_reason` (`crates/farhelm-helm/src/agent_requests.rs:1304-1324`) strips presentation-unsafe characters and
  collapses whitespace before enforcing `AGENT_NOTIFY_REASON_CAP` (500 characters) with
  `"more than the 500 a notification may carry"`. Thus an agent gets two conflicting "a notification may carry" limits
  (2000 bytes vs 500 characters), and a raw string over 2000 bytes whose cleaned form would be <= 500 characters is
  refused at the supervisor even though `R-7CNC8` (`CONTRACT/agent-cli-core.md:119`) says only an empty reason or one
  over 500 characters is refused (`R-ZZ53A` and `R-AW5H3` only say the supervisor bounds bytes without specifying the
  2000-byte pre-cleaning cutoff).
- Decision: Accepted Q3 per-item recommendation (`fix code`: Rewording the supervisor's refusal is a tiny, clean fix
  that stops agents from getting contradictory size instructions when shortening an oversized reason.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Reword the supervisor's byte-cap refusal in `validate_agent_verb`
  (`crates/farhelm-supervisor/src/service/handlers.rs`) so it does not claim a notification may carry 2000 bytes
  (instead citing the 500-character notification limit), and update its unit test. If `fix spec+code` is chosen, also
  note the raw 2000-byte pre-cleaning relay bound beside `R-7CNC8` / `R-ZZ53A`. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-notify-accepts-invalid-asking-id.md`

- Outcome: `fix code`.
- Assessment: Partly correct on current main (04a8d5a6). The originally reported bell notice
  (`NoticeContent::AgentBlocked`) and `SessionRef::new(...).unwrap_or_else(|_| session_id.to_owned())` fallback were
  removed when blocked marks replaced bell notices in schema 105 (`crates/farhelm-proto/src/notices.rs:33-35`). However,
  `notify_blocked` (`crates/farhelm-helm/src/agent_requests.rs:1335-1362`) still does NOT validate `session_id` with
  `bare_session_id_problem(session_id)` before writing to `session_blocked` (`state.store.mark_blocked(&key)`) and
  enqueuing an ntfy alert with `session_id.to_owned()` as the title fallback (`cached_session` is always `None` for an
  inadmissible ID). Every other asking-session path (`resolve_target` at `agent_requests.rs:1586`, approvals, and
  `session_listing` at `agent_requests.rs:5113`) rejects or skips inadmissible IDs. Per-host mark storage is still
  capped at `LIST_SESSIONS_CAP` (`R-13P8M`) and ntfy cleans/caps the alert title (`R-645Y8`), so no unsafe display or
  unbounded storage occurs.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Adding the same session-ID check that other agent handlers
  already use is a tiny, self-contained consistency fix that keeps invalid IDs out of stored blocked marks and outgoing
  alerts.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Validate `session_id` with `farhelm_proto::session_ref::bare_session_id_problem(session_id)` at
  the start of `notify_blocked` (`crates/farhelm-helm/src/agent_requests.rs`), refusing inadmissible IDs with
  `invalid_request` (matching `resolve_target`) before writing to `session_blocked` or enqueuing an ntfy alert, and add
  a unit test verifying the refusal stores no mark and queues no alert. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-blocked-mark-click-needs-mouse-reporting.md`

- Outcome: `fix spec`.
- Assessment: Confirmed in current code on main (04a8d5a6). Product rule `R-KAMR0`
  (`CONTRACT/session-status-row.md:576-577`) promises the blocked mark clears "when the user types, pastes, clicks or
  drags in its terminal; the app's own focus reports, pointer motion with no button held and wheel scrolling do not
  count". In code, however, the helm clears the mark on terminal input only for frames forwarded over the terminal
  WebSocket (`crates/farhelm-helm/src/attention.rs:122-135`, matching module rule `R-X79PX` in
  `crates/farhelm-helm/src/session_list/CONTRACT.md:502-503`), and the desktop app forwards mouse frames only when the
  running program has enabled mouse reporting (`crates/gui/farhelm-input-mapping/src/pointer.rs:111-116`,
  `crates/gui/farhelm-gui/src/terminal/attached.rs:3636`). A click when mouse reporting is off sends at most
  `SessionAttention::Interaction` (`crates/gui/farhelm-gui/src/session_pane.rs:716-740`), which the helm deliberately
  ignores for blocked marks (`attention.rs:76`, `R-7MAKJ`). How often common agent TUIs run with mouse reporting off is
  not verified.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Narrowing the product rule to match the module rules and
  existing user docs is a tiny, zero-risk fix, though making plain terminal clicks clear the mark is also a reasonable
  product choice if you prefer clicks to work consistently regardless of mouse reporting.) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: If `fix spec`: narrow `R-KAMR0` (`CONTRACT/session-status-row.md`) to state that clicks or drags
  in a terminal clear the blocked mark only when forwarded to the running program (when mouse reporting is on), aligning
  it with `R-X79PX` and `R-7MAKJ`. If `fix spec+code`: distinguish deliberate pointer clicks in an active session pane
  from wheel scrolling so clicks clear the blocked mark even with mouse reporting off, and align `R-KAMR0`, `R-X79PX`,
  `R-7MAKJ`, and `R-0Y33Y`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-notify-abort-stores-mark-without-wake.md`

- Outcome: `fix code`.
- Assessment: Confirmed in current code on main (04a8d5a6). `AgentVerb::Notify` returns `false` from `is_mutating()`
  (`crates/farhelm-proto/src/lib.rs:2650-2659`, whose comment still refers to the retired bell notice), so
  `SupervisorClient::spawn_agent_answer` (`crates/farhelm-helm/src/client.rs:2790, 2896-2898`) registers its task in
  `agent_tasks` where `abort_agent_tasks` (`client.rs:2113-2122`) cancels it on connection withdrawal. Inside
  `notify_blocked` (`crates/farhelm-helm/src/agent_requests.rs:1335-1362`), `state.store.mark_blocked(&key).await?` runs
  on the blocking SQLite thread (`crates/farhelm-helm/src/store/session_blocked.rs:201-263`), followed sequentially by
  `if marked.newly_blocked { state.manager.events().bump(); }`, `attention::cleared_marks(... &marked.evicted)`, a
  cached title lookup, and `state.ntfy.enqueue_blocked(...)`. Aborting the future while `mark_blocked` is pending lets
  the DB commit complete while skipping the revision bump, evicted-mark alert withdrawals, and alert enqueue; a retry
  sees `newly_blocked == false` and still does not bump. Whether the connection withdrawal itself promptly triggers an
  unrelated host-state bump in practice is unverified, and even then evicted alerts and the new alert remain skipped.
  Note that flipping `is_mutating()` to `true` directly would break
  `notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags` (`CONTRACT/agent-cli-core.md:574`), so a server-owned task
  or separate ownership distinction is needed under `R-S6GA7` / `R-CWTPV`.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Moving the short blocked-report sequence onto a
  server-owned task is a small fix that directly matches Farhelm's server-owned work principle without changing
  session-lock behavior, while also cleaning up a stale comment.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: Run `notify_blocked`'s mark-bump-evict-alert sequence
  (`crates/farhelm-helm/src/agent_requests.rs`) on a server-owned task per `R-S6GA7` and `R-CWTPV` without taking the
  supervisor's session change fence (preserving `notify_takes_no_fence_asks_nobody_and_keeps_its_wire_tags`), update the
  stale `is_mutating` comment in `crates/farhelm-proto/src/lib.rs`, and add a regression test proving cancellation
  during `mark_blocked` still bumps events, processes evictions, and enqueues the alert. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-switch-before-row-update-sends-no-attention.md`

- Outcome: `fix spec`.
- Assessment: Confirmed in current code on main (04a8d5a6). `selection::switch_to`
  (`crates/gui/farhelm-gui/src/session_list/selection.rs:325-343`) sends `SessionAttention::Switch` only when
  `reads_waiting` is true on the app's local store row (or quick-switcher row). During the helm-to-app push window after
  the helm sees a wait or records a blocked mark, the user's switch qualifies under `R-KAMR0`
  (`CONTRACT/session-status-row.md:574-575`), `R-8XZ82` (`CONTRACT/notifications-alerts.md:250-252`), and `R-Q43TG`
  (`CONTRACT/notifications-alerts.md:57`), yet the desktop app drops the signal. Module rule `R-B7W3Y`
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md:189-198`) requires the waiting gate on the unsound rationale
  that a switch to a non-waiting row "would withdraw nothing", without accepting the propagation gap. The
  `selection.rs:36-38` comment claims the pane's `interaction` signal covers it, but `interaction` requires further
  input after the row catches up and never clears a blocked mark (`crates/farhelm-helm/src/attention.rs:76`). Practical
  helm-to-app push latency under load is unverified.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: On a local desktop-to-helm connection the propagation
  window is normally tiny, so documenting it as an accepted gap preserves zero traffic on ordinary switches with minimal
  work—though always sending the switch signal is also simple if you prefer to close the gap completely.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: If `fix spec`: update `R-B7W3Y` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) to
  replace the unsound "would withdraw nothing" rationale with an explicit accepted gap for switches during the
  helm-to-app row-update propagation window, and correct the `selection.rs` comment about interaction clearing blocked
  marks. If `fix spec+code`: remove the `reads_waiting` gate in `selection::switch_to` so every user switch in an active
  window sends `SessionAttention::Switch`, update `R-B7W3Y` accordingly, and add a test covering a switch before the row
  reads waiting. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-waiting-alert-attention-counted-from-listing.md`

- Outcome: `fix spec`.
- Assessment: Confirmed in current code on main (04a8d5a6). In `crates/farhelm-helm/src/manager.rs:5924, 6016-6020`,
  `alert_policy.observe` receives `tokio::time::Instant::now()` taken after `refresh_once` and `publish_refresh` finish,
  rather than `refresh_started` (line 5924) or the remote wait start. `Policy::observe`
  (`crates/farhelm-helm/src/ntfy.rs:249-270`) records that instant as `Spell::Pending(now)` -> `Alert::started_at`, and
  `Attention::withdrawn_since_start` (`ntfy.rs:591-602`) withdraws an alert only when `last_aware >= alert.started_at`.
  Terminal input arriving before that post-refresh instant is dated earlier (`attention.rs:148`) and fails to withdraw
  the alert (though input that answers the prompt usually ends the waiting spell before settling + grace expires).
  `CONTRACT/notifications-alerts.md` `R-Q43TG` states attention counts "from the moment the wait or report began, the
  3-second settling time included", whereas `R-5M4P1` accepts late helm observation only for alert delay and `R-441ZS`
  (`crates/farhelm-helm/src/notices/INTERNALS.md:79`) uses "the spell's first Waiting reading". How often users act in
  this window without ending the wait is unverified.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Because the helm cannot reliably know the exact remote wait
  start on its own clock anyway, aligning the product wording with the existing observation-based alert rules is the
  cleanest and most accurate resolution.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: If `fix spec`: clarify `R-Q43TG` (`CONTRACT/notifications-alerts.md`) to state that for a
  detected wait, attention counts from when the helm first observes the session as waiting (aligning with `R-5M4P1` and
  `R-441ZS`). If `fix spec+code`: also pass `refresh_started` into the spell's attention-start timestamp in
  `crates/farhelm-helm/src/manager.rs` and `crates/farhelm-helm/src/ntfy.rs` (keeping the 3-second settling check
  accurate) and state the remaining host-to-helm observation gap in `R-Q43TG`. Remove the feedback file and its index
  entry.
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

PR 01 (`trailing-activity-hold-marks-watched-unseen.md`) uses the settled helm-side wall-clock mark ceiling
(`seen_marked_at` nullable `INTEGER` Unix-seconds column on `session_seen` in `helm.db`, schema migration 109 -> 110,
preserving helm-local marks and supervisor wire compatibility while accepting cross-machine clock skew under `R-N0SK6`
and `R-ZYMSN`), paired with a `Running`-only on-leave mark in `selection.rs` respecting `R-91S3P`. For PR 05, reusing
the helm's existing `crate::run_owned` (`crates/farhelm-helm/src/lib.rs:1790`) inside `notify_blocked` is strictly
simpler than adding a new `AgentVerb` predicate in `farhelm-proto` or editing `SupervisorClient::spawn_agent_answer`. PR
02 rewords only the supervisor byte-cap refusal without moving cleaning into the supervisor (`R-ZZ53A`), and PRs 03, 04,
06, and 07 are minimal and clean as scoped in `outcomes.md`.

PR 01 (`trailing-activity-hold-marks-watched-unseen.md`, `fix spec+code` — settled `helm-wall-clock` mechanism): Extend
`crates/gui/farhelm-gui/src/session_list/selection.rs` (`seen_due` / selection change path) to emit a best-effort seen
mark when leaving a currently-seen, unmuted, non-retired `Running` session (preserving `R-91S3P` so a manually unread
open session is not marked on leave). In `crates/farhelm-helm/src/store.rs`, add nullable `seen_marked_at INTEGER` (Unix
seconds) to `session_seen` via idempotent schema migration 109 -> 110 (tolerating version-only rewinds, preserving
`SESSION_SEEN_PAIRED_SCHEMA` and `helm-v26.sql` historical fixtures, `NULL` for pre-migration rows). Update
`crates/farhelm-helm/src/sessions.rs` (`mark_seen` advances `seen_marked_at` monotonically even when `seen_activity_at`
is unchanged, while bumping the fleet-events revision only when `seen_activity_at` changes or a row is inserted/deleted
per `R-WYVYZ`; `clear_seen` deletes the whole row so `seen_marked_at` clears on Mark unread per `R-X848T`),
`crates/farhelm-helm/src/store/session_mutes.rs` (`unmute_session` advances both `seen_activity_at` and `seen_marked_at`
in the same transaction per `R-5PHKR`), `crates/farhelm-proto/src/ui_channel.rs` (carry additive optional
`seen_marked_at: Option<i64>` with `#[serde(default, skip_serializing_if = "Option::is_none")]` on `SessionRow` so
`SessionRow.seen_activity_at` preserves the exact host activity stamp for existing tests, updating
`crates/farhelm-helm/http-contract/session-list.json` and `http_contract_tests.rs` if serialized on the fixture row),
`crates/farhelm-helm/src/aggregate.rs`, and `crates/gui/farhelm-gui/src/session_list/status.rs` (`unseen` compares
`effective_activity()` against `seen_activity_at.max(seen_marked_at)`). Update the 5 approved
`CONTRACT/session-status-row.md` rules (`R-S6QD9`, `R-ZYMSN`, `R-G6GBH`, `R-PB3GC`, `R-M47XV`) and the module rules
(`R-E3168`, `R-WYVYZ`, `R-5PHKR`, and `SessionRow.seen_marked_at` in `crates/farhelm-helm/src/session_list/CONTRACT.md`)
together with dated history entries in `spec-lore/HISTORY.md` and
`spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md`.

PR 02 (`trailing-notify-reason-limit-messages-disagree.md`, `fix code`): Reword only the byte-cap error string in
`validate_agent_verb` (`crates/farhelm-supervisor/src/service/handlers.rs:3820-3830`) to cite
`farhelm_proto::AGENT_NOTIFY_REASON_CAP` (500 characters) without claiming a notification carries 2,000 bytes, keeping
the raw `AGENT_NOTIFY_REASON_CAP * 4` pre-cleaning relay bound intact (`R-ZZ53A`), and update
`validate_agent_verb_bounds_the_notify_reason` (`handlers.rs:7390-7400`).

PR 03 (`trailing-notify-accepts-invalid-asking-id.md`, `fix code`): At the entry of `notify_blocked`
(`crates/farhelm-helm/src/agent_requests.rs:1335-1362`), reuse
`farhelm_proto::session_ref::bare_session_id_problem(session_id)` and `crate::sessions::invalid_request(...)` (matching
`resolve_target` at `agent_requests.rs:1586-1590`) before calling `mark_blocked` or `enqueue_blocked`; add a unit test
beside `notify_marks_the_asking_session_blocked_and_writes_no_notice` (`agent_requests.rs:6452`).

PR 04 (`trailing-blocked-mark-click-needs-mouse-reporting.md`, `fix spec`): Narrow `R-KAMR0` in
`CONTRACT/session-status-row.md:576-577` to state that clicks or drags clear the blocked mark only when forwarded to the
running program (mouse reporting enabled), aligning with `R-X79PX` and `R-7MAKJ`; leave `R-8XZ82` and runtime code
unchanged.

PR 05 (`trailing-notify-abort-stores-mark-without-wake.md`, `fix code`): Reuse `crate::run_owned`
(`crates/farhelm-helm/src/lib.rs:1790`) directly inside `notify_blocked`
(`crates/farhelm-helm/src/agent_requests.rs:1335-1362`) around the
`mark_blocked -> events().bump() -> attention::cleared_marks -> cached_session -> ntfy.enqueue_blocked` sequence (after
PR 03's ID validation) instead of adding a new `AgentVerb` predicate or changing `client.rs:2896`; update the stale
`AgentVerb::Notify` notice comments in `crates/farhelm-proto/src/lib.rs:2653-2659` (and line 2708); add a cancellation
regression test parking `HelmStore.conn` during `mark_blocked` (with `LIST_SESSIONS_CAP` seeded marks) and dropping the
`notify_blocked` future.

PR 06 (`trailing-switch-before-row-update-sends-no-attention.md`, `fix spec`): Update `R-B7W3Y` in
`crates/gui/farhelm-gui/src/session_list/CONTRACT.md:189-198` (and summary line 85 if needed) to document the
helm-to-app propagation window as an explicit accepted gap, and correct the inaccurate module comment in
`crates/gui/farhelm-gui/src/session_list/selection.rs:33-38`; leave `switch_to`/`reads_waiting` unchanged.

PR 07 (`trailing-waiting-alert-attention-counted-from-listing.md`, `fix spec`): Clarify `R-Q43TG` in
`CONTRACT/notifications-alerts.md` (summary line 57 and detail line 264) so detected-wait attention counts from when the
helm first observes the session as waiting (aligning with `R-5M4P1` and `R-441ZS`); leave `manager.rs` and `ntfy.rs`
unchanged.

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
`cargo xtask records path plan/notifications-and-activity-status` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open
`plan/notifications-and-activity-status/*` PRs exist on GitHub, read the entire log, all open
`plan/notifications-and-activity-status/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against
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
  on `main@origin` (or on this plan's own open `plan/notifications-and-activity-status/*` PRs when resuming, after a
  careful rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/notifications-and-activity-status/<nn>-<short-name>` (for example
  `plan/notifications-and-activity-status/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/notifications-and-activity-status/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/notifications-and-activity-status executor -m 'push <bookmark>'`), then
  push the bookmark, and log the pushed commit ID in `plan/notifications-and-activity-status`'s `log.md`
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

- **Status file:** `farhelm-plan-notifications-and-activity-status-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/notifications-and-activity-status` record directory.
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

Log major design and implementation decisions in `plan/notifications-and-activity-status`'s `log.md` as they happen with
a scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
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

This goal is done when the linear stack of open draft `plan/notifications-and-activity-status/*` PRs (open, not ready,
not merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/agent-cli-core.md CONTRACT/notifications-alerts.md CONTRACT/session-status-row.md crates/farhelm-helm/src/agent_requests.rs crates/farhelm-helm/src/aggregate.rs crates/farhelm-helm/src/attention.rs crates/farhelm-helm/src/client.rs crates/farhelm-helm/src/manager.rs crates/farhelm-helm/src/notices/INTERNALS.md crates/farhelm-helm/src/ntfy.rs crates/farhelm-helm/src/session_list/CONTRACT.md crates/farhelm-helm/src/session_list/INTERNALS.md crates/farhelm-helm/src/session_mute.rs crates/farhelm-helm/src/sessions.rs crates/farhelm-helm/src/store.rs crates/farhelm-helm/src/store/session_blocked.rs crates/farhelm-helm/src/store/session_mutes.rs crates/farhelm-proto/src/lib.rs crates/farhelm-proto/src/notices.rs crates/farhelm-proto/src/ui_channel.rs crates/farhelm-supervisor/src/service/handlers.rs crates/farhelm-supervisor/src/service/ticker.rs crates/gui/farhelm-gui/src/session_list/CONTRACT.md crates/gui/farhelm-gui/src/session_list/seen.rs crates/gui/farhelm-gui/src/session_list/selection.rs crates/gui/farhelm-gui/src/session_list/status.rs crates/gui/farhelm-gui/src/session_pane.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-input-mapping/src/pointer.rs
python3 -B scripts/spec-for --part notifications-alerts
python3 -B scripts/spec-for --part notifications-notices
python3 -B scripts/spec-for --part session-status-row
python3 -B scripts/spec-for --part session-identity
```

### Must honor

- R-STXSN (INTERNALS.md): keep product parts and module specs aligned on observable behavior.
- R-F64VS (INTERNALS.md): surface conflicts with maintainer-confirmed decisions (R-8XZ82) before changing them.
- R-4DGJ9 (INTERNALS.md): reconcile detailed contracts and history when a maintainer-confirmed decision changes.
- R-S6GA7 (INTERNALS.md): run notify_blocked's state-changing work on a server-owned task so connection loss drops only
  the reply.
- R-CWTPV (INTERNALS.md): fix disconnect-interrupted handlers by moving execution to a server-owned task.
- R-KT45S (INTERNALS.md): treat supervisor-reported session claims as untrusted beyond host-local effects.
- R-RJVZX (INTERNALS.md): reject control/direction-changing characters in session IDs at ingress.
- R-BN9KY (CONTRACT/global.md): treat remote supervisor messages as untrusted at helm ingress.
- R-RJET0 (CONTRACT/agent-cli-core.md): farhelm agent notify always concerns only the asking session.
- R-7CNC8 (CONTRACT/agent-cli-core.md): helm cleans notify reasons and enforces the empty and 500-character limits.
- R-GXX3A (CONTRACT/agent-cli-core.md): valid notify marks the asking session blocked, queues the blocked alert when on,
  and exits zero.
- R-MJVWY (CONTRACT/agent-cli-core.md): notify works uniformly across every host kind over the authenticated relay.
- R-1CJPZ (CONTRACT/agent-cli-approvals.md): farhelm agent notify never asks for user approval.
- R-5M4P1 (CONTRACT/notifications-alerts.md): send one waiting alert per spell after 3 seconds from helm observation,
  then grace period.
- R-0880Z (CONTRACT/notifications-alerts.md): blocked alerts carry the cleaned agent reason through the waiting-alert
  queue and rate cap.
- R-P9EN0 (CONTRACT/notifications-alerts.md): blocked reports mark the session blocked regardless of ntfy switches.
- R-8QPR7 (CONTRACT/notifications-alerts.md): blocked reason appears only in the ntfy alert.
- R-JGNN8 (CONTRACT/notifications-alerts.md): waiting alerts withdraw on wait end or disconnect; blocked alerts withdraw
  on mark clear and survive disconnect.
- R-46MDH (CONTRACT/notifications-alerts.md): only R-8XZ82's evidence about that one session counts as attention.
- R-XE5TW (CONTRACT/notifications-alerts.md): grace period follows the 3-second settling time; rate cap applies at send
  time.
- R-645Y8 (CONTRACT/notifications-alerts.md): alerts sanitize and cap titles/host names at 200 characters and add no
  screen contents or paths.
- R-2ZTGW (CONTRACT/session-identity.md): refuse bare session IDs over 40 UTF-8 bytes at helm ingress.
- R-H2AN6 (CONTRACT/session-identity.md): refuse empty, control-containing, and dot-segment bare session IDs at helm
  ingress.
- R-CD77R (CONTRACT/session-identity.md): bind every session reference and viewer mark to its reporting host entry.
- R-DHK74 (CONTRACT/session-identity.md): helm prefixes reported session IDs with the reporting entry's UUID.
- R-NV3RZ (CONTRACT/session-list.md): last-activity age and seen/unseen state never move a row's sort position.
- R-GXN8V (CONTRACT/session-list.md): muted sessions sort on their frozen key except while waiting on a connected host.
- R-RHKJX (CONTRACT/session-list.md): ending a mute keeps the frozen key until the next observed work start unless
  connected and waiting.
- R-YMZW6 (CONTRACT/environments-containers.md): switching to a retired containerized session still clears its blocked
  mark.
- R-N9EVV (crates/SHARED/agent-relay.md): supervisor authenticates per-session credentials; helm validates bare-ID
  syntax without re-verifying credentials.
- R-AHEN3 (crates/SHARED/agent-relay.md): AgentVerb::is_mutating remains the single exhaustive mutating-verb match
  shared by supervisor and helm.
- R-QDESX (crates/SHARED/agent-relay.md): AgentVerb::Notify stays non-mutating and takes no supervisor session change
  fence.
- R-66SF7 (crates/SHARED/agent-relay.md): preserve outcome-unknown vs retry-safe disconnect classification from
  is_mutating().
- R-8K281 (crates/SHARED/agent-relay.md): keep Unavailable as the retry-free failure kind when nothing holds a
  non-mutating request.
- R-QYJS7 (crates/SHARED/agent-relay.md): keep validate_agent_verb as the relay's own doorway bound check.
- R-ZZ53A (crates/SHARED/agent-relay.md): supervisor relay bounds only raw byte length of notify reasons; helm cleans
  and bounds characters.
- R-716X2 (crates/SHARED/agent-relay.md): relay doorway bounds never relax helm validation.
- R-3FF5Q (crates/farhelm-helm/INTERNALS.md): every mutation of a pushed collection bumps the fleet feed at its shared
  mutation boundary.
- R-DYWG3 (crates/farhelm-helm/src/agent_requests/CONTRACT.md): check that an agent request's connection is still
  current before acting.
- R-RQJ4A (crates/farhelm-helm/src/agent_requests/INTERNALS.md): forwarded session claims add no trust to supervisor
  messages.
- R-58HTW (crates/farhelm-helm/src/client/CONTRACT.md): dropping the last supervisor-client handle still closes the
  transport even with pending upcalls.
- R-RMEXQ (crates/farhelm-helm/src/client/CONTRACT.md): manager closes withdrawn connections explicitly while obsolete
  handles exist.
- R-Y967T (crates/farhelm-helm/src/client/CONTRACT.md): connection close/retirement never cancels started state-changing
  work.
- R-5G46G (crates/farhelm-helm/src/client/CONTRACT.md): keep the four-slot per-connection cap on agent answer tasks.
- R-7P9NS (crates/farhelm-helm/src/manager/INTERNALS.md): connected hosts refresh on supervisor change hints with
  30-second backstop poll.
- R-ZHA8A (crates/farhelm-helm/src/manager/INTERNALS.md): enforce the 200 ms minimum gap between hinted refreshes on the
  helm side.
- R-PA1T9 (crates/farhelm-helm/src/manager/INTERNALS.md): hinted refreshes always raise a fleet feed event.
- R-9HWHF (crates/farhelm-helm/src/manager/INTERNALS.md): keep the 30-second backstop poll's changed-only rule.
- R-611TM (crates/farhelm-helm/src/manager/INTERNALS.md): keep 3-second retry for failed hinted refreshes and deadline
  refreshes for waiting spells.
- R-AW5H3 (crates/farhelm-helm/src/notices/INTERNALS.md): notify_blocked cleans reason, marks only asking session, bumps
  feed only on newly blocked, and try-sends blocked alert.
- R-JT5RA (crates/farhelm-helm/src/notices/INTERNALS.md): waiting alerts observe fresh accepted listings in each
  connection's refresh loop, never the cache.
- R-49RWM (crates/farhelm-helm/src/notices/INTERNALS.md): host loop refreshes at the earliest pending spell's 3-second
  deadline.
- R-PZ5XH (crates/farhelm-helm/src/notices/INTERNALS.md): grace period and withdrawal records remain in the sender's
  shared Attention.
- R-441ZS (crates/farhelm-helm/src/notices/INTERNALS.md): queued alerts carry their start (first Waiting reading, or
  blocked report read before writing the mark).
- R-30P76 (crates/farhelm-helm/src/notices/INTERNALS.md): sender re-reads settings on take, drops alerts withdrawn
  at/after start, and keeps earlier due time on repeats.
- R-898F6 (crates/farhelm-helm/src/notices/INTERNALS.md): withdrawals take only the Attention lock and are remembered
  with their timestamps.
- R-XJBGQ (crates/farhelm-helm/src/session_list/CONTRACT.md): PUT /api/sessions/{id}/seen stays helm-local and never
  contacts the owning host.
- R-A8882 (crates/farhelm-helm/src/session_list/CONTRACT.md): seen route refuses retired containerized sessions before
  owner checks or writes.
- R-WYVYZ (crates/farhelm-helm/src/session_list/CONTRACT.md): seen writes bump the fleet feed only when the stored stamp
  changes.
- R-MCBY4 (crates/farhelm-helm/src/session_list/CONTRACT.md): PUT /api/sessions/{id}/mute stays helm-local without
  contacting the host and keeps existing deadlines on repeat mute.
- R-YQS9C (crates/farhelm-helm/src/session_list/CONTRACT.md): mute sort reads stored values without database writes.
- R-7MAKJ (crates/farhelm-helm/src/session_list/CONTRACT.md): POST /api/sessions/{id}/attention stays helm-local,
  enforces the 1-minute age_ms cap, and clears blocked marks only on switch.
- R-BNZR6 (crates/farhelm-helm/src/session_list/CONTRACT.md): attention route keeps accepting retired containerized
  sessions.
- R-13P8M (crates/farhelm-helm/src/session_list/CONTRACT.md): session_blocked keeps at most LIST_SESSIONS_CAP newest
  marks per host.
- R-X79PX (crates/farhelm-helm/src/session_list/CONTRACT.md): blocked marks clear on forwarded user-produced
  terminal/direct-agent input, Stop/Restart, Delete/Replace, switch, and accepted listings.
- R-500CV (crates/farhelm-helm/src/session_list/INTERNALS.md): one ListSessions request and one identity-bound cache
  replacement per refresh.
- R-F7V95 (crates/farhelm-helm/src/session_list/INTERNALS.md): cache refresh writes only changed rows in one
  transaction.
- R-9T31D (crates/farhelm-helm/src/session_list/INTERNALS.md): seen state stays in session_seen keyed by (host_id,
  session_id).
- R-DNNJY (crates/farhelm-helm/src/session_list/INTERNALS.md): keep the accepted 1-minute quantization gap on
  last_activity_at.
- R-5PHKR (crates/farhelm-helm/src/session_list/INTERNALS.md): ending a mute advances seen and releases the mute in one
  transaction.
- R-XPFWZ (crates/farhelm-helm/src/session_list/INTERNALS.md): timed unmute reads the helm's last servable observation
  inside the mute transition transaction and matches the deadline.
- R-KSS5D (crates/farhelm-helm/src/session_list/INTERNALS.md): mute expiry runs at helm startup and rechecks wall time
  at least once a minute while armed.
- R-M52H9 (crates/farhelm-helm/src/session_list/INTERNALS.md): blocked marks live in session_blocked keyed by (entry,
  session).
- R-WS4A4 (crates/farhelm-helm/src/session_list/INTERNALS.md): in-memory blocked set stays a superset of
  session_blocked.
- R-7GK73 (crates/farhelm-helm/src/session_list/INTERNALS.md): every blocked-mark removal (including cap evictions)
  flows through attention::cleared_marks.
- R-QFDQ8 (crates/farhelm-helm/src/session_list/INTERNALS.md): terminal clearing inspects only frame tag and mouse
  fields (direct-agent t tag) and clears asynchronously on a per-session task.
- R-1CJ8X (crates/farhelm-helm/src/session_list/INTERNALS.md): attention endpoints and counted terminal frames notify
  Alerts::note_attention.
- R-T0W1T (crates/farhelm-helm/src/session_list/INTERNALS.md): dated trailing interactions withdraw only alerts started
  by receipt minus age_ms.
- R-4DZA6 (crates/farhelm-helm/src/sessions/CONTRACT.md): terminal WebSocket relay forwards grid/direct-agent messages
  unchanged while inspecting only input kind and mouse fields.
- R-STXSN (INTERNALS.md): Reconcile product parts and module specs rather than leaving them in conflict.
- R-SMCM7 (INTERNALS.md): Treat confirmed decisions and unconfirmed rules as authoritative.
- R-F64VS (INTERNALS.md): Keep R-KAMR0's 2026-12-11 maintainer-confirmed direct-agent /clear decision intact.
- R-4DGJ9 (INTERNALS.md): Reconcile detailed contracts whenever a confirmed decision changes.
- R-S6GA7 (INTERNALS.md): Run notify_blocked's state-changing work on a server-owned task so disconnect never leaves it
  half done.
- R-CWTPV (INTERNALS.md): Fix notify_blocked disconnect truncation by moving execution onto a server-owned task, not
  patching steps.
- R-KT45S (INTERNALS.md): Validate supervisor-supplied session IDs at helm ingress without widening supervisor trust.
- R-RJVZX (INTERNALS.md): Reject control/direction-changing session IDs at ingress via the shared admission predicate.
- R-7NVTN (INTERNALS.md): Add no start-up sweep or inter-process locking without maintainer approval.
- R-0GZCQ (CONTRACT/global.md): Surface concrete, actionable errors (including accurate notification reason length
  limits).
- R-BN9KY (CONTRACT/global.md): Treat remote supervisor messages (including notify_blocked session_id) as untrusted at
  helm ingress.
- R-CZJE4 (CONTRACT/global.md): Keep a broken or malicious host's invalid session ID from disrupting helm state or
  alerts.
- R-KFV1D (CONTRACT/session-status-row.md): Allow blocked agents to mark their session blocked via farhelm agent notify.
- R-ZXCRA (CONTRACT/session-status-row.md): Keep blocked sessions reading as waiting across all surfaces.
- R-3N5WK (CONTRACT/session-status-row.md): Keep blocked marks separate from supervisor-reported status.
- R-F8MVJ (CONTRACT/session-status-row.md): Keep blocked marks persisted across helm restarts, bounded per host, with
  evictions processed even on disconnect.
- R-X848T (CONTRACT/session-status-row.md): Preserve manual Mark read / Mark unread toggle semantics on rows and live
  dots (with `clear_seen` deleting the entire `session_seen` row so `seen_marked_at` clears on Mark unread).
- R-91S3P (CONTRACT/session-status-row.md): Keep manual Mark unread on the open session sticky until leaving and
  returning or new output arrives (PR 01's on-leave refresh skips currently-unseen rows).
- R-QCJP5 (CONTRACT/session-status-row.md): Mark a session seen through its current activity when a mute ends (including
  by expiry) so only later activity makes it unseen (with the documented cross-machine clock-skew gap in `R-ZYMSN`).
- R-4WQD3 (CONTRACT/session-status-row.md): Keep last-active defined as last seen working or start of waiting, excluding
  idle redraws.
- R-8V78A (CONTRACT/session-status-row.md): Keep the same last-active time driving displayed age and unseen state.
- R-N0SK6 (CONTRACT/session-status-row.md): Preserve independent host/helm clocks (PR 01 accepts cross-machine clock
  skew explicitly in `R-ZYMSN` and `R-E3168`).
- R-Q4M6Z (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Keep status sampling off the attach and input
  paths.
- R-8XQ6X (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Keep last_activity_at dated by the supervisor
  ticker into the session row and wire.
- R-RRR6Z (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Advance last_activity_at only across the
  one-minute quantum.
- R-QRGDS (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Publish observed sample time, never flush/publish
  time.
- R-2Y4WV (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Keep last_activity_at monotonic in SQL and memory.
- R-88N50 (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Keep idle, waiting, ended ages and the unseen dot
  undelayed while allowing working-row age lag.
- R-XK4BD (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Keep held-activity loss on supervisor stop
  accepted unless changed by decision.
- R-N51NF (crates/farhelm-supervisor/src/service/status/INTERNALS.md): Keep durable writes per session per quantum and
  fleet-wide UI wakes bounded.
- R-3YG7J (crates/farhelm-supervisor/src/service/status/INTERNALS.md): Preserve once-per-quantum fleet-wide batching for
  steady working activity drift.
- R-GHG95 (crates/farhelm-proto/CONTRACT.md): Keep same-version wire changes strictly additive and safely ignorable.
- R-BHMV9 (crates/farhelm-proto/CONTRACT.md): Bump protocol version for any incompatible or semantically load-bearing
  wire change.
- R-62WE3 (crates/farhelm-proto/CONTRACT.md): Add no non-additive wire change to a shipped protocol version; keep
  AgentVerb::Notify tags and is_mutating() unchanged.
- R-5T2HF (crates/farhelm-proto/CONTRACT.md): Preserve SessionInfo.last_activity_at wire meaning and 0 fallback to
  created_at.
- R-CHFBM (crates/farhelm-proto/CONTRACT.md): Enforce the 40-byte bare session-ID admission predicate at notify_blocked
  helm ingress.
- R-TM18F (crates/farhelm-proto/CONTRACT.md): Keep supervisor wire IDs bare under the relay limit.
- R-MQYER (crates/farhelm-supervisor/src/service/CONTRACT.md): Emit SessionsChanged hints only when listed values
  change, never merely for serving ListSessions.
- R-FGV3A (crates/farhelm-supervisor/src/service/CONTRACT.md): Never run capture sweeps or commit outcomes inside
  ListSessions replies.
- R-ZZXEG (crates/farhelm/src/agent/CONTRACT.md): Keep taught farhelm agent verbs, flags, aliases, and valid input
  acceptance unchanged.
- R-0776A (CONTRACT/durability-and-upgrades.md): Preserve mixed-build interoperability across helm and supervisors
  within a protocol version.
- R-HECB1 (CONTRACT/durability-and-upgrades.md): Refuse incompatible protocol versions cleanly if PR 01's mechanism
  requires a protocol bump.
- R-JS9B1 (CONTRACT/durability-and-upgrades.md): Keep same-protocol builds interoperating cleanly.
- R-N7GHQ (crates/farhelm-supervisor/src/service/CONTRACT.md / CONTRACT/host-operation-waits.md): Keep AgentVerb::Notify
  off the supervisor session change fence so blocked notifications never block behind held management locks.
- R-1QVQG (CONTRACT/host-operation-waits.md): Keep session status and listing responsive without waiting on management
  operations.
- R-48TET (SHARED/running-sessions.md): Keep valid authenticated own-bare session IDs accepted on their requesting
  entry.
- R-S6GA7 (INTERNALS.md): Run notify_blocked's mark, revision bump, eviction handling, and alert enqueue on a
  server-owned task so a supervisor disconnect cannot leave it half done.
- R-CWTPV (INTERNALS.md): Fix notify_blocked's disconnect race by moving execution onto a server-owned task rather than
  adding per-step recovery code.
- R-RJVZX (INTERNALS.md): Reject inadmissible session IDs at notify_blocked ingress before storing or alerting.
- R-KT45S (INTERNALS.md): Keep supervisor trust scoped to its own host and validate session_id at helm ingress.
- R-0GZCQ (CONTRACT/global.md): Keep refusals concrete and actionable (PR 02 500-char notify error) and keep manual Mark
  read error surfacing vs. automatic best-effort seen marks.
- R-BN9KY (CONTRACT/global.md): Treat supervisor-supplied session_id and notify text as untrusted at helm ingress.
- R-STXSN (INTERNALS.md): Keep product parts authoritative over module specs; surface conflicts rather than silently
  resolving them.
- R-SMCM7 (INTERNALS.md): Respect maintainer-confirmed decisions (R-KAMR0 direct-agent clearing, R-5M4P1).
- R-F64VS (INTERNALS.md): Do not conflict with maintainer-confirmed decisions without maintainer approval.
- R-4DGJ9 (INTERNALS.md): Reconcile detailed contracts when any confirmed decision changes.
- R-7NVTN (INTERNALS.md): Add no start-up sweeps or inter-process locking without explicit maintainer approval.
- R-JF35D (INTERNALS.md): Keep CLI commands, subcommands, and flags unchanged (or update every mention together).
- R-R73TB (INTERNALS.md): Add no blanket cross-layer error code mappings in PR 02 or PR 03.
- R-TJ3KT (CONTRACT/security.md): Keep outgoing ntfy alert payloads matching disclosures without leaking malformed IDs.
- R-07RYQ (CONTRACT/security.md): Keep host-supplied text escaped outside terminals.
- R-12H9H (crates/gui/farhelm-gui/src/session_list/CONTRACT.md): Status surfaces read SessionRow::effectively_waiting
  while lifecycle guards read raw supervisor status.
- R-0Y33Y (crates/gui/farhelm-gui/src/session_pane/CONTRACT.md): Keep passive pane interaction listeners unchanged.
- R-11XY6 (crates/gui/farhelm-gui/src/session_pane/CONTRACT.md): Keep per-session 2-second trailing interaction throttle
  unchanged.
- R-H800G (crates/gui/farhelm-gui/src/store/CONTRACT.md): GUI views keep no local copy of shared seen/blocked state
  ahead of the store.
- R-PQZHY (crates/gui/farhelm-gui/src/store/CONTRACT.md): Keep the GUI store fed only by the UI channel.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-Q43TG` in `CONTRACT/notifications-alerts.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary (CONTRACT/notifications-alerts.md:57-58):
  >
  > - R-Q43TG: Attention counts from the moment the wait or report began, the 3-second settling time included; earlier
  >   attention does not.
  >
  > Detail (CONTRACT/notifications-alerts.md:264-267):
  >
  > ### R-Q43TG: When attention counts
  >
  > (no body prose; enforced_by only)

- **Approved / planned new text:**

  > Summary:
  >
  > - R-Q43TG: Attention counts from when the helm first observes the session waiting (the 3-second settling time
  >   included) or receives a blocked report before recording the mark; earlier attention does not.
  >
  > Detail:
  >
  > ### R-Q43TG: When attention counts
  >
  > For a waiting alert, the start is the helm's first Waiting observation of that spell (matching R-5M4P1's
  > observation-based settling clock and R-441ZS); for a blocked alert, it is when the helm receives the agent's report
  > before writing the blocked mark. Accepted gap: user attention that arrives after a remote agent begins waiting but
  > before the helm finishes processing the first listing that observes it does not withdraw the alert if the session
  > stays waiting.

#### 2. `R-8XZ82` in `CONTRACT/notifications-alerts.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary (CONTRACT/notifications-alerts.md:55-56):
  >
  > - R-8XZ82: Every alert waits a grace period (default 10 s, Off sends at once, at most 10 min) and is not sent if the
  >   user attends to that session meanwhile (a directly integrated agent's surface included; evidence in detail).
  >
  > Detail (CONTRACT/notifications-alerts.md:250-255): Every alert, waiting or blocked, waits out the grace period
  > before it is sent. It is not sent if the user shows meanwhile that they are attending to that session: switching to
  > it in an active window; typing into or clicking in its terminal; or pressing a key, clicking or scrolling inside it
  > while it is open in an active window and shows as waiting. For a directly integrated agent, sending a prompt,
  > answering a permission question, cancelling the turn or clearing the conversation counts as typing into its
  > terminal, and a key, click or scroll inside its waiting direct-agent surface counts the same way; changing its mode
  > or a setting such as its model does not.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-8XZ82: Every alert waits a grace period (default 10 s, Off sends at once, at most 10 min) and is not sent if the
  >   user attends to that session meanwhile (a directly integrated agent's surface included; evidence and accepted gaps
  >   in detail).
  >
  > Detail: Every alert, waiting or blocked, waits out the grace period before it is sent. It is not sent if the user
  > shows meanwhile that they are attending to that session: switching to it in an active window once the app shows it
  > as waiting; typing into its terminal or clicking in it when the running program has mouse reporting on; or pressing
  > a key, clicking or scrolling inside it while it is open in an active window and shows as waiting. For a directly
  > integrated agent, sending a prompt, answering a permission question, cancelling the turn or clearing the
  > conversation counts as typing into its terminal, and a key, click or scroll inside its waiting direct-agent surface
  > counts the same way; changing its mode or a setting such as its model does not.
  >
  > Accepted gaps: switching to a session during the brief window after the helm observes a wait or blocked report and
  > before the desktop app receives the updated row sends no switch attention signal and does not withdraw the alert;
  > clicking in a terminal whose program has mouse reporting off counts only through the open-and-waiting pane
  > interaction rule above, not as forwarded terminal input.

#### 3. `R-KAMR0` in `CONTRACT/session-status-row.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary (`CONTRACT/session-status-row.md:120-122`):
  >
  > - R-KAMR0: The blocked mark clears when the user switches to the session or acts in its terminal (a directly
  >   integrated agent's prompt, answer, cancel or conversation clear included), or when the session stops, restarts,
  >   ends, is replaced, deleted or unlisted (details in detail).
  >
  > Detail (`CONTRACT/session-status-row.md:570-583`):
  >
  > ### R-KAMR0: When the blocked mark clears
  >
  > The mark clears:
  >
  > - when the user switches to that session themselves (a click or keyboard press on its row, or a quick switcher pick)
  >   in an active Farhelm window, but not when it opens automatically;
  > - when the user types, pastes, clicks or drags in its terminal; the app's own focus reports, pointer motion with no
  >   button held and wheel scrolling do not count;
  > - when the session stops, restarts, ends, is replaced or deleted, or no longer appears in its host's complete
  >   listing.
  >
  > For a directly integrated agent, sending a prompt, answering a permission question, cancelling the turn or clearing
  > the conversation counts as typing into its terminal; changing its mode or a setting such as its model does not.
  >
  > Why: focus reports, buttonless pointer motion and wheel scrolling can reach a window the user is not using.

- **Approved / planned new text:**

  > Summary (`CONTRACT/session-status-row.md`):
  >
  > - R-KAMR0: The blocked mark clears when the user switches to the session (accepted gap in detail) or sends user
  >   input to its terminal (forwarded clicks and drags only while mouse reporting is on; a directly integrated agent's
  >   prompt, answer, cancel or conversation clear included), or when the session stops, restarts, ends, is replaced,
  >   deleted or unlisted (details in detail).
  >
  > Detail (`CONTRACT/session-status-row.md`):
  >
  > ### R-KAMR0: When the blocked mark clears
  >
  > The mark clears:
  >
  > - when the user switches to that session themselves (a click or keyboard press on its row, or a quick switcher pick)
  >   in an active Farhelm window, but not when it opens automatically;
  > - when the user types or pastes in its terminal, or clicks or drags there while the running program has mouse
  >   reporting enabled (forwarding those mouse events to the program); clicks and drags while mouse reporting is off,
  >   the app's own focus reports, pointer motion with no button held and wheel scrolling do not count;
  > - when the session stops, restarts, ends, is replaced or deleted, or no longer appears in its host's complete
  >   listing.
  >
  > For a directly integrated agent, sending a prompt, answering a permission question, cancelling the turn or clearing
  > the conversation counts as typing into its terminal; changing its mode or a setting such as its model does not.
  >
  > Accepted gap: a switch made while the app's row has not yet received the blocked update from the helm sends no
  > switch signal and does not clear the mark.
  >
  > Why: focus reports, buttonless pointer motion and wheel scrolling can reach a window the user is not using, and the
  > terminal input path only sees mouse events that the terminal forwards to the running program.

#### 4. `R-B7W3Y` in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary (lines 85-86):
  >
  > - R-B7W3Y: The `switch` signal is sent only from the user's own switch, only while the window is active, and only
  >   for a row that reads as waiting; it is best effort on the UI channel's unordered lane.
  >
  > Detail (lines 189-201):
  >
  > ### R-B7W3Y: When the switch signal is sent
  >
  > Beyond R-ZXCRA: The user's own switch is `selection::switch_to`: a row's click or keyboard press, or a quick
  > switcher pick; never an automatic choice, or a launch or Replace opening its new session. The window counts as
  > active when `ticker::is_active` says so. Ordinary switching therefore sends nothing. The signal is an ordinary
  > router command (no typed command API), best effort like the seen mark.
  >
  > Why: A switch to a row that does not read as waiting would withdraw nothing: an alert is held only for a waiting or
  > blocked session, and awareness before an alert's start does not count.
  >
  > enforced_by: test:blocked_tests.rs::the_users_switch_to_a_blocked_session_tells_the_helm,
  > test:blocked_tests.rs::no_attention_from_an_inactive_window_or_an_automatic_choice,
  > test:blocked_tests.rs::a_quick_switcher_pick_of_a_blocked_session_the_sidebar_lacks_tells_the_helm

- **Approved / planned new text:**

  > Summary:
  >
  > - R-B7W3Y: The `switch` signal is sent only from the user's own switch, only while the window is active, and only
  >   for a row that reads as waiting; it is best effort on the UI channel's unordered lane (accepted propagation gap in
  >   detail).
  >
  > Detail:
  >
  > ### R-B7W3Y: When the switch signal is sent
  >
  > Beyond R-ZXCRA: The user's own switch is `selection::switch_to`: a row's click or keyboard press, or a quick
  > switcher pick; never an automatic choice, or a launch or Replace opening its new session. The window counts as
  > active when `ticker::is_active` says so. Ordinary switching therefore sends nothing. The signal is an ordinary
  > router command (no typed command API), best effort like the seen mark.
  >
  > Why: Keeping ordinary switches silent avoids attention traffic on every row click when nothing is waiting or
  > blocked.
  >
  > Accepted gap: If the user switches to a session after the helm has observed a wait or recorded a blocked mark, but
  > before the pushed row update reaches the desktop app, the row does not yet read as waiting locally and no `switch`
  > signal is sent. On the local desktop-to-helm loopback link that propagation window is small, and accepting it avoids
  > sending attention traffic on every ordinary switch; once the row catches up, later terminal input or another switch
  > clears the blocked mark, and pane interaction withdraws a pending ntfy alert.
  >
  > enforced_by: test:blocked_tests.rs::the_users_switch_to_a_blocked_session_tells_the_helm,
  > test:blocked_tests.rs::no_attention_from_an_inactive_window_or_an_automatic_choice,
  > test:blocked_tests.rs::a_quick_switcher_pick_of_a_blocked_session_the_sidebar_lacks_tells_the_helm

#### 5. `R-S6QD9` in `CONTRACT/session-status-row.md` (PR 01)

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (follow-up planning submission).
- **Current text:**

  > Summary: Seen state is one helm-stored activity stamp per session, shared by every client; no client keeps its own
  > copy.
  >
  > Detail: The stamp is the activity recorded the last time some client looked at the session, or nothing at all if no
  > client ever has. The helm keeps it and shares it with every client the same way as the list order and the
  > last-selected session (the session-list part), so a window shows the same colour after a restart or reconnect as
  > before it.

- **Approved / planned new text:**

  > Summary: Seen state is one helm-stored seen record per session (activity stamp plus the helm time it was marked),
  > shared by every client; no client keeps its own copy.
  >
  > Detail: The record holds the activity stamp current when the session was marked seen together with the helm's
  > wall-clock time of that mark, or nothing at all if no client has marked it (or after Mark unread). The helm keeps it
  > and shares it with every client the same way as the list order and the last-selected session (the session-list
  > part), so a window shows the same colour after a restart or reconnect as before it.

#### 6. `R-ZYMSN` in `CONTRACT/session-status-row.md` (PR 01)

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (follow-up planning submission).
- **Current text:**

  > Summary: A session is unseen when its latest activity is newer than the recorded stamp or no stamp exists; otherwise
  > seen.

- **Approved / planned new text:**

  > Summary: A session is unseen when no seen record exists or its latest activity is newer than both its recorded
  > activity stamp and the helm time it was marked seen; otherwise seen (clock-skew gap in detail).
  >
  > Detail: Comparing latest activity against the helm's mark time keeps held supervisor activity that predates a seen
  > mark from turning the session unseen when published later. Accepted gap: on a remote host whose clock differs from
  > the helm's, cross-machine clock skew can briefly keep post-mark activity reading as seen (host clock behind) or let
  > pre-mark held activity still read as unseen (host clock ahead).

#### 7. `R-G6GBH` in `CONTRACT/session-status-row.md` (PR 01)

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (follow-up planning submission; supersedes 2026-11-16
  decision).
- **Current text:**

  > Summary: Opening a session records its activity as seen, and activity advancing while it stays open re-records it,
  > regardless of window focus.

- **Approved / planned new text:**

  > Summary: Opening a session records its activity as seen, activity advancing while it stays open re-records it, and
  > leaving an open seen running session refreshes its seen mark, regardless of window focus.
  >
  > Detail addition: Leaving an open session that was manually marked unread does not refresh it (R-91S3P).

#### 8. `R-PB3GC` in `CONTRACT/session-status-row.md` (PR 01)

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (follow-up planning submission; supersedes 2026-11-16
  decision).
- **Current text:**

  > Detail sentence: Both automatic moments (R-G6GBH) apply to every session, a stale or ended one included.

- **Approved / planned new text:**

  > Detail sentence: Opening and activity-advance marking (R-G6GBH) apply to every session, a stale or ended one
  > included; the on-leave refresh applies only to a currently-seen, unmuted running session.

#### 9. `R-M47XV` in `CONTRACT/session-status-row.md` (PR 01)

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (follow-up planning submission).
- **Current text:**

  > Summary: A failed automatic mark seen, from a session's opening or activity advance, is logged, not surfaced.

- **Approved / planned new text:**

  > Summary: A failed automatic mark seen (on opening, activity advance, or leaving a running session) is logged, not
  > surfaced.

#### 10. `R-E3168` in `crates/farhelm-helm/src/session_list/INTERNALS.md` (PR 01)

- **Approval status:** Module/internal spec co-change for settled PR 01 `helm-wall-clock` decision (no separate
  maintainer rule approval required).
- **Current text:**

  > Summary: The stored seen value is the activity stamp current when a client last had the session open, never a
  > wall-clock time.

- **Approved / planned new text:**

  > Summary & Detail: `session_seen` stores `seen_activity_at` (the host activity stamp) alongside `seen_marked_at`
  > (nullable helm Unix-seconds wall-clock time, `NULL` for rows predating schema 110, advanced monotonically on mark or
  > unmute and deleted with the row on clear), accepting cross-machine clock skew per `R-ZYMSN`. Add a dated entry in
  > `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md`.

#### 11. `R-WYVYZ` in `crates/farhelm-helm/src/session_list/CONTRACT.md` (PR 01)

- **Approval status:** Module/internal spec co-change for settled PR 01 `helm-wall-clock` decision (no separate
  maintainer rule approval required).
- **Current text:**

  > Summary: A seen write bumps the fleet-events revision only when the stored value actually changed.

- **Approved / planned new text:**

  > Summary & Detail: `mark_seen` still advances `seen_marked_at` monotonically when `seen_activity_at` is unchanged,
  > while bumping the fleet-events revision only when `seen_activity_at` changes (or a row is inserted or deleted); when
  > held activity later flushes from the supervisor, that refresh bumps the feed and serves the updated ceiling.

#### 12. `R-5PHKR` in `crates/farhelm-helm/src/session_list/INTERNALS.md` (PR 01)

- **Approval status:** Module/internal spec co-change for settled PR 01 `helm-wall-clock` decision (no separate
  maintainer rule approval required).
- **Current text:**

  > Summary: Ending a mute, by request or timer, advances the seen stamp and releases the mute in one transaction; a
  > timer expiry with no remaining observation releases it without advancing seen (R-XPFWZ).

- **Approved / planned new text:**

  > Summary & Detail: Ending a mute, by request or timer, advances both `seen_activity_at` and `seen_marked_at` (to the
  > helm's current wall clock) and releases the mute in one transaction; a timer expiry with no remaining observation
  > releases it without advancing seen (R-XPFWZ).

#### 13. `(new rule)` in `crates/farhelm-helm/src/session_list/CONTRACT.md` (PR 01, when adding `seen_marked_at` to `SessionRow`)

- **Approval status:** Module/internal spec co-change for settled PR 01 `helm-wall-clock` decision (no separate
  maintainer rule approval required).
- **Current text:**

  > no current rule

- **Approved / planned new text:**

  > Under "What a row carries": Listing and detail rows carry optional `seen_marked_at` (helm Unix seconds, omitted when
  > absent) beside `seen_activity_at`; `SessionRow::seen_activity_at` keeps the host activity stamp.

### Planning spec-compliance findings carried into execution

- R-STXSN (INTERNALS.md): PR 04 and PR 06 update product rules `R-KAMR0` and `R-8XZ82` (both maintainer-approved) beside
  module rule `R-B7W3Y` so product and module rules stay aligned.
- PR 01 (`helm-wall-clock`, settled and approved 2026-12-13): land all 5 approved `CONTRACT/session-status-row.md` edits
  (`R-S6QD9`, `R-ZYMSN`, `R-G6GBH`, `R-PB3GC`, `R-M47XV`) and the 4 module-spec edits (`R-E3168`, `R-WYVYZ`, `R-5PHKR`,
  and `SessionRow.seen_marked_at` in `crates/farhelm-helm/src/session_list/CONTRACT.md`) in PR 01, append dated history
  entries in `spec-lore/HISTORY.md` and `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md`, keep `clear_seen`
  deleting the full row (`R-X848T`), keep on-leave marking restricted to currently-seen unmuted non-retired `Running`
  sessions (`R-91S3P`), and update `crates/farhelm-helm/http-contract/session-list.json` + `http_contract_tests.rs` if
  `seen_marked_at` is serialized on the fixture row.
- PR 02 (trailing-notify-reason-limit-messages-disagree.md): ensure the reworded supervisor refusal in
  validate_agent_verb cites the 500-character notification limit without falsely claiming a raw-byte-rejected reason had
  more than 500 cleaned characters (preserving R-ZZ53A and R-7CNC8).
- PR 05 (trailing-notify-abort-stores-mark-without-wake.md): run notify_blocked's mark-bump-evict-alert sequence on a
  server-owned task after the entry liveness (R-DYWG3) and bare-ID (R-2ZTGW/R-H2AN6) checks while keeping
  AgentVerb::Notify.is_mutating() == false (R-AHEN3, R-QDESX).
- Blast radius (website/src/content/docs/docs/using/session-list.mdx): review lines 61-63 ('type or click in its
  terminal') when narrowing R-8XZ82 in PR 04/PR 06.
- PR 06: Update R-B7W3Y in crates/gui/farhelm-gui/src/session_list/CONTRACT.md (add '(accepted propagation gap in
  detail)' to summary, replace unsound 'would withdraw nothing' rationale with accurate Why and explicit Accepted gap)
  and list this spec edit explicitly in the goal file.
- PR 06: Fix crates/gui/farhelm-gui/src/session_list/selection.rs:33-38 comment — remove unsound 'would have nothing to
  withdraw' rationale, stop claiming pane interaction clears blocked marks (it withdraws ntfy alerts only per R-7MAKJ),
  and fix mis-cited rule ID (R-JGNN8) to (R-Q43TG).
- PR 05: Update stale is_mutating doc comment in crates/farhelm-proto/src/lib.rs:2653-2658 (replaces retired bell-notice
  wording with blocked mark/alert wording citing rule IDs rather than re-specifying helm/notices rules).
- Manifest honesty (unless already fixed by head-of-queue plan spec-manifest-routing): add
  'crates/farhelm-helm/src/notices' and 'crates/farhelm-helm/src/manager' to depends in
  crates/farhelm-helm/src/session_list/CONTRACT.md (`crates/farhelm-proto/CONTRACT.md` and
  `crates/farhelm-proto/src/gui_api/CONTRACT.md` already declare `session-status-row` on main).

### Concern checklist answers

- **R-3BX7G (supervisor wire):** No. Settled PR 01 mechanism (`helm-wall-clock`, adding `seen_marked_at` in `helm.db`)
  keeps seen marking strictly local to the helm with no supervisor wire message, protocol version, or `SessionInfo`
  change. PRs 02–07 also touch no helm-supervisor wire messages.
- **R-6D400 (terminal and agent host wire):** no — None of the 7 PRs changes terminal hosts, agent hosts, client tags,
  hello negotiation, adoption/replay, or stored terminal snapshots/agent checkpoints.
- **R-RDJKN (release site and web):** no — None of the 7 PRs changes what the app or helm fetches from get.farhelm.io or
  farhelm.io, or what the feedback endpoint accepts.
- **R-ZM4W8 (persisted state):** Yes — PR 01 adds a `seen_marked_at` timestamp column to `helm.db` (one schema migration
  step with fresh-schema statements, version stamp, and historical-schema fixtures) to filter held activity flushes that
  predate a seen mark while honoring `R-N0SK6`. Opened `crates/farhelm-helm/src/store/CONTRACT.md` and
  `crates/farhelm-helm/src/store/INTERNALS.md`. PRs 02–07 make no database or persisted-format changes.
- **R-QMPWJ (running sessions):** no — None of the 7 PRs moves or deletes paths reached by running sessions or rejects
  valid payloads from older sessions (PR 03 rejects malformed session IDs that legitimate sessions never hold).
- **R-C5698 (installer and updater layout):** no — None of the 7 PRs touches installer scripts, updater/uninstall
  layout, Mac bundle layout, or release artifacts.
- **Older/newer component visibility (wire message, protocol version, persisted row/file format, field meaning/default,
  snapshot fixtures):** Yes — PR 01 adds a `helm.db` schema migration (`seen_marked_at` column) with matching
  fresh-schema and historical-schema fixtures; no wire message or supervisor protocol change. PRs 02–07 make no wire,
  protocol, schema, or fixture changes.
- **Restart/update survivability (helm, supervisor, desktop app, running sessions after update):** Yes — PR 01 persists
  `seen_marked_at` in `helm.db` so seen-mark ceilings survive helm restarts without affecting supervisors or running
  sessions. PRs 02–07 change nothing that must survive a restart or update (PR 05 fixes an in-flight disconnect race
  within one helm lifetime per `R-S6GA7`).
- **Installer/updater layout, Mac bundle, or release site:** no — Untouched by all 7 PRs.
- **CLI surface agents are taught, or what an agent sees in its terminal:** yes — PR 02 rewords the supervisor's
  byte-cap refusal error for `farhelm agent notify` so it cites the 500-character limit instead of claiming a
  notification may carry 2000 bytes; no command, flag, exit code, or stdout contract changes. Caught by existing path
  routing (`crates/farhelm-supervisor/src/service/handlers.rs` -> `agent-cli-core`).
- **Outbound connection, credential flow, trust decision, or destructive action:** yes — No new outbound connection,
  credential flow, or destructive action is added; PR 03 tightens untrusted-supervisor validation before storing blocked
  marks or posting outbound ntfy alerts, and PR 05 ensures an already-committed blocked mark still completes its ntfy
  enqueue on disconnect. Caught by existing path routing (`agent_requests.rs`, `ntfy.rs`).
- **Per-harness or per-provider branch outside AGENTS.md Code rules:** no — All 7 PRs operate on harness- and
  provider-agnostic session activity, blocked marks, ntfy alerts, and attention routing.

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

## Decisions

### 2026-12-13: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-13 (claim 414158).
>
> ### What a seen mark should record when the session's host is not reachable
>
> **Background.** The blue unseen dot on a session row was turning on for output the user had already seen. A supervisor
> holds a working session's latest activity back for up to a minute and then publishes it dated by when it was sampled.
> So if the user watched the output, marked the session read, or its mute ended in that minute, the late timestamp
> looked newer than the seen mark and the row turned unread. On 2026-12-13 you approved the fix: the helm records its
> own clock time with every seen mark, and a row counts as unseen only when its activity is newer than both the recorded
> activity and that mark time. Your approved wording says the seen record holds "the helm's wall-clock time of that
> mark", and the only accepted gap is clock skew between a remote host and the helm.
>
> **What execution found.** Below, a host is _reachable_ when the helm is connected to it and has fetched its latest
> session list. A host is not reachable during an outage, and also for a moment after it reconnects (just after a laptop
> wakes, say), when the helm is connected but still shows the list from before. In both cases the helm has not seen that
> host's newest activity. A seen mark taken then (opening the session, Mark read, leaving it, or a mute ending) either
> does or does not record the helm's clock time, and both choices break the approved wording somewhere:
>
> - If the mark records the time anyway, activity that happened on the host before the mark but reaches the helm only
>   later reads as seen, although nobody saw it: the screen the user looked at was stale. That is a missed unread dot, a
>   gap your approved wording does not accept.
> - If the mark records no time (it still records the activity it showed, and keeps any earlier mark time), then held
>   activity from before the mark can still turn the row unread once the helm catches up. That is the original bug, but
>   only for marks taken while the host was not reachable, and your approved wording promises it cannot happen.
>
> How often this comes up: only when someone opens, leaves or marks a session, or a mute ends, during a host outage or
> in the seconds after a host reconnects.
>
> The spec-compliance review (the check of the change against the product spec) says either choice changes the wording
> you approved, so it is your call. The fix's first PR is pushed as a draft and currently does the second (option B
> below). The rest of the plan (six more PRs, unrelated to this choice) is not started.
>
> **Options.**
>
> - **A. Always record the mark time.** Add to the accepted gaps that activity from before a mark, which the helm had
>   not yet fetched because the host was not reachable, reads as seen once it arrives. Fails toward a missed unread dot,
>   and not a small one: a session opened or marked during an outage reads as seen for everything its host did before
>   that moment, which can be hours of output. Choosing A means reworking the draft PR and its release note.
> - **B. Record no mark time while the host is not reachable (recommended).** Add to the accepted gaps that a mark taken
>   while the host is not reachable records no new mark time, so activity from before it, held-back activity included,
>   can still turn the session unread once the helm catches up. Fails toward a false unread dot: after an outage, a
>   session you already looked at may show the unseen dot again. The draft PR stays as it is. The release note already
>   carries this caveat for users, and the sentence on the "Read the session list" docs page saying that ending a mute
>   always counts the session as seen up to that moment would get the same caveat.
>
> Proposed wording for B, in the session status row part of the product spec:
>
> - R-S6QD9 (what the seen record holds), detail: "The record holds the activity stamp current when the session was last
>   marked seen together with the helm's wall-clock time of the latest mark taken while the session's host was reachable
>   (connected, with its latest session list fetched), or nothing at all if no client has marked it (or after Mark
>   unread)."
> - R-ZYMSN (when a row counts as unseen), summary ending: "… otherwise seen (clock-skew and unreachable-host gaps in
>   detail)."
> - R-ZYMSN detail, appended: "Accepted gap: a mark taken while the session's host is not reachable (not connected, or
>   connected but its latest session list not yet fetched), whether by opening it, Mark read, leaving it, or a mute
>   ending, records no new mark time, because the helm has not seen that host's newest activity; activity from before
>   such a mark, held-back activity included, can still turn the session unseen once the helm catches up."
>
> For A, the R-ZYMSN detail would instead gain: "Accepted gap: activity from before a mark that the helm had not yet
> fetched (its host not connected, or connected but its latest session list not yet fetched) reads as seen once it
> arrives."
>
> **Recommendation: B.** A missed unread dot hides output the user never looked at, which is the signal the dot exists
> for; a false unread dot after an outage costs one extra glance.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". A later change of mind is a follow-up, not a reason to stop the plan.

Decision: option B, as recommended. A seen mark taken while the session's host is not reachable (not connected, or
connected but its latest session list not yet fetched) records no new mark time; it still records the activity it showed
and keeps any earlier mark time. After an outage, a session the user already looked at may therefore show the unseen dot
again; it never hides output nobody saw.

- Keep the draft first PR as it is.
- Make the spec edits the Blocked question proposes for B: the seen record's detail (R-S6QD9) names the mark time of the
  latest mark taken while the host was reachable, and the unseen rule (R-ZYMSN) names the unreachable-host gap in its
  summary and adds the accepted-gap sentence to its detail.
- Give the "Read the session list" docs page's sentence about a mute ending the same caveat the release note carries.
- Build the rest of the plan as planned, and deliver as usual.
