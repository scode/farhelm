# Report Permanently Refused Exited Direct-Agent Sessions as Authoritative Unknown

Report permanently refused non-Error direct-agent sessions as Unknown, distinguish authoritative Unknown on SessionInfo
(per Option A1 / R-Y8JWQ) so helm's cache overwrites cached Exited, and reuse stopped_direct_refusal.

## Goal

Execute the recorded triage outcome `## trailing-exited-unusable-direct-agent-delete-deadlock.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/exited-unusable-direct-agent-unknown/01-exited-refused-unknown`, and draft PR on
`scode/farhelm`.

**Dependency:** This plan runs after `refused-direct-agent-closed-ended.md`, `direct-agent-failed-before-host-column.md`
lands on `main` (also declared in `plans/queue/INDEX.md`).

When an `Exited` direct-agent session's host enters permanent refusal (`stopped_for_good().is_some()`), the supervisor
still lists `SessionStatus::Exited`, deadlocking GUI Delete at `core.rs:14815-14825`, causing GUI Replace to create
duplicate sessions, and letting Uninstall proceed. Per Q5 and Option A1 confirmed on the planning page (following
`R-Y8JWQ`): (1) report `SessionStatus::Unknown` over witnessed or durable `Exited` across
`DirectStatus::session_status`, `status::direct_evidence`, and `status::session_status` (keeping `Error` visible and
preserving `hold_settled` under `R-PZH2F`); (2) reuse `direct_agents::stopped_direct_refusal` in `core.rs:14815-14825`;
and (3) distinguish authoritative `Unknown` (permanently refused host) from provisional reload/mutation `Unknown` on
`SessionInfo` in `farhelm-proto` (bumping `PROTOCOL_VERSION` 112 -> 113 per `R-BHMV9`/`R-62WE3`) so the helm's
`ListSessions` cache drain (`session_cache::merged_status` / `R-PR742` and `R-DGZFS`) replaces a previously cached
`Exited` status with `Unknown`.

### Acceptance criteria

- Preserve permanent refusal across `Link::Closed` on `DirectStatus` (e.g. a `refused_for_good: bool` latch /
  `DirectStatus::refused_for_good(&self) -> bool` helper staying `true` once `Ended::Unusable` ran even after
  `set_link(Link::Closed)`), and report `SessionStatus::Unknown` (with `annotation = None`, `R-ZKTPS`) whenever a
  direct-agent runtime has refused its host for good (`refused_for_good()`) and there is no `Error` outcome across all
  three sites: `DirectStatus::session_status` (`direct_agent/runtime.rs`, also gating `core.exit` on
  `!self.refused_for_good() && self.link != Link::Closed` so it agrees with `direct_evidence` and `agent_running`),
  `status::direct_evidence` (`service/status.rs`, also treating `Link::Closed` as `TerminalEvidence::Unattributed` even
  when `core.exit.is_some()` per `R-1PMHJ`), and `status::session_status` (`service/status.rs`, overriding every
  non-`Error` durable outcome — both `LastOutcome::Exited` and `LastOutcome::Interrupted`, with `annotation = None`),
  while keeping `hold_settled` settling on `closed_by_launch` / witnessed exit (`core.rs:8547`, `R-PZH2F`).
- In `crates/farhelm-supervisor/src/service/core.rs:14815-14825`, handle
  `None if let Some((stopped, reason)) = status.stopped_for_good()` by reusing `direct_agents::stopped_direct_refusal`
  (returning `RequestError::new(ErrorKind::Conflict, ...)` naming the permanent cause instead of the false `"try again"`
  refusal, and adjusting `stopped_direct_refusal`'s way-out wording for guarded Delete so `Stopped::NewerCheckpoint` and
  `Stopped::Unusable` direct the user to confirm deleting with the agent possibly still running — or update Farhelm on
  the host for `NewerCheckpoint` — rather than saying `"nothing was deleted; delete the session to end it"`, `R-0GZCQ`).
