# Goal: Preserve permanent status-loss mark across late rename replies

## Goal

Execute triage outcome `rename-reverts-status-loss.md` per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute
triage outcomes": keep `unknown_authoritative` set when a delayed same-connection mutation reply carrying provisional
`Unknown` (such as a Rename reply sampled before permanent status loss) merges into a cached row that already recorded
authoritative `Unknown`, in both the durable (`helm.db`) and in-memory (identity-less) helm session caches, while
keeping whole-host `ListSessions` refreshes clearing `unknown_authoritative` after a fresh supervisor restart per
`R-A2A3P`.

### Acceptance criteria

1. When `merge_cached_session` (`crates/farhelm-helm/src/session_cache.rs`) merges a single-session mutation reply whose
   status is provisional `Unknown` (`incoming.has_provisional_unknown_status()`) over a cached row that has
   authoritative `Unknown` (`previous.status == SessionStatus::Unknown && previous.unknown_authoritative`), the merged
   row preserves `unknown_authoritative = true`. Both durable (`HelmStore::remember_session`) and in-memory
   (`HostManager::record_row`) cache writers delegate to `merge_cached_session` and share this behavior automatically.
2. `retain_provisional_status` (called directly by whole-host `ListSessions` refreshes
   `HelmStore::replace_host_sessions` and `HostManager::retain_unknown_list_status`) does **not** copy
   `unknown_authoritative`, so a fresh supervisor restart sending a provisional `Unknown` listing still clears
   `unknown_authoritative` to `false` per `CONTRACT/session-status-row.md` `R-A2A3P` (and an identity-less host still
   clears its in-memory list on disconnect per `R-61YQM`).
3. A definite status reply or an authoritative `Unknown` reply still replaces the previous status and flags as before,
   and `title` still comes from the fresh rename reply (`R-XRY0V`).
4. Update the stale doc comment on `merge_cached_session` in `crates/farhelm-helm/src/session_cache.rs`, citing
   `R-PR742`, `R-DGZFS`, and `R-A2A3P` and stating only the local merge consequence without restating cross-cutting
   contracts.
5. Update `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-PR742`) and companion rule
   `crates/farhelm-helm/src/session_list/INTERNALS.md` (`R-DGZFS`) with the consolidated wording in `## Spec compliance`
   (including `enforced_by:` test names), plus a dated entry in
   `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md`.
6. Add unit and integration tests covering:
   - `crates/farhelm-helm/src/session_cache.rs`: `merge_cached_session` preserving `unknown_authoritative` on
     provisional `Unknown` over authoritative `Unknown`, while `retain_provisional_status` clears it (and definite
     status / authoritative `Unknown` replies still replace previous status and flags).
   - `crates/farhelm-helm/src/store.rs` (durable cache): `remember_session` with a provisional `Unknown` reply
     preserving cached `unknown_authoritative: true` (while updating `title`), followed by `replace_host_sessions`
     (fresh supervisor restart listing provisional `Unknown`) clearing `unknown_authoritative` to `false`.
   - `crates/farhelm-helm/src/manager.rs` (in-memory identity-less cache): `remember_session` with a provisional
     `Unknown` reply preserving cached `unknown_authoritative: true` (while updating `title`), a same-connection
     provisional `Unknown` listing (`retain_unknown_list_status`) clearing `unknown_authoritative` to `false`, and
     disconnect + reconnect (supervisor restart) clearing the in-memory row so a provisional `Unknown` listing starts
     with `unknown_authoritative: false`.
7. Triage bookkeeping per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": in the same
   PR, move `rename-reverts-status-loss.md` (with its final `Execution:` field recording change ID, bookmark, and PR
   URL) from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, remove
   `review_feedback_queue/rename-reverts-status-loss.md` and its `review_feedback_queue/INDEX.md` entry, and add a
   `releasing/changelog.d/` fragment per `AGENTS.md`, "Changelog fragments".

## Decisions already made

### From `TRIAGE_OUTCOMES.md` (`rename-reverts-status-loss.md`, verbatim)

- **Outcome:** `fix spec+code`
- **Decision:** Maintainer chose "Preserve the permanent status-loss mark across late rename replies" (`fix spec+code`)
  on 2026-12-28. Keep the fix small and simple; update `crates/farhelm-helm/src/session_list/CONTRACT.md` R-PR742.
