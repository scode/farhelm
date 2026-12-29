# Goal: Reject incoming chat messages once Stop passes its idle check

## Goal

Execute triage outcome `trailing-guarded-desktop-stop-accept-turn.md` per
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": once Stop passes its liveness and work
check on a live directly integrated agent, block new direct-agent input (except stops confined to the queue) atomically
under the runtime's state lock while keeping the runtime open and the transcript readable, releasing the reservation
before awaiting any error reply if Stop refuses or fails before the reap completes, and keeping input blocked once the
reap completes until the exit is observed.

### Acceptance criteria

1. Replace `DirectAgentHandle::status_for_stop()` outright with
   `begin_stop(&self, may_stop: impl FnOnce(&DirectStatus) -> bool) -> (DirectStatus, Option<StopInputGuard>)` in
   `crates/farhelm-supervisor/src/direct_agent/runtime.rs`. Under a single `self.shared.state.lock()` hold, `begin_stop`
   reads `status = self.status_under_lock(&state)`. If `status.agent_running() == Some(true)` and `may_stop(&status)` is
   `true`:
   - if `state.stopping` is already `true`, leave it `true` and return `(status, None)` (so a later refused or failed
     retry Stop can never clear an earlier Stop's committed reservation);
   - otherwise set `state.stopping = true` and return `(status, Some(StopInputGuard::new(Arc::clone(&self.shared))))`.
   - In all other cases return `(status, None)`.
2. In `DirectAgentHandle::deliver` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, covering both viewer input
   via `viewer_input_with_refusals` and agent-to-agent prompts via `input`):
   - Keep `if seen.is_some_and(|seen| seen != state.install)` and
     `if self.shared.status.borrow().link != Link::Connected` ahead of the `state.stopping` check (preserving silent
     drop of stale-attachment `StopTarget::Queued` and disconnected-link handling per `R-HCKBW`).
   - When `state.stopping` is `true`, exempt inputs where
     `state.core.as_ref().is_some_and(|core| core.ended() || core.is_queue_only_stop(&input))` (using the same
     queue-only predicate already in `Core::on_input`: `StopTarget::Queued { .. }`, and
     `StopTarget::Prompt { prompt_id, if_waiting: None | Some(IfWaiting::TakeBack) }` when `prompt_id` still waits in
     the queue, which sends nothing to the agent per `R-HCKBW` and `R-MG4R6`, and letting `Core::on_input` return its
     normal ended-agent refusal once `Exit` is observed).
   - For all other inputs while `state.stopping` is `true`, return
     `Err("this session is stopping, so this was not sent".to_string())` so the desktop app surfaces the refusal and
     keeps the user's message recoverable.
3. `DirectAgentHandle::attach` and existing viewer attachments remain open and continue serving the transcript while
   `state.stopping` is `true` and after Stop completes (`R-0HQSX`, `R-BYFGV`).
4. In `handle_stop_session` (`crates/farhelm-supervisor/src/service/handlers.rs`), under
   `sup.lifecycle_locks.claim(&session_id)`:
   - Evaluate `let failed_run_err = guard.failed_run.and_then(|run| super::core::check_failed_run(&entry, run).err());`
     **before** calling `direct.begin_stop(...)` (outside `self.shared.state.lock()`, because `check_failed_run` calls
     `DirectAgentHandle::reading()`, which acquires that same lock and would deadlock inside `may_stop`).
   - Route all live direct-agent Stops through `direct.begin_stop(...)` (removing the `if guard.refuse_if_working`
     unlocked branch) with `may_stop` checking
     `!stop_needs_consent(...) && !guard.refuse_if_agent_running && failed_run_err.is_none()`. Keep the
     `status.agent_running() == None` branch returning `unreadable_direct_stop_refusal` ahead of `failed_run_err` so
     refusal precedence is unchanged while guaranteeing neither `refuse_if_agent_running` nor a stale `failed_run`
     refusal ever sets `state.stopping = true` on a live idle or `Waiting` run (preventing false prompt rejection and
     preventing `DirectAgentView::answering` from wedging the ask bar, per `R-SBZ3E`, `R-N40W8`, `R-K1HWE`).
   - Explicitly call `drop(stop_guard)` **before** `reply_error(...).await` on every error/refusal path after
     `begin_stop` (`pinned_child_root`, `kept_identity`, `StopFailure::Unrecorded`, `StopFailure::Sweep`) so
     `state.stopping` clears synchronously before waiting on connection writer backpressure (`R-JGQCF`).
   - On `Ok(())` or `Err(StopFailure::UnrecordedOutcome(_))` (reap already killed the agent), call `stop_guard.commit()`
     so `state.stopping` stays `true` until `Exit` is observed.
