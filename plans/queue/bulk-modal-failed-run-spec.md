# Document Bulk Modal Same-Text Failed-Run Re-Arming Accepted Gap

Record the accepted 1-frame same-text failed-run re-arming behavior and rationale for open bulk Stop, Delete, and Stop
and suspend modals in R-G7ACS, R-5939G, and R-MSEN9.

## Goal

Execute the recorded triage outcome `## trailing-bulk-modal-silently-switches-failed-run.md` (`fix spec`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/bulk-modal-failed-run-spec/01-bulk-modal-failed-run-spec`, and draft PR on
`scode/farhelm`.

**Dependency:** This plan runs after `replace-with-failed-run-pin.md` lands on `main` (also declared in
`plans/queue/INDEX.md`).

Open bulk modals (Stop, Delete, and Stop and suspend) reword in place when a target's `failed_run` changes, re-arming
Confirm after one presented frame (`R-45WFZ`) even when visible error text is unchanged. Per Q4, keep that uniform live
in-place rewording and explicitly document the 1-frame same-text re-arming behavior and rationale as an accepted gap in
`R-G7ACS` (`CONTRACT/destructive-consent.md`) and `R-5939G` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), and
reconcile `R-MSEN9` (`CONTRACT/destructive-consent.md`) under `R-4DGJ9` to cross-reference both `R-G7ACS` and `R-2PHC8`.

### Acceptance criteria

- Update `R-G7ACS` (summary and detail) in `CONTRACT/destructive-consent.md` naming all three bulk modals that carry
  `failed_run` (**Stop, Delete, or Stop and suspend**) and recording the accepted 1-frame same-text failed-run re-arming
  gap and rationale.
- Update `R-5939G` (summary and detail) in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` to match `R-G7ACS`
  across Stop, Delete, and Stop and suspend.
- Reconcile `R-MSEN9` (summary and detail) in `CONTRACT/destructive-consent.md` per `R-4DGJ9` to cross-reference the
  Q4-approved accepted same-text failed-run re-arming gaps in `R-G7ACS` and `R-2PHC8`.
- Record the Q4 decision in `spec-lore/HISTORY.md` (citing `R-G7ACS` and `R-MSEN9`) and
  `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md` (citing `R-5939G`).
- Remove `review_feedback_queue/trailing-bulk-modal-silently-switches-failed-run.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-bulk-modal-silently-switches-failed-run.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-bulk-modal-silently-switches-failed-run.md` (Q4, `fix spec`): keep live in-place rewording in
  bulk modals and document the 1-frame same-text re-arming accepted gap with rationale.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `INTERNALS.md` (`R-4DGJ9`, `R-SMCM7`): reconcile `R-MSEN9` alongside `R-G7ACS` and `R-5939G`, and record the Q4
  confirmations in `spec-lore/`.
- Documentation/spec-only change: do not run Rust/JS runtime test suites per `AGENTS.md`, "Tests and validation"; run
  `python3 -B scripts/spec-for check` and `dprint check`.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Ordered `(after replace-with-failed-run-pin.md)` so `R-MSEN9` can cleanly reference both `R-2PHC8` and `R-G7ACS` once
  `R-2PHC8` has landed.

## Implementation outline

Spec-only PR updating `R-G7ACS` and `R-MSEN9` in `CONTRACT/destructive-consent.md`, `R-5939G` in
`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, and their `spec-lore/` `HISTORY.md` entries. No production code
changes.

### Planned paths

- `CONTRACT/destructive-consent.md`
- `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md`

### Planned PR

1. **`plan/bulk-modal-failed-run-spec/01-bulk-modal-failed-run-spec`** — implements
   `## trailing-bulk-modal-silently-switches-failed-run.md` (`fix spec`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run `python3 -B scripts/spec-for check` and `dprint check` on the edited Markdown files (no Rust runtime tests needed
  for a spec-only change per `AGENTS.md`, "Tests and validation").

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
`cargo xtask records path plan/bulk-modal-failed-run-spec` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/bulk-modal-failed-run-spec/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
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
`farhelm-plan-bulk-modal-failed-run-spec-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/bulk-modal-failed-run-spec` record directory). Watch
the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/bulk-modal-failed-run-spec/01-bulk-modal-failed-run-spec`. Keep the PR a
draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/bulk-modal-failed-run-spec` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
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