- **Completion criteria:** Preserve `unknown_authoritative` when merging same-connection provisional-`Unknown` mutation
  replies in both durable and in-memory helm session caches (or avoid overwriting status on title-only rename updates),
  while still clearing it on a fresh supervisor restart per R-A2A3P. Update R-PR742 and add tests covering both cache
  paths and supervisor restart.

### From planning (2026-12-29)

- **Execution mode:** Explicit `no-workhorse` mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — a single fresh-context agent with the general charter on `opus` at `high` effort.
- **Release note:** `No release note needed.` (narrow timing race requiring a rename reply delayed past permanent status
  loss while "Skip session confirmations" is enabled; covered in the folded full list via its changelog fragment).

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** `TRIAGE_OUTCOMES.md` (`rename-reverts-status-loss.md`),
  `review_feedback_queue/rename-reverts-status-loss.md`, and the 2026-12-29 planning decisions above.
- **Binding repository constraints:**
  - `crates/farhelm-helm/src/session_list/CONTRACT.md` — `R-PR742` (prior status retention on provisional `unknown`).
  - `crates/farhelm-helm/src/session_list/INTERNALS.md` — `R-DGZFS` (mutation-reply provisional `unknown` merge rule),
    `R-2WM17`, `R-TA3J8`, `R-500CV`, `R-F7V95`, `R-61YQM`, `R-KN8H1`, `R-W8FW7`.
  - `CONTRACT/session-status-row.md` — `R-A2A3P` (lost status requires Delete/Replace confirmation; supervisor restart
    clears permanent refusal until the new supervisor refuses again), `R-2FVZK`.
  - `CONTRACT/destructive-consent.md` — `R-CR7XB` (Skip session confirmations still asks on lost status), `R-BTHWQ`,
    `R-MSEN9`, `R-9BG71`, `R-2SRFP`.
  - `crates/farhelm-helm/src/sessions/CONTRACT.md` — `R-86HKJ` (rename and restart store the fresh `SessionInfo`).
  - `crates/farhelm-proto/CONTRACT.md` — `R-8F034` (`SessionInfo.unknown_authoritative`).
  - `CONTRACT/sessions-lifecycle.md` — `R-XRY0V`.
- **Planner-proposed implementation choices (reviewed and settled for smallest coherent design):**
  - Implement the preservation in `session_cache::merge_cached_session` while leaving `retain_provisional_status`
    unchanged — rather than switching `do_rename_session` to `edit_session` (which would conflict with `R-86HKJ`, drop
    non-title updates from rename replies, leave other same-connection provisional-`Unknown` mutation replies
    unprotected, and bypass updating `R-PR742`), and rather than adding a boolean flag parameter to
    `retain_provisional_status` (which would blur whole-list refresh retention and single-session mutation
    reconciliation).
  - Update companion rule `R-DGZFS` in `crates/farhelm-helm/src/session_list/INTERNALS.md` alongside `R-PR742` so
    `INTERNALS.md` stays consistent with `CONTRACT.md`.

### Existing mechanisms reused and smallest design

Both helm cache writers already share a two-layer split in `crates/farhelm-helm/src/session_cache.rs`:
`retain_provisional_status(previous, incoming)` is called directly only by whole-host `ListSessions` refreshes
(`store.rs::replace_host_sessions` and `manager.rs::retain_unknown_list_status` via `CachedRow::retain_status`), while
`merge_cached_session(previous, incoming)` is called only by single-session mutation writes
(`store.rs::remember_session` and `manager.rs::record_row`, both gated by `SessionClaim` on the active connection).

1. **Production edit in `crates/farhelm-helm/src/session_cache.rs`:**
   - In `merge_cached_session(previous: &SessionInfo, incoming: &mut SessionInfo)`:
     - Record `let provisional = incoming.has_provisional_unknown_status();` before calling
       `retain_provisional_status(previous, incoming);`.
     - If `provisional && previous.status == SessionStatus::Unknown && previous.unknown_authoritative`, set
       `incoming.unknown_authoritative = true;`.
     - Keep monotonic `last_activity_at` and `last_work_started_at` merging unchanged.
   - Leave `retain_provisional_status` unchanged so whole-host listings still clear `unknown_authoritative` on
     supervisor restart (`R-A2A3P`) while still preserving cached definite status and flags (`R-2FVZK`).
   - Update the stale docstring on `merge_cached_session`, citing `R-PR742`, `R-DGZFS`, and `R-A2A3P`.
   - Note: `HostManager::record_row` still checks `has_provisional_unknown_status()` on the unmodified incoming reply
     and wakes `refresh_now` after the seed epoch bump (`R-2WM17`), so even a provisional `Unknown` Restart reply over
     an authoritative `Unknown` row converges in one `ListSessions` round trip while staying strictly conservative in
     between.