5. Update `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-JGQCF`) and
   `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BYFGV`) with the consolidated wording in
   `## Spec compliance` (including `enforced_by:` test names), plus dated entries in
   `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md` and
   `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
6. Add and update tests covering:
   - Runtime unit tests (`crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`):
     - Update `stop_sees_a_turn_before_the_runtime_publishes_it` to call `begin_stop` (confirming an unpublished turn
       returns `None` for the guard and leaves the runtime open).
     - Atomic check-and-reserve refusing when working (leaving input open), reserving when idle and rejecting racing
       viewer and agent prompts while keeping `attach()` and the transcript readable.
     - Releasing on drop guard (simulated refused/failed Stop) so input works again, and staying blocked after
       `commit()` (successful Stop) while keeping `attach()` working.
     - Queue-only stops (`StopTarget::Queued`, plus `StopTarget::Prompt` while waiting with no cancel /
       `IfWaiting::TakeBack`) succeeding without outbound messages while `state.stopping == true` and after `commit()`
       (and stale-attachment `StopTarget::Queued` staying a silent no-op while `stopping` is active).
     - Once `Exit` is observed (`core.ended()`) on a committed runtime, non-queue-only input receiving the ended-agent
       refusal (`"the agent is no longer running"`) rather than `"this session is stopping..."`.
     - A second `begin_stop` after a committed reservation returning `None` so dropping it never clears
       `state.stopping`.
   - Service/handler tests (`crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`):
     - Guarded Stop against a live idle direct agent rejecting a racing prompt during Stop intent/sweep (and leaving it
       recoverable).
     - Failed Stop (before or during sweep) releasing `state.stopping` (before awaiting the error reply) so subsequent
       input succeeds.
     - Stale Stop carrying `failed_run` against a live idle/waiting direct agent never setting `state.stopping` (and
       preserving `unreadable_direct_stop_refusal` precedence over `failed_run` when the host is unreadable).
7. Triage bookkeeping per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": in the same
   PR, move `trailing-guarded-desktop-stop-accept-turn.md` (with its final `Execution:` field recording change ID,
   bookmark, and PR URL) from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, remove
   `review_feedback_queue/trailing-guarded-desktop-stop-accept-turn.md` and its `review_feedback_queue/INDEX.md` entry,
   and add a `releasing/changelog.d/` fragment per `AGENTS.md`, "Changelog fragments".

## Decisions already made

### From `TRIAGE_OUTCOMES.md` (`trailing-guarded-desktop-stop-accept-turn.md`, verbatim)

- **Outcome:** `fix spec+code`
- **Decision:** Maintainer chose "Reject new chat messages once Stop passes its idle check" (`fix spec+code`) on
  2026-12-28. Update `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` R-JGQCF and
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` R-BYFGV.
- **Completion criteria:** Take a scoped input-blocking reservation on `DirectAgentHandle` atomically with the work
  check when Stop commits (keeping the transcript readable, and releasing automatically via drop guard if Stop refuses
  or fails), so racing chat messages are refused and remain recoverable instead of starting a turn that Stop immediately
  kills. Update R-JGQCF / R-BYFGV and add tests for both successful and failed Stops.

### From planning (2026-12-29)

- **Execution mode:** Explicit `no-workhorse` mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — a single fresh-context agent with the general charter on `opus` at `high` effort.
- **Release note:** `No release note needed.` (narrow timing race between clicking Stop on an idle chat session and
  sending a new message at the same moment; covered in the folded full list via its changelog fragment).

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** `TRIAGE_OUTCOMES.md` (`trailing-guarded-desktop-stop-accept-turn.md`),
  `review_feedback_queue/trailing-guarded-desktop-stop-accept-turn.md`, and the 2026-12-29 planning decisions above.
- **Binding repository constraints:**
  - `CONTRACT/destructive-consent.md` — `R-9BG71`, `R-MSEN9`, `R-SBZ3E`, `R-CR7XB`.
  - `CONTRACT/direct-agents.md` — `R-0HQSX` (host and transcript stay open after Stop), `R-ATSYP`, `R-N40W8`, `R-YC4WY`,
    `R-QHC43`.
  - `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` — `R-JGQCF` (Stop guards and atomic input blocking),
    `R-2ABHP`, `R-EY962`, `R-R9KTJ`, `R-EJ80N`.
  - `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` — `R-BYFGV` (Stop and Delete for direct agents), `R-BQ832`
    (Restart's `close_if` serialization), `R-05KGH`.
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` — `R-HCKBW` (stale-attachment silent drop, queue-only stop
    exemption, ended-agent refusal), `R-ZE9PQ`, `R-650Q4`, `R-D4659`, `R-PS4ZX`.
  - `crates/farhelm-proto/src/direct_agent/CONTRACT.md` — `R-MG4R6` (queue-only prompt retraction), `R-6A50T`,
    `R-QEZRK`.
  - `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` — `R-K1HWE` (ask bar must not wedge on refused Stop).
  - `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` — `R-BB0YW`.
  - `INTERNALS.md` — `R-48XTJ`, `R-S6GA7`, `R-CWTPV`, `R-7NVTN`.
- **Planner-proposed implementation choices (reviewed and settled for smallest coherent design):**
  - Keep `SharedState.stopping: bool` separate from `state.closed` (reusing `closed` or turning it into a tri-state enum
    would disconnect viewers, touch ~16 unrelated checks, and couple orthogonal lifecycles).
  - Keep `begin_stop` separate from `close_if` while continuing to share `status_under_lock` (the two have different
    contracts: Restart permanently closes the runtime and wakes the task; Stop keeps the runtime/viewers open and
    returns a scoped drop guard).
  - Replace `status_for_stop()` outright rather than keeping both helpers, and route all live direct-agent Stops through
    `begin_stop` (removing the `if guard.refuse_if_working` unlocked branch in `handle_stop_session`).
  - Keep `StopInputGuard` as a small local drop-guard struct beside existing local guards (`CloseOnDrop`,
    `DeleteInProgress`, `StoppedProcessGuard`), with `commit()` preventing a post-reap/pre-`Exit` race and `begin_stop`
    returning `None` if `state.stopping` is already `true`.

### Existing mechanisms reused and smallest design

Follow the state-lock serialization pattern proven by `DirectAgentHandle::close_if`
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs`), sharing `status_under_lock` without closing the runtime or
detaching viewers:

1. **Runtime (`crates/farhelm-supervisor/src/direct_agent/runtime.rs`):**
   - Add `stopping: bool` (initialized `false`) to `SharedState`.
   - Add `StopInputGuard` holding `Option<Arc<Shared>>`:
     - `Drop` clears `shared.state.lock().unwrap_or_else(PoisonError::into_inner).stopping = false` when `self.shared`
       is `Some`.
     - `commit(mut self)` sets `self.shared = None` without clearing `stopping`.
   - Extract or reuse `Core::is_queue_only_stop(&self, input: &DirectAgentInput) -> bool` matching the exact
     `queue_only` predicate in `Core::on_input`.
   - In `DirectAgentHandle::deliver`, keep `if state.closed`, `if seen.is_some_and(|seen| seen != state.install)`, and
     `if self.shared.status.borrow().link != Link::Connected` ahead of the `state.stopping` check. Then check
     `if state.stopping && !state.core.as_ref().is_some_and(|core| core.ended() || core.is_queue_only_stop(&input))` and
     return `Err("this session is stopping, so this was not sent".to_string())`. Do **not** check `state.stopping` in
     `attach()`.
   - Replace `status_for_stop()` with
     `begin_stop(&self, may_stop: impl FnOnce(&DirectStatus) -> bool) -> (DirectStatus, Option<StopInputGuard>)` taking
     `self.shared.state.lock()` once, returning `(status, None)` if `state.stopping` is already `true`, and otherwise
     setting `state.stopping = true` and returning `(status, Some(StopInputGuard::new(Arc::clone(&self.shared))))` when
     `status.agent_running() == Some(true) && may_stop(&status)`.
   - Cite `R-JGQCF`, `R-BYFGV`, `R-0HQSX`, `R-HCKBW`, and `R-MG4R6` in local doc comments without restating full
     cross-cutting contracts.
2. **Handler (`crates/farhelm-supervisor/src/service/handlers.rs`):**
   - In `handle_stop_session`, under `sup.lifecycle_locks.claim(&session_id)`, compute `failed_run_err` via
     `super::core::check_failed_run(&entry, run)` **before** calling `direct.begin_stop(...)`.
   - Call `direct.begin_stop(...)` with
     `!stop_needs_consent(...) && !guard.refuse_if_agent_running && failed_run_err.is_none()`.
   - Keep `status.agent_running() == None` returning `unreadable_direct_stop_refusal` ahead of returning
     `failed_run_err`.
   - Explicitly `drop(stop_guard)` before `reply_error(...).await` on `pinned_child_root`, `kept_identity`,
     `StopFailure::Unrecorded`, and `StopFailure::Sweep`.
   - On `Ok(())` or `Err(StopFailure::UnrecordedOutcome(_))`, call `stop_guard.commit()`.
3. **Spec edits (explicit steps in this same PR, because this PR changes the behavior of `R-JGQCF` and `R-BYFGV`):**
   - Update `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-JGQCF` summary, detail, and `enforced_by:`)
     and add a dated entry in `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`.
   - Update `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BYFGV` summary, detail, and `enforced_by:`)
     and add a dated entry in `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
4. **Tests and triage bookkeeping:**
   - Add/update tests in `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs` and
     `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs` per Acceptance Criterion 6.
   - Update `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, `review_feedback_queue/`, and `releasing/changelog.d/`
     in the same PR.

No wire protocol change (`PROTOCOL_VERSION` unchanged); no persisted state or checkpoint format change.

### PR slicing

- **1 draft PR:** `plan/idle-chat-stop-reject-message/01-reject-input-during-stop`, per
  `review_feedback_queue/.agents/execute-outcomes.md` (do not split `fix spec+code` across PRs).

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/test-authoring.md`, and the applicable
entries in `.agents/validation.md` (running slow builds/tests on boats or the SSH test worker when the slot's settings
give them, per `plans/.agents/outside-files.md`, "The maintainer's settings"):

- Targeted supervisor unit and service tests via `python3 scripts/record-test-run.py`:
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent::runtime::tests::) | test(service::core::tests::direct_agents::)'`
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter prepared in `docs/test-sleep-check.md`).
- `cargo fmt --all -- --check`, `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`, and
  `cargo clippy -p farhelm --bins -- -D warnings`.
- `python3 -B scripts/spec-for check` and `python3 releasing/check-changelog.py format`.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing agent's
own model and effort with the following charter verbatim:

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

