# Guard Recipe Build Admission Against Concurrent Config Imports via Generation Counter

Add a monotonic import_generation counter on environment::build::Registry incremented on committed import and checked
under lock across Tensorlake and Podman recipe build/prepare admissions.

## Goal

Execute the recorded triage outcome `## trailing-config-import-recipe-build-toctou.md` (`fix code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/config-import-recipe-build-generation/01-import-recipe-generation`, and draft PR on
`scode/farhelm`.

`RecipeBuilds::start_definition`, `RecipeBuilds::start_preparation` (`tensorlake/build.rs`), and
`Podman::rebuild_recipe` / `Podman::ensure_prepared` (`environment/podman.rs`) read recipe/API-key/SSH state outside
`Registry::importing`, allowing a concurrent config import to commit in between so the build runs with the pre-import
recipe and revoked API key. Add a monotonic `import_generation: u64` on `Registry` (incremented ONLY on committed import
via `config_routes.rs` -> `clear_unrecorded_failures()`, never in `Drop`) and check it via
`Registry::ensure_not_imported(since)` across all Tensorlake and Podman admission paths.

### Acceptance criteria

- Add `import_generation: u64` and `Registry::ensure_not_imported(&self, since: u64)` in
  `crates/farhelm-helm/src/environment/build.rs`, incrementing `import_generation` ONLY when a configuration import
  commits (`config_routes.rs:442-444` -> `clear_unrecorded_failures()`, NEVER in `Drop` which also runs on refused
  imports).
- Capture `import_generation` under the registry lock before reading recipe/key/SSH access and enforce
  `ensure_not_imported(since)` under the registry lock in `start_definition`, `start_preparation`
  (`tensorlake/build.rs`), and `start_podman` (covering both `Podman::rebuild_recipe` and `Podman::ensure_prepared` in
  `environment/podman.rs`), returning `StartRefusal::ConfigImport` -> HTTP 409 if `is_importing()` or
  `import_generation != since`.
- Add a unit test in `crates/farhelm-helm/src/tensorlake/build_tests.rs` (and/or `environment/build.rs`) exercising an
  interleaved configuration import commit between prerequisite reads and build admission.
- Remove `review_feedback_queue/trailing-config-import-recipe-build-toctou.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-config-import-recipe-build-toctou.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-config-import-recipe-build-toctou.md` (Q9, `fix code`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/farhelm-helm/INTERNALS.md` (`R-DRTZS`), `crates/farhelm-helm/src/tensorlake/CONTRACT.md` (`R-327ED`,
  `R-RKQ1M`), `INTERNALS.md` (`R-0KZF5`, `R-PXP5W`, `R-QHE1M`), `CONTRACT/environments-recipes.md` (`R-045QW`,
  `R-6ZTX0`, `R-9JRSS`, `R-TE2SD`), `CONTRACT/environments-containers.md` (`R-6ECXQ`, `R-Y88XN`).
- `INTERNALS.md` (`R-7NVTN`): uses existing in-process `Registry` mutex (no inter-process lock).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Per planning review, keep `ensure_not_imported(since)` inside `environment/build.rs` and thread the captured
  `import_generation` into `start_podman` rather than duplicating generation checks across `tensorlake/build.rs` and
  `podman.rs`.
- Increment `import_generation` inside `clear_unrecorded_failures()` (committed import hook called from
  `config_routes.rs`), never in `Drop`.

## Implementation outline

Add `import_generation: u64` and `ensure_not_imported(since)` to `Registry` (`environment/build.rs`), increment it in
`clear_unrecorded_failures()` (`config_routes.rs` commit path), capture and recheck it in `start_definition`,
`start_preparation` (`tensorlake/build.rs`), and `start_podman` / `Podman::rebuild_recipe` / `Podman::ensure_prepared`
(`environment/podman.rs`), and add an interleaved-import test.

### Planned paths

- `crates/farhelm-helm/src/environment/build.rs`
- `crates/farhelm-helm/src/config_routes.rs`
- `crates/farhelm-helm/src/tensorlake/build.rs`
- `crates/farhelm-helm/src/tensorlake/build_tests.rs`
- `crates/farhelm-helm/src/environment/podman.rs`

### Planned PR

1. **`plan/config-import-recipe-build-generation/01-import-recipe-generation`** — implements
   `## trailing-config-import-recipe-build-toctou.md` (`fix code`), including any listed spec/manifest/history updates,
   regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog
   fragment (if required).

### Validation

- Run targeted tests in `farhelm-helm` (`tensorlake::build_tests`, `environment::build`, `environment::podman`) via
  `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py`.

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
`cargo xtask records path plan/config-import-recipe-build-generation` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/config-import-recipe-build-generation/*` PRs exist on GitHub, read the entire log and open PRs and run step 7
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
`farhelm-plan-config-import-recipe-build-generation-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/config-import-recipe-build-generation`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/config-import-recipe-build-generation/01-import-recipe-generation`. Keep
the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/config-import-recipe-build-generation` and `executor` records first (`plans/.agents/outside-files.md`, "When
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

Record consequential implementation choices in `plan/config-import-recipe-build-generation`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/config-import-recipe-build-generation/01-import-recipe-generation` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-helm/src/environment/build.rs crates/farhelm-helm/src/config_routes.rs crates/farhelm-helm/src/tensorlake/build.rs crates/farhelm-helm/src/environment/podman.rs
```

### Must honor

- `R-DRTZS` (`farhelm-helm/INTERNALS.md`): Preserve lock acquisition order and post-commit reconciliation.
- `R-327ED`, `R-RKQ1M` (`tensorlake/CONTRACT.md`): Return `StartRefusal::ConfigImport` -> HTTP 409; never run a build
  with a pre-import API key.
- `R-045QW`, `R-6ZTX0`, `R-9JRSS`, `R-TE2SD` (`CONTRACT/environments-recipes.md`) & `R-6ECXQ`, `R-Y88XN`
  (`CONTRACT/environments-containers.md`): Preserve single-flight joining, deletion exclusion, and safe replacement.

### Must change

None.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (prevents using revoked pre-import API keys/recipes in
  builds; opened `farhelm-helm/INTERNALS.md`, `tensorlake/CONTRACT.md`, `CONTRACT/environments-recipes.md`); all others
  **No**.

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