2. **Spec edits (explicit steps in this same PR, because this PR changes the behavior of `R-PR742` and `R-DGZFS`):**
   - Update `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-PR742` summary, first detail paragraph, and
     `enforced_by:`).
   - Update `crates/farhelm-helm/src/session_list/INTERNALS.md` (`R-DGZFS` summary, detail middle sentences, and
     `enforced_by:`).
   - Add a dated entry in `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md` citing `R-PR742`, `R-DGZFS`, and
     the 2026-12-28 triage decision.
3. **Tests and triage bookkeeping:**
   - Add unit/integration tests in `crates/farhelm-helm/src/session_cache.rs`, `crates/farhelm-helm/src/store.rs`, and
     `crates/farhelm-helm/src/manager.rs` per Acceptance Criterion 6.
   - Update `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, `review_feedback_queue/`, and `releasing/changelog.d/`
     in the same PR.

No wire protocol change, no SQLite schema/column/default change, and no UI changes.

### PR slicing

- **1 draft PR:** `plan/rename-preserves-status-loss/01-preserve-unknown-authoritative-on-mutation-merge`, per
  `review_feedback_queue/.agents/execute-outcomes.md` (do not split `fix spec+code` across PRs).

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/test-authoring.md`, and the applicable
entries in `.agents/validation.md` (running slow builds/tests on boats or the SSH test worker when the slot's settings
give them, per `plans/.agents/outside-files.md`, "The maintainer's settings"):

- Targeted helm tests via `python3 scripts/record-test-run.py`:
  `cargo nextest run -p farhelm-helm --lib -E 'test(session_cache::) | test(an_authoritative_unknown) | test(provisional_refresh) | test(an_identity_less_refresh) | test(an_in_memory_reply)'`
  (plus the new test names in `store.rs` and `manager.rs`).
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter prepared in `docs/test-sleep-check.md`).
- `cargo fmt --all -- --check` and `cargo clippy -p farhelm-helm --all-targets -- -D warnings`.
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
`cargo xtask records path plan/rename-preserves-status-loss` (`plans/.agents/outside-files.md`, "Files outside the
repository"): the working log is `log.md` in the directory that command prints. Invoke the `agent-resumeable` skill with
that resolved path.

If `log.md` already exists (or open `plan/rename-preserves-status-loss/*` PRs exist), read the entire log and resume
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
  via Antigravity when user-visible in-app wording changes; skipped here if no user-facing wording changes).
- Launch sub-agents natively when the required model is available as a native sub-agent type, or via
  `scode-harness-shellout` otherwise.

## PR discipline

- Manage the linear PR stack with the `jjstack` skill. Set up the base once per `plans/.agents/executing.md`, "Executing
  one plan", step 6 (`main@origin`, or this plan's own open `plan/rename-preserves-status-loss/*` PRs on resume, never
  another plan's PRs). Stay on that base for the rest of the run: do not rebase onto `main@origin` mid-stack or before
  delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use bookmark `plan/rename-preserves-status-loss/01-preserve-unknown-authoritative-on-mutation-merge`.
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
  at run time. Place the status file at `farhelm-plan-rename-preserves-status-loss-watchdog.json` in the parent
  directory of the executing checkout (derived at run time per `scode-build-goal`, "Placing the files", never inside the
  `plan/rename-preserves-status-loss` record directory).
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

Log major design decisions in the `plan/rename-preserves-status-loss` record's `log.md` as they happen, with a scannable
`DECISION` label and the alternatives considered, so the maintainer can inspect and revisit them later.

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

The goal is achieved when the draft PR
(`plan/rename-preserves-status-loss/01-preserve-unknown-authoritative-on-mutation-merge`) exists on GitHub as an open
draft PR (not marked ready and not merged), passes its `opus` `high` review gate and required checks, satisfies all
acceptance criteria, and satisfies the latest `## Decisions` entry if any. Running step 11's whole-stack spec-compliance
review (and user-facing text review if any user-visible wording changed) and delivering the report are the executor's
closing steps per `plans/.agents/executing.md`, "Executing one plan", step 11, not part of the goal.