Supply the original request (`TRIAGE_OUTCOMES.md` entry), decisions, outline, current diff, and proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A new parser, installation registry,
recovery protocol, or compatibility layer can signal such a departure, and so can a new mechanism that does the job of
an existing one or a generalization the outline did not plan; these are examples, not a blacklist. A close
reuse-versus-duplication call that planning did not foresee is a routine fork under that boundary when every option
stays within the agreed scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of
the same component also require reassessing its necessity before another repair round. Reuse an existing review or
delegation checkpoint that can answer this question rather than scheduling periodic swarms or reviewing every helper.
Apply the same decision boundary as `## Unattended fallback`. If you use same-model sub-agents, give them bounded units
within the outline; unapproved new mechanisms are outside their task, and if discovered mid-unit, the sub-agent leaves
that part unimplemented and reports the dependency back honestly rather than building it to satisfy completion.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`
(never by a hardcoded path). The checkout is the nearest Git worktree or jj workspace containing the session's working
directory (a `.git` file counts as well as a `.git` directory) — the innermost one, never falling back to an enclosing
checkout. A checkout matches `scode/farhelm` when any of its remotes points at `scode/farhelm`, compared as host, owner,
and repository name (SSH and HTTPS match, with or without `.git`).

Your first action is to confirm that the nearest checkout matches `scode/farhelm`. If it does not, stop before the
resume protocol, write nothing (including the working log), and report the mismatch. Every project file path in this
goal file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after the checkout check, resolve the plan's working log by running
`cargo xtask records path plan/idle-chat-stop-reject-message` (`plans/.agents/outside-files.md`, "Files outside the
repository"): the working log is `log.md` in the directory that command prints. Invoke the `agent-resumeable` skill with
that resolved path.

If `log.md` already exists (or open `plan/idle-chat-stop-reject-message/*` PRs exist), read the entire log and resume
where the previous session left off, cross-checking the log against authoritative VCS and GitHub state per
`plans/.agents/executing.md`, "Executing one plan", step 7 (never inspecting an earlier holder's checkout or scratch
directory; handoff notes live in the record's `notes/`). If `log.md` does not exist and no open PRs exist, this is a
fresh start.

## Execution mode

This goal runs in explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly chosen during planning, if `scode-galaxy-brain` is already active when the run starts, this goal file is
  the maintainer's express instruction to stop it before doing dependent work.
- Same-model sub-agents at your own model and effort are allowed and worth considering when they will finish work sooner
  without costing quality; concurrent writers that might conflict can run in separate worktrees or jj workspaces whose
  results you merge back. You still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the model and effort demanded in `## Review gate` (`opus` at `high` effort), and scope
  reassessment runs at your own model and effort.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from any delegation ban and
  are never routed through galaxy-brain: the resume check, cold reads of a Blocked question or report, the whole-stack
  spec-compliance review (`.agents/spec-compliance-review.md`, `plans/.agents/executing.md`, step 11), and the final
  holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort
  via Antigravity — applies here because the new refusal string is shown to users in the desktop app).
- Launch sub-agents natively when the required model is available as a native sub-agent type, or via
  `scode-harness-shellout` otherwise.

## PR discipline

- Manage the linear PR stack with the `jjstack` skill. Set up the base once per `plans/.agents/executing.md`, "Executing
  one plan", step 6 (`main@origin`, or this plan's own open `plan/idle-chat-stop-reject-message/*` PRs on resume, never
  another plan's PRs). Stay on that base for the rest of the run: do not rebase onto `main@origin` mid-stack or before
  delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use bookmark `plan/idle-chat-stop-reject-message/01-reject-input-during-stop`.
- PRs stay drafts: never mark a PR ready and never merge.
- Restructure an existing PR in place rather than stacking a correction PR on top (including open PRs of this plan from
  an earlier run).
- Commit messages and PR titles/descriptions follow `AGENTS.md`, "Conventional Commits". Include the changelog fragment
  under `releasing/changelog.d/` in the same commit per `AGENTS.md`, "Changelog fragments" (and note any divergence from
  `## Release note` in the fragment's context paragraphs per `plans/.agents/executing.md`, step 8).
- Never edit anything under `plans/` (plan state moves only through `queue`).
- Do not edit user-facing docs pages under `website/src/content/docs/` (except `custom-agent-contract.md` when public
  custom-agent CLI contract changes) or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs
  pages"); leave a brief factual pointer note in `website/docs-notes.d/` only if a subtle gotcha would otherwise be
  missed from the diff and `CONTRACT/`.
- Follow `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", for `TRIAGE_OUTCOMES.md`,
  `TRIAGE_OUTCOMES_ARCHIVE.md`, and `review_feedback_queue/` bookkeeping in the same PR. (There are no `TODO.md` entries
  to remove.)

## Review gate

Before finishing the PR, delegate an independent review of its changes to a single fresh-context agent on **`opus` at
`high` effort** (no skill; not a swarm). Launch it natively when `opus` at `high` effort is available as a native
sub-agent type, or through `scode-harness-shellout` otherwise; do not hardcode a launch command.

Give the reviewer the repo root (filled in at run time), the commit range or bookmark to review, the acceptance criteria
from this file, the full text of `.agents/test-authoring.md` verbatim (because this PR changes tests), a private
findings file in your scratch directory, and this charter verbatim:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every finding before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not** run a
per-PR spec-compliance review; whole-stack spec-compliance review runs once before delivery at step 11.

## Resource watchdog

Right after the resume protocol and before the first delegation or workload launch, start the `scode-build-goal`
resource watchdog to monitor memory and disk for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-idle-chat-stop-reject-message-watchdog.json` in the parent
  directory of the executing checkout (derived at run time per `scode-build-goal`, "Placing the files", never inside the
  `plan/idle-chat-stop-reject-message` record directory).
- **Watched paths (`--path` to `sample`):** the root of the executing checkout, the user's home directory, the system
  temporary directory, the directory holding the status file, the executing session's own scratch directory, and any
  worktree or build directory later created on another filesystem (restart the sampler with it added; a missing path is
  measured at its nearest existing parent).
- **Interval and defaults:** 60 seconds; default alert levels (a filesystem under 5 GiB free — or under a quarter of its
  size for one smaller than 20 GiB — or under 10% free while also under 20 GiB; memory, including any cgroup limit,
  under 10% available while also under 4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run
  `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample` with the same
  arguments, as two separate runs through `skillette-codex-wake-on-exit`, then run `check`. On an observer callback
  (exit 10), acknowledge and arm a fresh observer; after `STALE`, also stop the hung sampler via `wake-on-exit stop`,
  act on any alert in its `stdout.log`, arm a new sampler, and run `check`. A non-interactive `codex exec` session uses
  the fallback below.
- **Verification:** Before starting the real monitors in each session, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing the sampler's `pid`
  from its status file reports an exit, and `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals of the missed sample. Stop the throwaway runs afterwards.
- **Acting on it:** An `ALERT` or `WORSE` line, or `check` reporting a shortage, stops new launches until you free space
  or memory you own (removing gated worktrees/caches, waiting for or killing a runaway delegate) and `check` passes
  again; if nothing you own can free enough, log a blocker and keep launches paused. A `STALE` or `ERROR` line, monitor
  exit, or failed `check` on heartbeat/readability pauses launches until monitoring is restored and `check` passes (stop
  any hung sampler first so two never write one status file; repeated immediate death or persistent unreadable source is
  logged as a blocker). Run `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback:** If the harness has neither notification mechanism or verification fails, log that, run `watchdog sample`
  as a plain background process, and rely on `check` before launches and at boundaries (never poll on a timer or
  lengthen the interval). Without `deno`, launches pause until `deno` is available.
- **Lifecycle:** Record monitor handles, status/watched paths, and delivery mechanism in `log.md`, and carry watchdog
  state in handoff notes. If the status file's heartbeat is already fresh at session start, stop the earlier session's
  monitors (by recorded handle or status-file `pid`) before starting yours, ignore callbacks from runs you did not arm,
  run `check` before the first launch, and stop your owned monitors when the goal is done.

## Decision logging

Log major design decisions in the `plan/idle-chat-stop-reject-message` record's `log.md` as they happen, with a
scannable `DECISION` label and the alternatives considered, so the maintainer can inspect and revisit them later.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct question, no harness question
prompt, no confirmation request, and no menu of optional next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Every fork goes one of two ways:

- **Routine implementation forks within agreed scope:** choose the option that best fits this goal, `## Decisions`, and
  the specs; log consequential choices as `DECISION` with alternatives considered; and continue. Remove unnecessary
  planner-invented machinery when the requested behavior and repository constraints still hold.
- **Blocking decisions:** any material scope expansion, weakened guarantee, omitted required behavior, or any unlisted
  rule change that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a
  block per `plans/.agents/executing.md`, "Executing one plan", step 10 (push consistent work, write and cold-read the
  Blocked question per `plans/.agents/maintainer-writing.md`, run `queue block`, and close). Things to know and optional
  follow-ups go in the delivery report as statements, never as questions or blocks.

## Done criterion

The goal is achieved when the draft PR (`plan/idle-chat-stop-reject-message/01-reject-input-during-stop`) exists on
GitHub as an open draft PR (not marked ready and not merged), passes its `opus` `high` review gate and required checks,
satisfies all acceptance criteria, and satisfies the latest `## Decisions` entry if any. Running step 11's whole-stack
spec-compliance review and final holistic user-facing text review (for the user-visible refusal string) and delivering
the report are the executor's closing steps per `plans/.agents/executing.md`, "Executing one plan", step 11, not part of
the goal.

## Spec compliance

### Planning routing commands

- **Paths (3 shards; pass `--shard 1`, `--shard 2`, `--shard 3`):**
  `python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/handlers.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs crates/farhelm-supervisor/src/service/sweep/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`
- **Product parts (1 shard each, all routed by the paths command):**
  - `python3 -B scripts/spec-for --part sessions-lifecycle`
  - `python3 -B scripts/spec-for --part destructive-consent`
  - `python3 -B scripts/spec-for --part direct-agents`
- **Structural check:**
  `python3 -B scripts/spec-for check --warnings crates/farhelm-supervisor/src/service/handlers.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs crates/farhelm-supervisor/src/service/sweep/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/INTERNALS.md --list-open-questions`
  (0 errors, 1 pre-existing benign warning on untouched live rule `R-FYA95` in `sweep/CONTRACT.md`, 0 open questions).

### Must honor

- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-HCKBW`, and
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `R-MG4R6`: Stale-attachment `StopTarget::Queued` stays a silent
  no-op; stops confined to the queue (`StopTarget::Queued` and waiting `StopTarget::Prompt` without cancellation) remain
  accepted during Stop and after commit; runtime refusals use existing refusal framing (`PromptRefused`,
  `QuestionResponseRefused`, `ClearRefused`, `Notice { kind: InputRefused }`) and reach only the sending viewer; once
  `Exit` is observed (`core.ended()`), ended-agent refusal wording applies.
- `CONTRACT/destructive-consent.md`, `R-MSEN9`, `R-9BG71`, `R-SBZ3E`, `R-CR7XB`: Stop authorizes only what was shown and
  enforces work, tab, ended-agent, and failed-run preconditions at the moment it acts; a consent refusal leaves the live
  agent, its tabs, and its ability to take input untouched (no false `state.stopping` window on a `failed_run` refusal);
  Skip session confirmations keeps its allowance for work begun before Stop acts.
- `CONTRACT/direct-agents.md`, `R-ATSYP`, `R-0HQSX`, `R-N40W8`, `R-YC4WY`, `R-QHC43`: Refused prompts return immediately
  and remain recoverable; the agent host and viewer attachments stay open during and after Stop so the final transcript
  remains viewable and drafts remain copyable; pending permission requests stay answerable (not wedged by a refused
  Stop); refused forms unlock with the reason and refused `/clear` keeps the draft.
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, `R-A70GF`, `R-F20D9`, and `INTERNALS.md`, `R-K1HWE`: Refused
  prompts settle cleanly by ID without resending and without splitting arriving replies/thoughts; ask bar buttons are
  not permanently wedged by a refused Stop.
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, `R-05KGH`, `R-BQ832`, and `CONTRACT.md`, `R-ZE9PQ`,
  `R-650Q4`, `R-D4659`, `R-N0Z5E`: `attach()` and viewer streams stay open; write-ahead delivery and Restart's
  `close_if` handoff exclusion stay intact; agent-relayed prompts (`service/core/CONTRACT.md`, `R-5AZYG`) are refused
  while committed before `Exit` arrives and succeed again if Stop refuses or fails before the reap completes;
  `state.stopping` does not alter `DirectStatus`, `agent_ended`, or Stop's annotated exit classification
  (`service/status/CONTRACT.md`, `R-CF6Z6`; `CONTRACT/session-status-row.md`, `R-ZKTPS`, `R-20VZQ`).
- `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, `R-2ABHP`, `R-EY962`, `R-R9KTJ`, `R-EJ80N`, and
  `INTERNALS.md`, `R-E1ZBH`: Stop holds its mutation and lifecycle claim through the agent reap and every tab close;
  unconfirmed-launch refusal, protocol 128 gating of `refuse_if_working`, tab closing/notices, and scope-probe backoff
  stay unchanged.
- `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, `R-BB0YW`: Restart's `close_if` serialization
  and fresh-runtime lifecycle stay unchanged.
- `CONTRACT/sessions-lifecycle.md`, `R-B6ZV0`, `R-94YRK`, `R-Y0HXW`: Stop ends the agent's process tree and then closes
  terminal tabs while keeping the session and main view; unconfirmed terminal-less launches refuse before reserving.
- `CONTRACT/host-operation-waits.md`, `R-N7GHQ`, `R-R9RPJ`, `R-NX4XQ`, `R-T7TZV`: Direct-agent input, attach, and status
  never wait on Stop's durable I/O or process-tree sweep grace period (`shared.state.lock()` is held only for bounded
  in-memory checks).
- `crates/farhelm-proto/CONTRACT.md`, `R-399SH`, `R-1RGP7`, `R-GHG95`, `R-BHMV9`, `R-62WE3`,
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `R-6A50T`, `R-QEZRK`, and
  `crates/farhelm-proto/src/gui_api/CONTRACT.md`, `R-RTG00`: Wire messages, defaults, refusal backlog, prompt-ID naming,
  and grouped Stop and suspend shapes stay backward compatible with no protocol bump.
- `crates/farhelm-helm/src/sessions/CONTRACT.md`, `R-B2QVC`, `crates/farhelm-helm/src/environment/CONTRACT.md`,
  `R-G5ZC9`, `CONTRACT/agent-cli-core.md`, `R-1K60C`, `CONTRACT/agent-integration.md`, `R-4MQ7F`,
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `R-5939G`, and `crates/agent-host/CONTRACT.md`, `R-W8GJX`,
  `R-QKWRB`, `R-2EFTN`: HTTP guard forwarding, Stop and suspend ordering, agent Stop approval cards, desktop guard
  derivation, and agent-host preservation stay intact; refused input never reaches the agent host.
- `INTERNALS.md`, `R-48XTJ`, `R-S6GA7`, `R-CWTPV`, `R-7NVTN`, `CONTRACT/global.md`, `R-0GZCQ`, `R-KJ5VF`, and
  `crates/INTERNALS.md`, `R-8F135`, `R-WKWRY`: Uniform across all direct-agent harnesses in `DirectAgentHandle`;
  supervisor-owned task execution; strictly in-process guard; concrete refusal message; crate layering and clean clippy.

### Must change

Both edits below are explicit steps in PR 1 (and were confirmed by the maintainer's 2026-12-28 triage decision in
`TRIAGE_OUTCOMES.md`, `trailing-guarded-desktop-stop-accept-turn.md`; neither requires additional maintainer
confirmation).

#### 1. `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` — `R-JGQCF` (confirmed by 2026-12-28 triage decision)

- **Current summary:**
  > Before recording intent or signalling, Stop checks every requested guard (verified no-tabs, authoritative exit for
  > ended-agent including direct Error with `agent_ended`, same failed run for non-ended direct Error, and the
  > independent check for a working agent when requested). Uncertainty about even a hidden tab refuses (detail). A
  > matched failed run still requires Delete's guarded host checks under the request's tab coverage (R-FECXS, R-JTD92).
  > Only the app's single-session override can bypass a failed run the supervisor cannot identify (R-9BG71).
- **Planned new summary:**
  > Before recording intent or signalling, Stop checks every requested guard (verified no-tabs, authoritative exit for
  > ended-agent including direct Error with `agent_ended`, same failed run for non-ended direct Error, and the
  > independent check for a working agent when requested) and, for a live directly integrated agent, blocks new input
  > (except stops confined to the queue, R-HCKBW) atomically with its liveness and work check (releasing it if Stop
  > refuses or fails before the reap completes, and keeping it once reaped until the exit is observed). Uncertainty
  > about even a hidden tab refuses (detail). A matched failed run still requires Delete's guarded host checks under the
  > request's tab coverage (R-FECXS, R-JTD92). Only the app's single-session override can bypass a failed run the
  > supervisor cannot identify (R-9BG71).
- **Current detail (first paragraph excerpt):**
  > `refuse_if_working` independently refuses to stop a live agent reporting work under Restart's rule (R-ZHVGQ). Use
  > the supervisor's current reading, including work in the background while a directly integrated agent waits for an
  > answer. Read that agent's foreground and background activity together from its core while there is one. A refusal
  > leaves the agent and all its tabs alone. All three flags default to false on the wire and are omitted when false.
- **Planned new detail (first paragraph excerpt):**
  > `refuse_if_working` independently refuses to stop a live agent reporting work under Restart's rule (R-ZHVGQ). Use
  > the supervisor's current reading, including work in the background while a directly integrated agent waits for an
  > answer. Read that agent's foreground and background activity together from its core while there is one, and when
  > Stop proceeds against a live directly integrated agent, block new input on that runtime (except stops confined to
  > the queue, R-HCKBW) in the same hold of the lock its input takes
  > (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BYFGV) so a racing prompt is refused rather than
  > starting work that Stop then ends; release the block if Stop refuses or fails before the reap completes (including a
  > failed intent write or unconfirmed sweep), and keep it once the reap completes until the exit is observed. A refusal
  > leaves the agent and all its tabs alone. All three flags default to false on the wire and are omitted when false.
- Also add the new test names to `R-JGQCF`'s `enforced_by:` and add a dated entry in
  `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md` citing `R-JGQCF` and the 2026-12-28 triage
  decision.

#### 2. `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` — `R-BYFGV` (confirmed by 2026-12-28 triage decision)

- **Current summary:**
  > Stop sweeps the pinned child tree and keeps the host for the final transcript; Delete preflights all recorded runs
  > without displacing the active runtime, sweeps every verified child tree, and ends the runtime and verified hosts
  > over kept connections, else by verified signal (an unanswering recorded host only on unconditional Delete; detail).
- **Planned new summary:**
  > Stop blocks new input (except stops confined to the queue, R-HCKBW) atomically with its liveness and work check
  > (releasing if Stop refuses or fails before the reap completes, and keeping it once reaped until the exit is
  > observed), sweeps the pinned child tree and keeps the runtime and host open for the final transcript; Delete
  > preflights all recorded runs without displacing the active runtime, sweeps every verified child tree, and ends the
  > runtime and verified hosts over kept connections, else by verified signal (an unanswering recorded host only on
  > unconditional Delete; detail).
- **Current detail (first paragraph):**
  > Stop takes the same durable path as a terminal agent's: the stop intent, the sweep of the agent's scope and marked
  > processes with its grace, then the outcome (R-W1MDY). The host stays, holding the transcript (R-0HQSX).
- **Planned new detail (first paragraph):**
  > Stop takes the same durable path as a terminal agent's: the stop intent, the sweep of the agent's scope and marked
  > processes with its grace, then the outcome (R-W1MDY). When Stop proceeds against a live agent, it reserves the
  > runtime against new viewer and agent-relayed input (except stops confined to the queue, `CONTRACT.md`, R-HCKBW) in
  > the same hold of the state lock that reads liveness and work (R-JGQCF), while leaving attachments and the transcript
  > open (R-0HQSX); the reservation is released if Stop refuses or fails before the reap completes (including a failed
  > intent write or unconfirmed sweep), and kept once the reap completes so no late input slips in before the exit is
  > observed (a later failed retry never clears an already-committed reservation). The host stays, holding the
  > transcript (R-0HQSX).
- Also add the new test names to `R-BYFGV`'s `enforced_by:` and add a dated entry in
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` citing `R-BYFGV` and the 2026-12-28 triage decision.

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:**
  - `R-3BX7G` (supervisor wire): No — existing refusal variants and `ErrorKind::Conflict` carry the refusal with no wire
    change.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No — `stopping` is strictly in-memory on `SharedState`.
  - `R-QMPWJ` (running sessions): No — running agent hosts, checkpoints, and transcript viewing stay intact.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  1. Older/newer component wire/persisted format/default/snapshot fixture: No.
  2. Surviving restart of helm, supervisor, or desktop app / running session across update: No — strictly in-memory
     runtime guard during an active supervisor Stop; durable stop intent and crash recovery are unchanged.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes** — closes a destructive-consent
     race in Stop on live directly integrated agents. Contracts opened: `CONTRACT/destructive-consent.md` (`R-9BG71`,
     `R-SBZ3E`), `CONTRACT/direct-agents.md` (`R-0HQSX`, `R-N40W8`), `crates/farhelm-proto/CONTRACT.md` (`R-399SH`),
     `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`, `R-6A50T`, `R-QEZRK`),
     `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-JGQCF`),
     `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BYFGV`),
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-HCKBW`, `R-ACCKR`, `R-ZE9PQ`, `R-D4659`),
     `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (`R-BB0YW`),
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-K1HWE`), and
     `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-5939G`, routed via `--part destructive-consent` and
     `--part sessions-lifecycle`).
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Not applicable — no UI layout or
  dialog change; supervisor-side `StopSession` admission and `DirectAgentHandle` only.

### Execution-time review and repeat rule

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11, and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up edits. Any rule change
not listed above that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a
block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.

## Decisions

### 2026-12-29: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-29 (claim 9be5bf).
>
> ### Should Farhelm identify a refused permission answer so you can try again after Stop fails?
>
> I recommend extending the chat protocol to do this. The draft closes the race where a message could start a turn just
> as Stop killed the agent. Review found a related problem when the agent is waiting for permission.
>
> If you click Allow or Reject while someone is stopping the session, Farhelm refuses the answer. If Stop then fails
> before killing the agent, for example because it cannot save the stop request, the agent still needs an answer. The
> desktop keeps the buttons disabled until you reconnect. The transcript stays readable.
>
> The desktop cannot tell whether a refusal was for that answer, a setting change or a turn cancellation. Enabling the
> buttons after any refusal could let you answer twice while the first answer is still in flight. Forcing a reconnect
> would interrupt the open chat.
>
> - **Recommended** — Allow this plan to change the protocol, supervisor and desktop together. Identify the refused
>   permission answer, show the reason and allow a fresh choice only for the matching outstanding answer. Keep the
>   normal safeguards against accidental clicks and repeated keys. Never resend automatically. This changes the plan’s
>   requirement to use existing messages. The components need matching protocol versions, using the normal version bump
>   rules.
> - **Keep the current protocol** — Accept that in this race the user has to reconnect to answer the still-open request.
>   This keeps the change within the supervisor but weakens the requirement that a failed Stop leave the request
>   answerable.
>
> ### Rule changes for the recommendation
>
> The chat protocol currently says “Any other refused input that is neither a prompt nor a question response has no ID
> to name. Its viewer gets a notice of the kind `InputRefused`, which is live only as well.” (R-MG4R6). The supervisor
> likewise specifies “and is an `InputRefused` notice otherwise” (R-HCKBW).
>
> Proposed exception for both rules — “A refused permission answer goes only to the viewer that sent it, naming the
> permission request and the individual answer attempt. It is live only and does not resolve the request.” Exclude that
> refusal from snapshots alongside other live refusals (R-6A50T). Keep all other refusal handling unchanged.

The maintainer's answer:

Answered by the landing monitor on the maintainer's behalf, under the standing delegation for blocked plans. This was
not put to the product council, because the maintainer has already ruled on the same symptom.

**Keep the current protocol. Do not add a named refusal for permission answers.** The user has to click Allow or Reject
while a Stop is running, and that Stop then has to fail before it ends the agent. In that case the buttons stay disabled
although the agent still waits.

On 2026-12-24 the maintainer dropped a finding with the same effect (`refused-permission-answer-locks-ask-bar.md` in the
triage archive, "Drop them all"). There an answer was refused because the agent was too backed up to take it, and the
buttons stayed disabled in the same way. It was judged rare and recoverable, with nothing lost. This case is rarer
still, since it also needs a failed Stop, and the user had just asked for the session to stop. They can click Stop
again, or stop the turn with Escape from the message box. They can also answer once the chat has reconnected.

- Keep refusing permission answers while Stop is running, so an Allow cannot start work that the same Stop kills.
- The plan's requirement that a failed Stop leaves things usable holds for messages and for new input. It does not
  promise that an answer refused during the Stop can be given again without reconnecting. This replaces anything in the
  plan that says otherwise, including the reason given for not wedging the permission buttons. A Stop that is refused
  before it reserves input must still never block an answer.
- Record this as an accepted gap in one sentence in the detail of R-BYFGV. Leave R-MG4R6, R-HCKBW and R-6A50T unchanged.
- Do not enable the buttons on a refusal that does not say what it refused, and do not resend an answer.

The tradeoff is a rare dead end that takes another step to get out of, in return for no protocol change, no forced host
updates and no new state in the desktop app.

In the report, under "things you should know" or "open questions and possible follow-ups", describe this block and the
choice, so the maintainer can revisit it.
