# Freeze Failed Run in Replace With Inline Confirmations

Pin any captured non-ended direct-agent failed_run across live source refreshes once Replace With enters an inline YOLO
or hook-setup confirmation.

## Goal

Execute the recorded triage outcome `## trailing-replace-with-silently-rebinds-failed-run.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/replace-with-failed-run-pin/01-replace-with-pin-failed-run`, and draft PR on
`scode/farhelm`.

`Launcher::render` recomputes `source_consent` every frame and calls `Inline::refresh_value` on inline YOLO and
hook-setup confirmations, silently switching `DeleteGuard::FailedRun` to a newer failed direct-agent run even when
`replace::launcher_warning` text stays byte-for-byte identical. Freeze any captured non-ended direct-agent `failed_run`
once Replace With enters an inline YOLO or hook-setup confirmation (capturing from the refused Replace submission via
`launch::Sent` -> `yolo_asked` for YOLO, or on open / first observation for hook setup) while keeping non-`failed_run`
live warnings updating per `R-6DWQA`, and update `R-2PHC8` and `R-6DWQA`.

### Acceptance criteria

- Capture the confirmation's non-ended direct-agent `failed_run` at open (from `launch::Sent` -> `yolo_asked` for YOLO;
  from `source_consent` on open for hook setup), or on the first `DeleteGuard::FailedRun` observation while open if none
  was captured at open, and pass `source` through a small helper pinning `DeleteGuard::FailedRun { run, .. }` to that
  captured `run` (covering `A -> B`, `A -> Running -> B`, and `Running -> A -> B` transitions) while letting visible
  non-`failed_run` `SourceConsent` updates (`Running`, `Exited`, tab count changes) continue through
  `Inline::refresh_value` (`R-6DWQA`).
- Keep `launcher_owner`'s `current` check consistent automatically by pinning `failed_run` inside `ask.source`.
- Update `R-2PHC8` (`CONTRACT/sessions-lifecycle.md`) and `R-6DWQA` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`,
  adding `implements_rules = ["R-2PHC8"]` to its front matter so `R-6DWQA` and `R-2PHC8` route to each other) — summary,
  detail, and `enforced_by` — reconcile `R-MSEN9` (`CONTRACT/destructive-consent.md`) under `R-4DGJ9` to cross-reference
  `R-2PHC8`'s pre-submit accepted same-text `failed_run` gap, and add `R-SMCM7` history entries in
  `spec-lore/HISTORY.md` (citing `R-2PHC8` and `R-MSEN9`) and `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`
  (citing `R-6DWQA`).
- Add deterministic GPUI regression tests in `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs` covering YOLO
  and hook-setup `failed_run` freezing (`A -> B`, `A -> Running -> B`, `Running -> Error(A) -> Error(B)`, and
  `Error(A) -> Running`) while confirming existing non-`failed_run` live-warning tests continue to pass.
- Remove `review_feedback_queue/trailing-replace-with-silently-rebinds-failed-run.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-replace-with-silently-rebinds-failed-run.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-replace-with-silently-rebinds-failed-run.md` (Q4, `fix spec+code`): freeze `failed_run` in
  Replace With's inline YOLO and hook-setup confirmations to match plain Replace, and document the frozen inline
  guarantee plus the accepted pre-submit open-launcher live-warning behavior in `R-2PHC8` and `R-6DWQA`.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `CONTRACT/destructive-consent.md` (`R-9BG71`), `crates/farhelm-helm/src/sessions/INTERNALS.md` (`R-QT4W7`),
  `crates/farhelm-proto/CONTRACT.md` (`R-399SH`): helm pre-create check and supervisor Delete guard enforce the pinned
  `failed_run`.
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-6DWQA`): non-`failed_run` live warnings (e.g., `Running` ->
  `Exited` while YOLO is open) must continue updating.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Do not drop `Inline::refresh_value` or duplicate plain Replace's `Sent` struct; pin only `DeleteGuard::FailedRun`
  inside `ask.source` via a small helper so `launcher_owner`'s `current` check stays consistent automatically.

## Implementation outline

Update `crates/gui/farhelm-gui/src/launcher/launch.rs`, `view.rs`, `view/yolo_question.rs`, and `view/hook_question.rs`
to capture the initial `failed_run` (from `launch::Sent` -> `yolo_asked` for YOLO; on open / first observation for hook
setup) and pin `DeleteGuard::FailedRun` while `Inline::refresh_value` continues refreshing other source warnings. Update
`R-2PHC8`, `R-6DWQA`, and their `HISTORY.md` files, and add GPUI tests in `replace_with_tests.rs`.

### Planned paths

- `crates/gui/farhelm-gui/src/launcher/launch.rs`
- `crates/gui/farhelm-gui/src/launcher/view.rs`
- `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`
- `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`
- `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs`
- `CONTRACT/sessions-lifecycle.md`
- `CONTRACT/destructive-consent.md`
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`

### Planned PR

1. **`plan/replace-with-failed-run-pin/01-replace-with-pin-failed-run`** — implements
   `## trailing-replace-with-silently-rebinds-failed-run.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted GPUI tests in `replace_with_tests` via `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/replace-with-failed-run-pin` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/replace-with-failed-run-pin/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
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
`farhelm-plan-replace-with-failed-run-pin-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/replace-with-failed-run-pin` record directory). Watch
the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/replace-with-failed-run-pin/01-replace-with-pin-failed-run`. Keep the PR
a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/replace-with-failed-run-pin` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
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