## Spec compliance

### Planning routing commands

- **Paths (2 shards; pass `--shard 1`, `--shard 2`):**
  `python3 -B scripts/spec-for crates/farhelm-helm/src/session_cache.rs crates/farhelm-helm/src/store.rs crates/farhelm-helm/src/manager.rs crates/farhelm-helm/src/session_list/CONTRACT.md crates/farhelm-helm/src/session_list/INTERNALS.md`
- **Product parts (1 shard each, all routed by the paths command):**
  - `python3 -B scripts/spec-for --part session-status-row`
  - `python3 -B scripts/spec-for --part sessions-delete`
  - `python3 -B scripts/spec-for --part destructive-consent`
  - `python3 -B scripts/spec-for --part session-list`
- **Structural check:**
  `python3 -B scripts/spec-for check --warnings crates/farhelm-helm/src/session_cache.rs crates/farhelm-helm/src/store.rs crates/farhelm-helm/src/manager.rs crates/farhelm-helm/src/session_list/CONTRACT.md crates/farhelm-helm/src/session_list/INTERNALS.md --list-open-questions`
  (0 errors, 1 pre-existing benign warning on untouched rule `R-F7V95` in `session_list/INTERNALS.md`, 0 open
  questions).

### Must honor

- `CONTRACT/session-status-row.md`, `R-A2A3P`, `R-2FVZK`, `R-CYAAA`: Lost-status (`unknown_authoritative`) sessions
  still ask on Delete/Replace with confirmations skipped; a fresh supervisor restart clears `unknown_authoritative`
  until the new supervisor refuses the host again; whole-host provisional-`unknown` listings still retain cached
  definite status and flags until real evidence arrives; unclassified status alone still triggers no stop question on
  Restart.
- `CONTRACT/destructive-consent.md`, `R-CR7XB`, `R-BTHWQ`, `R-MSEN9`, `R-9BG71`, `R-2SRFP`: Single and bulk Delete and
  Replace still ask when a target's last known status is unreliable, even with Skip session confirmations enabled and
  after a delayed same-connection rename reply.
- `CONTRACT/session-list.md`, `R-4B1FS`, `R-HEN3Y`, `CONTRACT/session-view.md`, `R-PWN9D`, `R-3VXG8`,
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `R-12H9H`, `R-5939G`, and
  `crates/gui/farhelm-gui/src/store/CONTRACT.md`, `R-PQZHY`: Row, header, shortcut, interrupted-card, and marked-bar
  Delete/Replace controls observe the preserved `unknown_authoritative` mark through the pushed session row without
  adding private GUI state.
- `CONTRACT/sessions-lifecycle.md`, `R-XRY0V`: Rename still records the fresh `title` alongside the preserved
  `unknown_authoritative` mark.
- `CONTRACT/durability-and-upgrades.md`, `R-6BT3F`, `R-CZ0W6`: Authoritative `unknown` from a refused host, unreadable
  later host/launch folder, or later direct launch awaiting first state is never reverted to ended or provisional by a
  delayed same-connection mutation reply.
- `CONTRACT/sessions-delete.md`, `R-K3WPG`, `CONTRACT/sessions-restart.md`, `R-ZHVGQ`, `R-2AHS7`,
  `CONTRACT/notifications-alerts.md`, `R-EQPCR`, `CONTRACT/agent-integration.md`, `R-4MQ7F`, and
  `CONTRACT/voice-dictation.md`, `R-D30DP`: Delete/Restart mechanics, waiting alerts, dictation/upload `Unknown`
  behavior, and supervisor-restart retention remain unchanged.
- `crates/farhelm-proto/CONTRACT.md`, `R-8F034`, `R-SCEC9`, `R-36NEP`, `R-5T2HF`, `R-0QZ1T`: Keep
  `SessionInfo.unknown_authoritative` set only beside `SessionStatus::Unknown`, omitted when false, with unchanged wire
  shape and decode default; keep provisional-`Unknown` retention of restart/background-work flags and monotonic
  `last_activity_at` / `last_work_started_at` intact.