Record consequential implementation choices in `plan/bulk-modal-failed-run-spec`'s `log.md` with a scannable `DECISION`
label and the alternatives considered.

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

The goal is achieved when draft PR `plan/bulk-modal-failed-run-spec/01-bulk-modal-failed-run-spec` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for CONTRACT/destructive-consent.md crates/gui/farhelm-gui/src/session_list/CONTRACT.md
```

### Must honor

- `R-45WFZ` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Rewording still requires a presented frame before Confirm
  re-arms.
- `R-9BG71` (`CONTRACT/destructive-consent.md`): Supervisor and helm `failed_run` preconditions remain intact.
- `R-4DGJ9`, `R-SMCM7` (`INTERNALS.md`): Reconcile `R-MSEN9` with `R-G7ACS` and `R-2PHC8` and record `HISTORY.md`
  entries.

### Must change

**`R-G7ACS`** (`CONTRACT/destructive-consent.md`) — _follows directly from maintainer Q4 decision_:

- **Current summary:**
  `Confirm only the identities and effects shown. Changes reword in place and never dispatch. A question can lose targets but never gain them, and closes when none remain.`
- **Proposed summary:**
  `Confirm only the identities and effects shown (accepted same-text failed-run re-arming gap in detail). Changes reword in place and never dispatch. A question can lose targets but never gain them, and closes when none remain.`
- **Proposed detail:** Add the accepted-gap paragraph naming bulk **Stop, Delete, or Stop and suspend** modals re-arming
  Confirm after one presented frame (`R-45WFZ`) even when a newer failed run produces identical visible error text, with
  rationale.

**`R-5939G`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) — _follows directly from maintainer Q4 decision_:

- **Current summary:**
  `Beyond R-9BG71, Stop and Stop-and-suspend guard no-tabs and ended-agent independently, non-ended direct Errors pin the snapshot's failed run across Stop/Delete/Replace (even with confirmations skipped), and a run or ended-state change requires a fresh action or bulk answer (detail).`
- **Proposed summary:**
  `Beyond R-9BG71, Stop and Stop-and-suspend guard no-tabs and ended-agent independently, non-ended direct Errors pin the snapshot's failed run across Stop/Delete/Replace (even with confirmations skipped), and a run or ended-state change requires a fresh action or bulk answer (accepted same-text bulk re-arming gap in detail).`
- **Proposed detail:** Name Stop, Delete, and Stop and suspend and add the matching accepted-gap paragraph referencing
  `R-G7ACS` and `R-45WFZ`.

**`R-MSEN9`** (`CONTRACT/destructive-consent.md`) — _reconciliation under `R-4DGJ9` following Q4 (extending
`replace-with-failed-run-pin.md`'s `R-2PHC8` cross-reference to also include `R-G7ACS`)_:

- **Current summary (after `replace-with-failed-run-pin.md`):**
  `A destructive confirmation authorizes only what the prompt on screen at the click said; a skipped prompt authorizes only the state the screen showed (exceptions: R-A4QZ1, R-M5PQW, verified unreachable leftover agent runs on Delete or Replace, R-9BG71, and accepted same-text failed-run re-arming in R-2PHC8).`
- **Proposed summary:**
  `A destructive confirmation authorizes only what the prompt on screen at the click said; a skipped prompt authorizes only the state the screen showed (exceptions: R-A4QZ1, R-M5PQW, verified unreachable leftover agent runs on Delete or Replace, R-9BG71, and accepted same-text failed-run re-arming in R-G7ACS and R-2PHC8).`
- **Proposed detail:** Extend the reworded-prompt qualification to
  `(except for the accepted 1-frame same-text failed-run re-arming gaps in open bulk modals, R-G7ACS, and in an open Replace with launcher before submission, R-2PHC8)`.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (documents already-shipped Q4-approved accepted gap in
  destructive-consent specs; opened `CONTRACT/destructive-consent.md`,
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`); all others **No**.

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