- Implement Option A1 (`R-Y8JWQ`): add a clean authoritative-unknown flag on `SessionInfo` in `crates/farhelm-proto`
  with `#[serde(default, skip_serializing_if = "std::ops::Not::not")]` so pre-protocol-113 `helm.db` `session_cache`
  JSON rows decode cleanly as provisional (`R-W8FW7`), bump `PROTOCOL_VERSION` (112 -> 113) per `R-BHMV9`/`R-62WE3`
  (updating pinned protocol-version tests/comments), set it in `status::entry_info` only when the final
  `info.status == SessionStatus::Unknown` due to a permanently refused host (`refused_for_good()`, leaving the flag
  `false` when a cached `launch_error` turns `info.status` into `SessionStatus::Error`), include the permanent-refusal
  flag (`status.refused_for_good()`) in `direct_agents::listed_status`
  (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1206`) so transitioning from provisional `Unknown`
  (connecting/retrying) to authoritative `Unknown` emits `SessionsChanged` (`R-MQYER`, with a unit test in
  `listed_status_tests`), and update `crates/farhelm-helm/src/session_cache.rs` (`merged_status`), `store.rs`, and
  `manager.rs` so authoritative `Unknown` overwrites any prior cached status (including `Exited`) while provisional
  reload/mutation `Unknown` keeps `R-PR742`/`R-DGZFS`/`R-2WM17` cache retention.
- Update `R-PR742` (`crates/farhelm-helm/src/session_list/CONTRACT.md`), `R-DGZFS`
  (`crates/farhelm-helm/src/session_list/INTERNALS.md`), `R-N0Z5E` and `R-HADPJ`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-BDDCN`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), `R-05KGH` and `R-1PMHJ`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), and add a new `SessionInfo` authoritative-unknown wire
  rule (minting a fresh `R-XXXXX` ID) in `crates/farhelm-proto/CONTRACT.md` plus a protocol-bump entry in
  `spec-lore/crates/farhelm-proto/HISTORY.md` and `HISTORY.md` entries (`R-SMCM7`).
- Add unit and integration tests covering supervisor status listing (with witnessed exit, durable `LastOutcome::Exited`,
  reloaded durable `LastOutcome::Interrupted`, `Ended::Unusable` -> `Link::Closed` keeping authoritative `Unknown` while
  `hold_settled` still settles, and cached `launch_error` turning `entry_info` to `SessionStatus::Error` with the
  authoritative-unknown wire flag `false`), Uninstall refusal, guarded Delete permanent-cause refusal, and helm
  `session_cache` overwriting cached `Exited` on authoritative `Unknown` while retaining cached status on provisional
  `Unknown`.
- Remove `review_feedback_queue/trailing-exited-unusable-direct-agent-delete-deadlock.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-exited-unusable-direct-agent-delete-deadlock.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-exited-unusable-direct-agent-delete-deadlock.md` (Q5, `fix spec+code`).
- Planning-page decision (2026-12-22): Maintainer chose **Option A1** (per `R-Y8JWQ`) — distinguish authoritative
  `Unknown` on the helm–supervisor wire (`SessionInfo`) so `ListSessions` replaces cached `Exited` with `Unknown` while
  provisional reload `Unknown` keeps `R-PR742` protection.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `INTERNALS.md` (`R-Y8JWQ`): choose the right wire design first, then bump `PROTOCOL_VERSION` if
  `R-GHG95`/`R-BHMV9`/`R-62WE3` require it.
