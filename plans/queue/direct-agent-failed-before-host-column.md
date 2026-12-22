# Track Pre-Host Direct-Agent Launch Failures With an Explicit SQLite Column

Bump supervisor SQLite schema 43 -> 44 adding sessions.failed_before_host (default 0 fail-closed), fix entry_evidence
for unresolved no-runtime direct launches, and document schema 44.

## Goal

Execute the recorded triage outcome `## trailing-sentinel-error-misclassifies-retained-failure.md` (`fix code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/direct-agent-failed-before-host-column/01-failed-before-host-column`, and draft PR on
`scode/farhelm`.

When an unresolved direct-agent launch leaves an on-disk `AgentLaunchRecord` with `entry.direct == None`,
`entry_evidence` currently returns `Absent` (letting `observe_entry` commit `SentinelError { address: None }`), and
`direct_agents::failed_before_host` infers pre-host failure from `(AgentHost && terminal_address.is_empty() && Error)` —
dropping host adoption and publishing `agent_ended: true`. Per Q5, bump `SUPERVISOR_SCHEMA_VERSION` 43 -> 44 adding an
explicit durable `sessions.failed_before_host INTEGER NOT NULL DEFAULT 0` column (failing closed on existing rows), set
it ONLY on pre-host failure paths (`retain_create_refusal` and pre-host named Restart), save/clear/restore it across
`begin_relaunch_named` / `abort_relaunch` via `PriorRun`, return `Unattributed` from `entry_evidence` when
`!failed_before_host`, and document schema 44 in `store/CONTRACT.md`.

### Acceptance criteria

- Bump `SUPERVISOR_SCHEMA_VERSION` 43 -> 44 in `crates/farhelm-proto/src/lib.rs` and add
  `sessions.failed_before_host INTEGER NOT NULL DEFAULT 0` (checked `IN (0, 1)`) in
  `crates/farhelm-supervisor/src/store.rs` (migrating existing rows to `0` so unresolved pre-schema-44 rows fail closed,
  adding schema-43 upgrade fixture/tests per `store/INTERNALS.md`).
- Write `failed_before_host = 1` ONLY in pre-host failure paths (`settle_create_refusal_retaining_session` /
  `retain_create_refusal`; a pre-host named Restart of a retained create-refusal checkout preserves it via `PriorRun` ->
  `abort_relaunch`); save it in `PriorRun` and reset to `0` in `begin_relaunch_named`, restoring it ONLY on definitive
  failure in `abort_relaunch` (`R-C0AHZ`).
- Replace the `(AgentHost && terminal_address.is_empty() && Error)` heuristic in `direct_agents::failed_before_host`
  (`crates/farhelm-supervisor/src/service/core/direct_agents.rs`) with the explicit durable column, and update
  `entry_evidence` (`crates/farhelm-supervisor/src/service/status.rs`) so an unresolved direct-agent entry with
  `entry.direct.is_none()` and `!entry.run.failed_before_host` returns `TerminalEvidence::Unattributed`.
- Add the new schema-44 durable rule (minting a fresh `R-XXXXX` ID at execution) under `**Session launches**` in
  `crates/farhelm-supervisor/src/store/CONTRACT.md` + `store/HISTORY.md`, and align `R-CF6Z6`
  (`service/status/CONTRACT.md`) and `R-1PMHJ` (`direct_agent/INTERNALS.md`).
- Add unit/reload/migration tests covering unresolved sentinel observation, reload with an on-disk `AgentLaunchRecord`,
  schema 43 -> 44 upgrade defaulting to `0`, and `begin_relaunch_named` / `abort_relaunch` round-tripping.
- Remove `review_feedback_queue/trailing-sentinel-error-misclassifies-retained-failure.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-sentinel-error-misclassifies-retained-failure.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-sentinel-error-misclassifies-retained-failure.md` (Q5, `fix code`): explicit durable
  `failed_before_host` SQLite column; schema bumps are routine and should not bias away from the cleanest solution
  (`R-Y8JWQ`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/farhelm-supervisor/src/store/CONTRACT.md` (`R-ST22X`, `R-BPV4V`, `R-HSF8C`, `R-D2PVJ`, `R-ZRWZT`) &
  `INTERNALS.md` (`R-SCDD0`, `R-AK4Y0`, `R-FBJMY`), `CONTRACT/durability-and-upgrades.md` (`R-Q1FGJ`, `R-K25S1`,
  `R-W79B6`), `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (`R-C0AHZ`).
- `INTERNALS.md` (`R-RVEBF`): update `failed_before_host` transactionally alongside `outcome` and `terminal_address`.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Reuse `RunCells::failed_before_host` and `store.rs`'s existing atomic migration ladder; do not simplify away the
  explicit SQLite column.

## Implementation outline

Bump `SUPERVISOR_SCHEMA_VERSION` 43 -> 44 in `farhelm-proto/src/lib.rs`, add `sessions.failed_before_host` migration +
`PriorRun` plumbing in `supervisor/src/store.rs`, switch `direct_agents::failed_before_host` and
`service/status.rs::entry_evidence` to use the explicit column, add the schema-44 rule to `store/CONTRACT.md` + align
`R-CF6Z6`/`R-1PMHJ` + `HISTORY.md`, and add migration/reload tests.

### Planned paths

- `crates/farhelm-proto/src/lib.rs`
- `crates/farhelm-supervisor/src/store.rs`
- `crates/farhelm-supervisor/src/service/status.rs`
- `crates/farhelm-supervisor/src/service/core.rs`
- `crates/farhelm-supervisor/src/service/core/direct_agents.rs`
- `crates/farhelm-supervisor/src/store/CONTRACT.md`
- `crates/farhelm-supervisor/src/service/status/CONTRACT.md`
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`
- `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`

### Planned PR

1. **`plan/direct-agent-failed-before-host-column/01-failed-before-host-column`** — implements
   `## trailing-sentinel-error-misclassifies-retained-failure.md` (`fix code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted supervisor store, migration, and direct-agent reload tests via `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/direct-agent-failed-before-host-column` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/direct-agent-failed-before-host-column/*` PRs exist on GitHub, read the entire log and open PRs and run step
7 of `plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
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
`farhelm-plan-direct-agent-failed-before-host-column-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/direct-agent-failed-before-host-column`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/direct-agent-failed-before-host-column/01-failed-before-host-column`.
Keep the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/direct-agent-failed-before-host-column` and `executor` records first (`plans/.agents/outside-files.md`, "When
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

Record consequential implementation choices in `plan/direct-agent-failed-before-host-column`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/direct-agent-failed-before-host-column/01-failed-before-host-column` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-proto/src/lib.rs crates/farhelm-supervisor/src/store.rs crates/farhelm-supervisor/src/service/status.rs crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/service/core/direct_agents.rs crates/farhelm-supervisor/src/store/CONTRACT.md crates/farhelm-supervisor/src/service/status/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/INTERNALS.md
```

### Must honor

- `R-ST22X`, `R-BPV4V`, `R-HSF8C`, `R-D2PVJ`, `R-ZRWZT` (`store/CONTRACT.md`) & `R-SCDD0`, `R-AK4Y0`, `R-FBJMY`
  (`store/INTERNALS.md`): Atomic one-way schema 44 migration; empty `terminal_address` keeps meaning "not confirmed";
  upgrade floor (`v0.39.0`) intact.
- `R-C0AHZ` (`service/core/CONTRACT.md`) & `R-RVEBF` (`INTERNALS.md`): Transactional updates; restore
  `failed_before_host` only on definitive `abort_relaunch`.
- `R-SJSYW`, `R-8TA7N`, `R-DKVDX` (`CONTRACT/hosts-provisioning.md`): Older helms refuse newer supervisor schemas
  automatically via `SUPERVISOR_SCHEMA_VERSION`.

### Must change

**New rule (mint fresh ID at execution)** (`crates/farhelm-supervisor/src/store/CONTRACT.md`, under
`**Session launches**`) — _follows directly from maintainer Q5 decision_:

- **Current text:** No current rule.
- **Proposed summary:**
  `Schema 44 records sessions.failed_before_host (integer boolean, default 0 on upgrade so existing rows fail closed), set only when a launch fails durably before starting any host, cleared when a relaunch opens a new generation, and restored only on definitive abort.`
  (Plus detail and `store/HISTORY.md` entry.)

**`R-CF6Z6`** (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`, detail bullet 2) — _follows directly from
Q5_:

- **Current detail bullet 2:**
  `or, with no runtime and no terminal, the stored row proves the launch failed before any host started (a retained create refusal, say, or a named Restart that failed before starting anything), so no agent ever ran.`
- **Proposed detail bullet 2:**
  `or, with no runtime and no terminal, the stored row's schema-44 failed_before_host flag proves the launch failed before any host started (a retained create refusal, or a definitively aborted relaunch restoring one; pre-schema-44 rows default to false and fail closed), so no agent ever ran.`

**`R-1PMHJ`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, detail para 1) — _follows directly from Q5_:

- **Current detail para 1 (evidence sentence):**
  `The evidence maps the runtime's view onto the ordinary liveness answers: an exit the agent reported is the agent dead with its host owned, a host nothing serves is absence, a connected runtime with state is the agent live, and anything else (connecting, unreadable, closed) is unattributed, which concludes nothing.`
- **Proposed detail para 1 (evidence sentence):**
  `The evidence maps the runtime's view onto the ordinary liveness answers: an exit the agent reported is the agent dead with its host owned, a host nothing serves is absence, a connected runtime with state is the agent live, and anything else (connecting, unreadable, closed) is unattributed, which concludes nothing. A direct-agent entry with no runtime whose row is not marked failed_before_host is also unattributed, so unresolved recovery never lets observation commit a sentinel error without an address.`

### Concern answers

- Root triggers: `R-ZM4W8` **Yes** (supervisor SQLite schema 43 -> 44; opened `store/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`); `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-QMPWJ`, `R-C5698` **No**.
- Path-independent checklist: persisted schema/migration **Yes** (schema 44 + fail-closed upgrade default `0`);
  trust/destructive action **Yes** (prevents Uninstall/Delete/Replace from treating unresolved direct hosts as ended);
  all others **No**.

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
