# Engage ACP Lost-Tool-State Guard on Live >4 MiB Dropped Notifications

Clear kept actions on running calls and engage tool_state_lost when a >4 MiB notification is dropped live in
Phase::Ready (outside session/load replay), updating R-2G0T3.

## Goal

Execute the recorded triage outcome `## trailing-acp-overlong-tool-call-dropped.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/acp-overlong-tool-call-guard/01-acp-overlong-notif-guard`, and draft PR on
`scode/farhelm`.

**Dependency:** This plan runs after `acp-gap-stale-tool-actions.md` lands on `main` (also declared in
`plans/queue/INDEX.md`).

When a `session/update` notification exceeds `MAX_PARTIAL` (4 MiB) during live operation (`Phase::Ready`, outside
`session/load` replay), `AcpDriver::on_dropped` currently does nothing, letting a follow-up `session/request_permission`
approve with empty or stale details. Clear `call.action = None; call.unshowable = false;` on every currently running
call (allowing recovery if the agent later sends a complete `tool_call_update` per `R-2G0T3`) and set
`self.state.tool_state_lost = Some(ToolStateLoss::DroppedNotification)` — while preserving `#5616`'s behavior for
`session/load` replay, already-pending permissions, mode/setting changes, and turn timing (`R-ZE9PQ`).

### Acceptance criteria

- Update `AcpDriver::on_dropped` (`crates/farhelm-supervisor/src/direct_agent/acp.rs`) so dropping a `>4 MiB`
  notification during live `Phase::Ready` operation outside `loading()` clears
  `call.action = None; call.unshowable = false;` on currently running calls and sets
  `self.state.tool_state_lost = Some(ToolStateLoss::DroppedNotification)`.
- Preserve `#5616` and `R-ZE9PQ`: dropping a `>4 MiB` notification during `session/load` replay neither fails startup
  nor engages `tool_state_lost`; dropping one live neither withdraws already-pending permission requests, nor retires
  pending mode/setting changes, nor marks turn timing uncertain (`Turn::uncertain` untouched).
- Update `R-2G0T3` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) summary and detail to reflect the live
  `>4 MiB` notification guard (replacing `so it gets only that warning`), plus `direct_agent/HISTORY.md` and
  `enforced_by`.
- Add unit tests in `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs` covering live `>4 MiB` drop (cancelling
  follow-up requests for cleared/unknown calls, allowing a freshly started call or a complete `tool_call_update` on a
  tracked call, keeping already-pending permissions waiting and `Turn::uncertain` unset, surviving
  `TurnEnd::Superseded`) and `session/load` replay drop (still untainted).
- Remove `review_feedback_queue/trailing-acp-overlong-tool-call-dropped.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-acp-overlong-tool-call-dropped.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-acp-overlong-tool-call-dropped.md` (Q6, `fix spec+code`).
- Planning-page decisions (2026-12-22): Uses the persisted `Option<ToolStateLoss>` guard and reset boundary confirmed
  for `R-2G0T3`.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-ZE9PQ`, `R-A6JEC`, `R-S4ME6`, `R-2G0T3`).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Ordered `(after acp-gap-stale-tool-actions.md)` so `Option<ToolStateLoss>` and format 7 are already on `main`.
- Clearing `call.action = None` reuses `CallAction::merged(None, &supplied)` so a tracked running call recovers cleanly
  if the agent's own update gives the call's whole action again (`R-2G0T3`).

## Implementation outline

Update `AcpDriver::on_dropped` in `crates/farhelm-supervisor/src/direct_agent/acp.rs` to clear running calls' `action`
and set `tool_state_lost = Some(ToolStateLoss::DroppedNotification)` in live `Phase::Ready` outside `loading()`, update
`R-2G0T3` + `HISTORY.md`, and add unit tests in `acp/tests.rs`.

### Planned paths

- `crates/farhelm-supervisor/src/direct_agent/acp.rs`
- `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`

### Planned PR

1. **`plan/acp-overlong-tool-call-guard/01-acp-overlong-notif-guard`** — implements
   `## trailing-acp-overlong-tool-call-dropped.md` (`fix spec+code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted tests in `farhelm-supervisor` (`direct_agent::acp::tests`) via `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/acp-overlong-tool-call-guard` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/acp-overlong-tool-call-guard/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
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
`farhelm-plan-acp-overlong-tool-call-guard-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/acp-overlong-tool-call-guard` record directory). Watch
the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/acp-overlong-tool-call-guard/01-acp-overlong-notif-guard`. Keep the PR a
draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/acp-overlong-tool-call-guard` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
pushed").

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

Record consequential implementation choices in `plan/acp-overlong-tool-call-guard`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/acp-overlong-tool-call-guard/01-acp-overlong-notif-guard` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md
```

### Must honor

- `R-ZE9PQ` (`direct_agent/CONTRACT.md`): Dropped `>4 MiB` live notifications emit an ordinary warning without
  `OutputLost`, `TurnUncertain`, or withdrawing already-pending permissions.
- `R-A6JEC` (`direct_agent/CONTRACT.md`): `session/load` replay drops stay untainted.
- `R-S4ME6` (`direct_agent/CONTRACT.md`): Guard survives `TurnEnd::Superseded`.

### Must change

**`R-2G0T3`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _confirmed with the maintainer on Q6 and the
planning questions page (2026-12-22)_:

- **Current summary (post `acp-gap-stale-tool-actions.md`):**
  `...a stdout line dropped past 4 MiB counts as a gap unless it starts as a notification...`
- **Proposed summary:**
  `...a stdout line dropped past 4 MiB counts as a gap unless it starts as a notification, and a live notification dropped past 4 MiB in a ready session clears kept actions and engages the lost-tool-state guard alongside its warning...`
- **Current detail (para 1, penultimate sentence):**
  `A notification answers and asks nothing, so it gets only that warning: an agent's large update, which a session/load replays on every Restart, neither fails the start nor withdraws a pending request.`
- **Proposed detail (para 1, penultimate sentence):**
  `A notification answers and asks nothing, so an agent's large update—which a session/load replays on every Restart—neither fails the start, withdraws a pending request, retires pending setting changes, nor marks turn continuity uncertain; outside session/load replay in a ready session, however, it may have carried a tool_call or tool_call_update, so dropping it clears kept actions on running calls and engages the lost-tool-state guard alongside its warning.`
- **Current detail (para 6, loss-cause parenthetical, post `acp-gap-stale-tool-actions.md`):**
  `(naming whether an output gap caused the loss)`
- **Proposed detail (para 6, loss-cause parenthetical):**
  `(naming whether an output gap or a dropped oversized notification caused the loss)`
- Plus `direct_agent/HISTORY.md` (`R-SMCM7`) and `enforced_by`.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No** (reuses existing format-7
  `tool_state_lost` field).
- Path-independent checklist: trust/destructive action **Yes** (cancels permission requests after live `>4 MiB` dropped
  notification; opened `direct_agent/CONTRACT.md`, `CONTRACT/direct-agents.md`); all others **No**.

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