- `CONTRACT/global.md` (`R-0GZCQ`): guarded Delete must return an actionable permanent-cause refusal.
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-1PMHJ`, `R-PZH2F`): preserve `hold_settled` on witnessed
  exits.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Reuse `direct_agents::stopped_direct_refusal` in `core.rs:14815-14825` (adjusting its way-out wording cleanly if
  needed for guarded Delete) rather than writing a duplicate `Stopped` match.
- Ordered `(after refused-direct-agent-closed-ended.md, direct-agent-failed-before-host-column.md)` so `R-N0Z5E`,
  `R-CF6Z6`, and `R-1PMHJ` edits serialize cleanly.

## Implementation outline

Add the authoritative-unknown flag on `SessionInfo` in `farhelm-proto` (serde-defaulted for `helm.db` cache rows,
bumping `PROTOCOL_VERSION` 112 -> 113 per `R-BHMV9`/`R-62WE3`), update supervisor status reporting and `listed_status`
(`runtime.rs`, `status.rs`, `core.rs`, `direct_agents.rs`) and helm cache merging (`session_cache.rs`, `store.rs`,
`manager.rs`), update `R-PR742`, `R-DGZFS`, `R-N0Z5E`, `R-HADPJ`, `R-BDDCN`, `R-05KGH`, `R-1PMHJ`, and the new
`farhelm-proto/CONTRACT.md` wire rule + `HISTORY.md`, and add supervisor + helm tests.

### Planned paths

- `crates/farhelm-proto/src/lib.rs`
- `crates/farhelm-proto/CONTRACT.md`
- `spec-lore/crates/farhelm-proto/HISTORY.md`
- `crates/farhelm-supervisor/src/direct_agent/runtime.rs`
- `crates/farhelm-supervisor/src/service/status.rs`
- `crates/farhelm-supervisor/src/service/core.rs`
- `crates/farhelm-supervisor/src/service/core/direct_agents.rs`
- `crates/farhelm-helm/src/session_cache.rs`
- `crates/farhelm-helm/src/store.rs`
- `crates/farhelm-helm/src/manager.rs`
- `crates/farhelm-helm/src/session_list/CONTRACT.md`
- `crates/farhelm-helm/src/session_list/INTERNALS.md`
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`
- `crates/farhelm-supervisor/src/service/status/CONTRACT.md`
- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`
- `spec-lore/crates/farhelm-supervisor/src/service/status/HISTORY.md`
- `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md`

### Planned PR

1. **`plan/exited-unusable-direct-agent-unknown/01-exited-refused-unknown`** — implements
   `## trailing-exited-unusable-direct-agent-delete-deadlock.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted tests across `farhelm-proto`, `farhelm-supervisor`, and `farhelm-helm` (session cache, status, Uninstall,
  Delete/Replace) via `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/exited-unusable-direct-agent-unknown` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/exited-unusable-direct-agent-unknown/*` PRs exist on GitHub, read the entire log and open PRs and run step 7
of `plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-exited-unusable-direct-agent-unknown-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/exited-unusable-direct-agent-unknown`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/exited-unusable-direct-agent-unknown/01-exited-refused-unknown`. Keep
the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/exited-unusable-direct-agent-unknown` and `executor` records first (`plans/.agents/outside-files.md`, "When
records are pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/exited-unusable-direct-agent-unknown`'s `log.md` with a scannable
`DECISION` label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/exited-unusable-direct-agent-unknown/01-exited-refused-unknown` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-proto/src/lib.rs crates/farhelm-proto/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/service/status.rs crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/service/core/direct_agents.rs crates/farhelm-helm/src/session_cache.rs crates/farhelm-helm/src/store.rs crates/farhelm-helm/src/manager.rs crates/farhelm-helm/src/session_list/CONTRACT.md crates/farhelm-helm/src/session_list/INTERNALS.md crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/INTERNALS.md crates/farhelm-supervisor/src/service/status/CONTRACT.md
```

### Must honor

- `R-Y8JWQ` (`INTERNALS.md`), `R-GHG95`, `R-BHMV9`, `R-62WE3` (`farhelm-proto/CONTRACT.md`): Clean wire design; bump
  `PROTOCOL_VERSION` (112 -> 113) because authoritative `Unknown` is semantically load-bearing.
- `R-W8FW7`, `R-2WM17` (`crates/farhelm-helm/src/session_list/INTERNALS.md`): Pre-protocol-113 cached `SessionInfo` rows
  in `helm.db` decode cleanly as provisional (`false`); provisional `Unknown` mutation replies keeping a definite status
  still wake refresh.
- `R-0GZCQ` (`CONTRACT/global.md`): Actionable permanent-cause refusal on guarded Delete.
- `R-MQYER` (`service/CONTRACT.md`): Emit `SessionsChanged` when listed status moves to authoritative `Unknown`.
- `R-K8PV2` (`farhelm-helm/src/provisioning/CONTRACT.md`): Uninstall refuses when live `ListSessions` returns `Unknown`.
- `R-PZH2F` (`installation/CONTRACT.md`): `hold_settled` still settles on witnessed exits.

### Must change

**`R-PR742`** (`crates/farhelm-helm/src/session_list/CONTRACT.md`) — _confirmed with the maintainer on the planning
questions page (Option A1, 2026-12-22)_:

- **Current summary:**
  `For an unknown reply the helm keeps the prior status it has for that row and replaces the rest of the row; after a disconnect an identity-less host has none to keep.`
- **Proposed summary:**
  `For a provisional unknown reply the helm keeps the prior status it has for that row and replaces the rest of the row (an authoritative unknown from a permanently refused host replaces any prior status); after a disconnect an identity-less host has none to keep.`
  (Plus matching detail and `session_list/HISTORY.md` `R-SMCM7` entry.)

**`R-DGZFS`** (`crates/farhelm-helm/src/session_list/INTERNALS.md`) — _follows directly from Option A1 (`R-PR742`)_:

- **Current summary:**
  `A mutation reply's unknown status never overwrites a definite one in the cache, including the failed run's identity on a direct Error.`
- **Proposed summary:**
  `A mutation reply's provisional unknown status never overwrites a definite one in the cache, including the failed run's identity on a direct Error; an authoritative unknown from a permanently refused host replaces the prior status (R-PR742).`
- **Proposed detail:** Note that list and rename replies compute fresh status (including authoritative `Unknown` for a
  permanently refused direct-agent host, which replaces a cached definite status), while create and restart replies
  carry provisional `Unknown` that still never overwrites a definite status or a direct `Error`'s failed run.

**New rule (mint fresh ID at execution)** (`crates/farhelm-proto/CONTRACT.md`, under `**Session fields**`) — _follows
directly from Option A1 (`R-Y8JWQ`, `R-BHMV9`, `R-62WE3`)_:

- **Current text:** No current rule.
- **Proposed summary:**
  `SessionInfo distinguishes an authoritative unknown status (a permanently refused host whose Unknown must replace any cached status, R-PR742) from a provisional unknown; the field defaults to provisional when absent so older cached rows decode (R-W8FW7), and the hello refuses older protocol versions because a peer ignoring it retains stale Exited (R-BHMV9, R-62WE3).`
- Plus detail noting `helm.db` `session_cache` JSON compatibility and a protocol-113 entry in
  `spec-lore/crates/farhelm-proto/HISTORY.md` (`R-SMCM7`).

**`R-N0Z5E`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, summary, full detail para 1, and detail para 3)
— _follows directly from maintainer Q5 & Option A1 decisions_:

- **Current summary:**
  `Status comes from the runtime (Waiting, Running, Idle, Exited, Error on setup/protocol/guard failure even after exit; Unknown until adopted and while connecting, reconnecting or refused for good (a gone host reads Exited), unless an exit or failure is already recorded; Stop while starting, agent_ended, and R-BDDCN precedence in detail).`
- **Proposed summary:**
  `Status comes from the runtime (Waiting, Running, Idle, Exited, Error on setup/protocol/guard failure even after exit; Unknown until adopted and while connecting or reconnecting unless an exit or failure is already recorded, or while closed without permanent refusal unless a durable exit or failure is recorded, and authoritative Unknown once refused for good unless Error applies (a gone host reads Exited); Stop while starting, agent_ended, and R-BDDCN precedence in detail).`
- **Current detail para 1 (whole paragraph):**
  `The runtime's status takes the precedence terminals' does, with R-BDDCN's exception for its own failure report, so an exit keeps the stop annotation and exit code the session's record holds. A runtime that cannot adopt a host has no fresh status to report. Without a previous reading or a settled outcome the session shows Unknown. Only a runtime connected to its host can say what the agent is doing: one that is connecting, catching up, reconnecting, refused its host for good or closed reads Unknown even while it keeps the core it served before, so the session list changes when the connection does; an exit or failure that core already recorded still shows.`
- **Proposed detail para 1 (whole paragraph):**
  `The runtime's status takes the precedence terminals' does, with R-BDDCN's two direct-agent exceptions, so an ordinary exit keeps the stop annotation and exit code the session's record holds. A runtime still connecting or reconnecting has no fresh status to report, so without a previous reading or a settled outcome the session shows provisional Unknown. Only a runtime connected to its host can say what the agent is doing: one that is connecting, catching up, reconnecting or closed (without a permanent refusal) reads provisional Unknown even while it keeps the core it served before, so the session list changes when the connection does, while a recorded failure, a durable exit, or — while not closed — an exit that core witnessed still shows (a closed runtime's own core exit is unattributed per R-1PMHJ, so only a durable exit still shows). Once a runtime refuses its host for good — including after it is later closed — it reads authoritative Unknown even over a previous cached reading, a witnessed exit, or a durably recorded non-Error outcome (Exited or Interrupted; R-BDDCN, R-PR742); only Error (from the durable record, a runtime failure report not yielded to a user Stop, or a cached launch error, with agent_ended false per R-CF6Z6) still shows.`
- **Detail para 3 alignment (`agent_ended`):** Replace
  `or the runtime witnessed the exit on a host it has not refused for good, and clear while the agent runs, while the runtime cannot tell (a host it has not read yet or cannot reach, unless it found the host gone), and once the runtime refused the host for good`
  with
  `or the runtime is not closed and witnessed the exit on a host it has not refused for good, and clear while the agent runs, while the runtime cannot tell (a host it has not read yet or cannot reach, or a closed runtime, unless it found the host gone), and once the runtime refused the host for good`.

**`R-HADPJ`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, summary & detail) — _follows directly from Q5 &
Option A1_:

- **Current summary:**
  `Refuse an unreadable checkpoint (one a newer supervisor wrote, or a malformed, truncated or hostile blob) without a panic and leave its host untouched (Unknown unless prior reading or R-BDDCN applies); an unreadable or unfittable event in a readable checkpoint becomes one notice, never a silent gap.`
- **Proposed summary:**
  `Refuse an unreadable checkpoint (one a newer supervisor wrote, or a malformed, truncated or hostile blob) without a panic and leave its host untouched (authoritative Unknown unless Error applies under R-BDDCN); an unreadable or unfittable event in a readable checkpoint becomes one notice, never a silent gap.`
- **Detail alignment:** Update `The runtime reports no new agent status (R-N0Z5E)` to
  `The runtime reports authoritative Unknown unless an Error outcome applies (R-N0Z5E, R-BDDCN)`.

**`R-BDDCN`** (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`, summary & detail) — _follows directly from Q5
& Option A1_:

- **Current summary:**
  `The ticker stores one reading per successful capture and replies only map it; a reading chooses only among the live statuses of a terminal its host reports alive, below the recorded-error and dead-terminal rules (direct-agent exception in detail).`
- **Proposed summary:**
  `The ticker stores one reading per successful capture and replies only map it; a reading chooses only among the live statuses of a terminal its host reports alive, below the recorded-error and dead-terminal rules (direct-agent exceptions in detail).`
- **Current detail (sentence 3):**
  `A directly integrated agent's runtime status goes through the same precedence, with one exception: the runtime's own failure report (the agent's protocol closed, or its session never opened) ranks just below a recorded launch error and above a witnessed exit, which it explains.`
- **Proposed detail (sentence 3):**
  `A directly integrated agent's runtime status goes through the same precedence, with two exceptions: (1) the runtime's own failure report (the agent's protocol closed, or its session never opened) ranks just below a recorded launch error and above a witnessed exit, which it explains; and (2) once the runtime refuses its host for good (including after it is later closed), authoritative Unknown outranks every non-Error outcome (live status, witnessed or durably recorded Exited, and Interrupted, with no annotation) and sits below Error (a durable launch error, a runtime failure report not yielded to a user Stop, or a cached launch error, R-N0Z5E, R-CF6Z6, R-PR742).`

**`R-05KGH`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, detail para 2) — _follows directly from Q5_:

- **Current detail para 2 (status sentence):**
  `Its published status keeps the core's last report, which holds the run's YOLO latch (CONTRACT.md, R-3CZP5) and any exit or failure already recorded; the link makes the rest read as unknown.`
- **Proposed detail para 2 (status sentence):**
  `Its published status keeps the core's last report, which holds the run's YOLO latch (CONTRACT.md, R-3CZP5), any recorded failure (Error), and any witnessed exit for the launch's hold wait (R-PZH2F); the permanent refusal (retained even after the runtime is later closed) makes every non-Error status read as authoritative Unknown (R-N0Z5E).`

**`R-1PMHJ`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, detail paras 1–2) — _follows directly from
Q5_:

- **Current detail paras 1–2 (excerpt):**
  `an exit the agent reported is the agent dead with its host owned, a host nothing serves is absence, a connected runtime with state is the agent live, and anything else (connecting, unreadable, closed) is unattributed, which concludes nothing.`
  /
  `The observer keeps a witnessed exit and its code across a reconnect. That exit settles the launch's hold wait (R-PZH2F). After a permanent refusal the exit says nothing about the host now answering. Stop and Restart still refuse (R-BQ832), and the exit cannot satisfy Delete's ended-agent guard (R-JGQCF).`
- **Proposed detail paras 1–2:**
  `an exit the agent reported while the runtime is not closed and has not refused its host for good is the agent dead with its host owned, a host nothing serves is absence, a connected runtime with state is the agent live, and anything else (connecting, unreadable, permanently refused, closed) is unattributed, which concludes nothing.`
  /
  `The observer keeps a witnessed exit and its code across a reconnect. That exit still settles the launch's hold wait (R-PZH2F) even after permanent refusal. After a permanent refusal, however, the exit says nothing about the host now answering: direct_evidence returns Unattributed, the session lists authoritative Unknown unless Error applies (R-N0Z5E, R-BDDCN), Stop and Restart still refuse (R-BQ832), and guarded Delete refuses with the permanent cause rather than letting the exit satisfy its ended-agent guard (R-JGQCF).`

### Concern answers

- Root triggers: `R-3BX7G` **Yes** (adds authoritative-unknown distinction on `SessionInfo` and bumps `PROTOCOL_VERSION`
  112 -> 113; opened `farhelm-proto/CONTRACT.md`, `helm/session_list/{CONTRACT,INTERNALS}.md`,
  `supervisor/service/status/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`); `R-ZM4W8` **Yes** (`SessionInfo` is
  persisted as JSON in `helm.db`'s `session_cache` table; opened `helm/store/CONTRACT.md` and
  `CONTRACT/durability-and-upgrades.md` — use `#[serde(default, skip_serializing_if = "std::ops::Not::not")]` so
  pre-existing cached rows decode as provisional with no `helm.db` schema bump, `R-W8FW7`); `R-6D400`, `R-RDJKN`,
  `R-QMPWJ`, `R-C5698` **No**.
- Path-independent checklist: wire/protocol version and persisted row format **Yes** (`SessionInfo` + `PROTOCOL_VERSION`
  bump 112 -> 113 per `R-Y8JWQ`, plus `#[serde(default)]` for `helm.db` `session_cache` JSON); trust/destructive action
  **Yes** (fixes Delete deadlock, Replace duplicate session, and Uninstall guard); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