Record consequential implementation choices in `plan/replace-with-failed-run-pin`'s `log.md` with a scannable `DECISION`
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

The goal is achieved when draft PR `plan/replace-with-failed-run-pin/01-replace-with-pin-failed-run` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/launcher/launch.rs crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs crates/gui/farhelm-gui/src/launcher/view/hook_question.rs crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs CONTRACT/sessions-lifecycle.md CONTRACT/destructive-consent.md crates/gui/farhelm-gui/src/prompt/CONTRACT.md
```

### Must honor

- `R-9BG71` (`CONTRACT/destructive-consent.md`), `R-QT4W7` (`farhelm-helm/src/sessions/INTERNALS.md`), `R-399SH`
  (`farhelm-proto/CONTRACT.md`): Pre-create and supervisor `failed_run` preconditions remain intact.
- `R-CYFE7`, `R-DT3YT`, `R-TS3VJ` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Narrowing `R-6DWQA` strengthens
  `R-CYFE7` while keeping non-`failed_run` live updates
  (`replace_with_warns_about_a_running_source_and_sends_its_guard`).
- `R-5BEXS` (`CONTRACT/agent-integration.md`) & `R-397JH`, `R-SK9D8` (`launcher/launch/`): Hook-setup and YOLO
  presentation/save waits stay intact.
- `R-M29V6` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): Plain Replace's frozen `Sent.guard` is the parity
  reference (`R-KJ5VF`).
- `R-4DGJ9`, `R-SMCM7` (`INTERNALS.md`): Reconcile `R-MSEN9` alongside `R-2PHC8` and record `R-SMCM7` history entries.

### Must change

**`R-2PHC8`** (`CONTRACT/sessions-lifecycle.md`) — _follows directly from maintainer Q4 decision
(`trailing-replace-with-silently-rebinds-failed-run.md`)_:

- **Current summary:**
  `Replace with's launch button confirms the delete; it shows Replace's live-source warning and launches with the precondition shown at the click (known gap in detail).`
- **Proposed summary:**
  `Replace with's launch button confirms the delete; before submission it shows Replace's live-source warning and launches with the precondition shown at the click (accepted same-text failed-run gap and pre-create check gap in detail), while an open inline YOLO or hook-setup confirmation pins its captured non-ended direct-agent failed run across non-ended Error refreshes (live non-failed-run warning updates in detail).`
- **Proposed detail:** Add the pinned inline YOLO/hook-setup `failed_run` paragraph (covering `A -> B`,
  `A -> Running -> B`, `Running -> A -> B`, and live non-`failed_run` warning updates) and the explicit accepted-gap
  paragraph for the open launcher before submission (plus `enforced_by` test names and `spec-lore/HISTORY.md` `R-SMCM7`
  entry citing `R-2PHC8` and `R-MSEN9`).

**`R-6DWQA`** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) — _follows directly from maintainer Q4 decision_:

- **Current summary:** `The launcher's YOLO and hook setup questions keep their source warnings live until answered.`
- **Proposed summary:**
  `The launcher's YOLO and hook setup questions keep their source warnings live until answered, except that Replace with pins its captured (or first observed) non-ended direct-agent failed_run across non-ended Error refreshes once the inline confirmation opens (R-2PHC8).`
- **Proposed detail:** Narrow `R-6DWQA` with that exception while noting visible non-`failed_run` warning updates keep
  refreshing live, citing `R-2PHC8` for the pre-submit open-launcher accepted gap, update `enforced_by`, add
  `implements_rules = ["R-2PHC8"]` to `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`'s front matter (right after
  `implements = [...]`) so `R-6DWQA` and `R-2PHC8` route to each other, and add an `R-SMCM7` entry in
  `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`.

**`R-MSEN9`** (`CONTRACT/destructive-consent.md`) — _reconciliation under `R-4DGJ9` following Q4_:

- **Current summary:**
  `A destructive confirmation authorizes only what the prompt on screen at the click said; a skipped prompt authorizes only the state the screen showed (exceptions: R-A4QZ1, R-M5PQW, and verified unreachable leftover agent runs on Delete or Replace, R-9BG71).`
- **Proposed summary:**
  `A destructive confirmation authorizes only what the prompt on screen at the click said; a skipped prompt authorizes only the state the screen showed (exceptions: R-A4QZ1, R-M5PQW, verified unreachable leftover agent runs on Delete or Replace, R-9BG71, and accepted same-text failed-run re-arming in R-2PHC8).`
- **Proposed detail:** Qualify the reworded-prompt sentence with
  `(except for the accepted 1-frame same-text failed-run re-arming gap in an open Replace with launcher before submission, R-2PHC8)`
  and cite `R-MSEN9` alongside `R-2PHC8` in `spec-lore/HISTORY.md`.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (strengthens Replace With inline confirmation
  `failed_run` pinning and records open-launcher accepted gap; opened `CONTRACT/sessions-lifecycle.md`,
  `CONTRACT/destructive-consent.md`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`); all others **No**.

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