- `crates/farhelm-helm/src/sessions/CONTRACT.md`, `R-86HKJ`, `R-TD4PH`,
  `crates/farhelm-helm/src/session_list/INTERNALS.md`, `R-2WM17`, `R-TA3J8`, `R-500CV`, `R-F7V95`, `R-61YQM`, `R-KN8H1`,
  `R-W8FW7`, `crates/farhelm-helm/INTERNALS.md`, `R-3FF5Q`, `R-VZZNA`, `crates/farhelm-helm/src/manager/INTERNALS.md`,
  `R-7TRZ7`, `R-G5W07`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`, `R-6XCCZ`, `R-898GY`,
  `crates/farhelm-helm/src/store/CONTRACT.md`, `R-WK3VG`, `R-ZVRRD`, `crates/farhelm-helm/src/store/INTERNALS.md`,
  `R-3F6RH`, and `crates/farhelm-helm/src/provisioning/CONTRACT.md`, `R-K8PV2`: Rename/Restart record fresh
  `SessionInfo` on a best-effort basis before answering; provisional-`unknown` mutation replies still wake a refresh
  after the seed epoch bump; wholesale refresh writes only changed rows and clears `unknown_authoritative` on
  provisional listings; identity-less hosts share the merge rule in memory and drop rows on disconnect; UI channel
  pushes merged rows before the Rename reply; no schema, column, stored-type, or sync-level changes; uninstall continues
  to read live `ListSessions`.
- `INTERNALS.md`, `R-RVEBF`, `R-48XTJ`, `R-Y07XH`, `CONTRACT/global.md`, `R-D81RN`, `R-KJ5VF`, and
  `crates/INTERNALS.md`, `R-WKWRY`: Durable read-merge-write stays transactional, harness-agnostic, non-authoritative
  across supervisor restarts, uniform across controls, and clippy-clean.

### Must change

Both edits below are explicit steps in PR 1 (confirmed by the maintainer's 2026-12-28 triage decision in
`TRIAGE_OUTCOMES.md`, `rename-reverts-status-loss.md`; neither requires additional maintainer confirmation).

#### 1. `crates/farhelm-helm/src/session_list/CONTRACT.md` — `R-PR742` (confirmed by 2026-12-28 triage decision)

- **Current summary:**
  > For a provisional `unknown` reply the helm keeps the status, restart and background work flags it has for that row
  > and replaces the rest of the row. An authoritative `unknown`, from a permanently refused host, an unreadable later
  > host or launch folder (R-6EKEX), or a later launch of a directly integrated agent awaiting its first state
  > (R-N0Z5E), replaces them all. After a disconnect an identity-less host has none to keep.
- **Planned new summary:**
  > For a provisional `unknown` reply the helm keeps the status, restart and background work flags it has for that row
  > (and, for a mutation reply, also keeps a cached authoritative `unknown` mark) and replaces the rest of the row. An
  > authoritative `unknown`, from a permanently refused host, an unreadable later host or launch folder (R-6EKEX), or a
  > later launch of a directly integrated agent awaiting its first state (R-N0Z5E), replaces them all. A provisional
  > `unknown` listing clears a cached authoritative mark, and after a disconnect an identity-less host has none to keep.
- **Current detail (first paragraph):**
  > Beyond R-GPJJR (a reloaded live terminal reports provisional `unknown` until fresh status evidence): the helm
  > retains the prior status, `restart_settling`, `has_background_work` and `background_work_unknown` from its per-host
  > cache for a provisional `unknown` reply, if it has one, and replaces the rest of the row as usual. Its identity-less
  > in-memory list follows the same rule within a connection. Disconnect clears those rows by the identity-less host
  > rule (R-61YQM), so there is no previous status to retain after that supervisor restarts.
- **Planned new detail (first paragraph):**
  > Beyond R-GPJJR (a reloaded live terminal reports provisional `unknown` until fresh status evidence): the helm
  > retains the prior status, `restart_settling`, `has_background_work` and `background_work_unknown` from its per-host
  > cache for a provisional `unknown` reply, if it has one, and replaces the rest of the row as usual. When recording a
  > single-session mutation reply whose status is provisional `unknown` (such as a late rename sampled before a
  > concurrent listing recorded permanent status loss), the helm also retains a cached authoritative `unknown` mark so
  > the delayed reply cannot clear it; a whole-host listing carrying provisional `unknown` still clears that mark so a
  > fresh supervisor restart starts provisional until the new supervisor refuses the host again (R-A2A3P). Its
  > identity-less in-memory list follows the same rule within a connection. Disconnect clears those rows by the
  > identity-less host rule (R-61YQM), so there is no previous status to retain after that supervisor restarts.
- Also add the new test names to `R-PR742`'s `enforced_by:`.

#### 2. `crates/farhelm-helm/src/session_list/INTERNALS.md` — `R-DGZFS` (follows directly from 2026-12-28 triage decision)

- **Current summary:**
  > A mutation reply's provisional `unknown` status preserves the cached status, restart and background work flags and
  > the failed run's identity on a direct Error. An authoritative `unknown` replaces them (R-PR742).
- **Planned new summary:**
  > A mutation reply's provisional `unknown` status preserves the cached status, a cached authoritative `unknown` mark,
  > restart and background work flags and the failed run's identity on a direct Error. An authoritative `unknown`
  > replaces them (R-PR742).
- **Current detail (middle sentences):**
  > No provisional `unknown` overwrites a definite status, its `restart_settling`, `has_background_work` and
  > `background_work_unknown` flags or a direct Error's failed run. Only an authoritative `unknown` does (R-PR742).
- **Planned new detail (middle sentences):**
  > No provisional `unknown` mutation reply overwrites a definite status, its `restart_settling`, `has_background_work`
  > and `background_work_unknown` flags, a direct Error's failed run, or a cached authoritative `unknown` mark. Only a
  > definite status or an authoritative `unknown` replaces them all; a whole-host listing carrying provisional `unknown`
  > clears only a cached authoritative `unknown` mark while still keeping a cached definite status and its flags
  > (R-PR742).
- Also add the new test names to `R-DGZFS`'s `enforced_by:` and add a dated entry in
  `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md` citing `R-PR742`, `R-DGZFS`, and the 2026-12-28 triage
  decision.

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:**
  - `R-3BX7G` (supervisor wire): No — wire format and `SessionInfo.unknown_authoritative` semantics (`R-8F034`) are
    unchanged.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): **Yes** — `HelmStore::remember_session` persists the merged `SessionInfo` JSON in
    `helm.db`'s `session_cache`, now retaining `unknown_authoritative: true` across a provisional `Unknown` mutation
    merge (no schema change, no new field, no changed default). Contracts opened:
    `crates/farhelm-helm/src/store/CONTRACT.md`, `crates/farhelm-helm/src/session_list/CONTRACT.md`,
    `crates/farhelm-helm/src/session_list/INTERNALS.md`, `CONTRACT/durability-and-upgrades.md`,
    `CONTRACT/settings-and-preferences.md`.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  1. Older/newer component wire/persisted format/default/snapshot fixture: **Yes (persisted row value only)** —
     persisted `session_cache` JSON keeps the existing `unknown_authoritative: true` field (`R-8F034`) across a
     provisional `Unknown` mutation merge; no wire, protocol, schema, default, or snapshot-fixture change. Contracts
     opened: `crates/farhelm-proto/CONTRACT.md` (`R-8F034`), `crates/farhelm-helm/src/store/CONTRACT.md`,
     `crates/farhelm-helm/src/session_list/CONTRACT.md`.
  2. Surviving restart of helm, supervisor, or desktop app / running session across update: **Yes (supervisor restart)**
     — `replace_host_sessions` and `retain_unknown_list_status` call `retain_provisional_status` directly, so a fresh
     supervisor restart's provisional `Unknown` listing still clears `unknown_authoritative` to `false` per `R-A2A3P`,
     and identity-less hosts clear their in-memory list on disconnect per `R-61YQM`. Contracts opened:
     `CONTRACT/session-status-row.md` (`R-A2A3P`), `CONTRACT/durability-and-upgrades.md`,
     `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-PR742`), `crates/farhelm-helm/src/session_list/INTERNALS.md`
     (`R-DGZFS`).
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes (destructive action
     confirmation)** — preserves the lost-status mark that forces Delete and Replace confirmation even with Skip session
     confirmations enabled. Contracts opened: `CONTRACT/destructive-consent.md` (`R-CR7XB`, `R-BTHWQ`),
     `CONTRACT/session-list.md` (`R-4B1FS`, `R-HEN3Y`), `CONTRACT/session-view.md` (`R-PWN9D`, `R-3VXG8`),
     `CONTRACT/session-status-row.md` (`R-A2A3P`), `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-5939G`),
     `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-PR742`).
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Not applicable — no UI control,
  dialog, or interaction flow is added or changed.

### Execution-time review and repeat rule

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11, and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up edits. Any rule change
not listed above that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a
block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
