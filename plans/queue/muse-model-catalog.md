# Goal: Update the Muse model catalog (`muse-model-catalog`)

Remove the retired `muse-spark-1.3-contributor` model from Farhelm's released launcher catalog, replace it with the
three current Muse Code models and their verified per-model effort tiers, clean up the temporary Muse drift-test catalog
workaround, and document Muse's catalog models and effort tiers in `CONTRACT/harness-muse.md`.

## Source TODO entry (verbatim)

- **Update the Muse model catalog to currently available models.** Remove the retired `muse-spark-1.3-contributor` model
  from the launcher catalog (`crates/farhelm-helm/src/launches.rs`) and list only the modern Muse models that are
  currently available, verifying each model's supported effort levels instead of assuming Spark's list. The
  `-contributor` model ID is gone — contributor mode is now a model-agnostic mode (`--contributor-mode`) in the client,
  API, and harness instead. From plan `muse-waiting-status-detection`.

## Decisions already made

1. **Catalog models (settled 2026-12-19):** List the three latest models exposed by Muse Code 1.5.1 (not backfilling
   older unshipped `muse-ember-1.0` or `muse-spark-1.2`):
   - `muse-wonder-1.0` (`family: "wonder"`, `latest: true`)
   - `muse-ember-1.1` (`family: "ember"`, `latest: true`)
   - `muse-spark-1.3` (`family: "spark"`, `latest: true`) Update `CATALOG_FAMILIES` in
     `crates/farhelm-proto/src/launcher.rs` to include `"wonder"` and `"ember"` alongside `"spark"`. Remove
     `muse-spark-1.3-contributor`.
2. **Per-model effort tiers (settled 2026-12-19, verified live against Muse Code 1.5.1 `/effort` and startup):**
   - `muse-ember-1.1` and custom/omitted-model Muse fallback (`MUSE_EFFORTS`):
     `[Minimal, Low, Medium, High, Xhigh, Max]`.
   - `muse-wonder-1.0` and `muse-spark-1.3` (`MUSE_EFFORTS_THROUGH_XHIGH`): `[Minimal, Low, Medium, High, Xhigh]`.
     (`Off` / `none` is rejected by Muse `--provider meta` with exit 2; `Ultra` is behind a closed gate. Live probing
     also confirmed `muse --reasoning-effort max` starts cleanly with zero warnings or errors both without `--model` and
     with Wonder/Spark.)
3. **Out of scope:** `--contributor-mode` launcher UI/flags are out of scope for this plan.
4. **Per-PR review gate:** Single fresh-context **Opus 5.5** agent at **high** effort with the general review charter
   below.
5. **Delegation mode:** Explicit no-workhorse mode.

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled decisions:** Remove `muse-spark-1.3-contributor`, add the 3 latest Muse models
  (`muse-wonder-1.0`, `muse-ember-1.1`, `muse-spark-1.3`) with verified per-model effort tiers (`minimal..xhigh` on
  Wonder/Spark; `minimal..max` on Ember and custom/default), and remove the covered `TODO.md` entry.
- **Binding repository constraints:** `R-79PS0` (one latest per family/harness; deliberate removal of obsolete IDs),
  `R-98DHP` & `R-XB084` (retired ID still launches as custom model with explicit agent), `R-PZTP9` & `R-HX6HR`
  (`CATALOG_FAMILIES` exact match with `CATALOG`), `R-X51GJ` & `R-KPES3` (helm owns catalog), `R-6HYAQ` (existing
  Guarded Muse launches remain valid since new `MUSE_EFFORTS` is a strict superset of `[Low..Xhigh]`),
  `website/AGENTS.md` (do not edit `website/src/content/docs/docs/agents/muse.md` in regular code/spec plans).
- **Planner-proposed implementation choices:**
  - Mirror Antigravity's `ANTIGRAVITY_EFFORTS` / `ANTIGRAVITY_EFFORTS_THROUGH_HIGH` constant split in
    `crates/farhelm-helm/src/launches.rs`.
  - Remove the temporary `drift_catalog()` rewrite hack in `crates/farhelm/tests/e2e/real_agent_capture/drift/` (and
    update both `model_selection.rs` and `reasoning_effort.rs` call sites), inline `"muse-ember-1.1"` in
    `profile(LaunchHarness::Muse)`, and replace `profile(LaunchHarness::Muse).composer = &[MUSE_DRIFT_MODEL]` with a
    model-independent Muse composer cue so `model_selection` and `reasoning_effort` drift tests work on
    `muse-wonder-1.0` and `muse-spark-1.3` without timing out `Terminal::ready`.
  - Leave `crates/farhelm-supervisor/src/store.rs` untouched (its historical SQLite round-trip fixture does not invoke
    `launches::compile`) and skip adding an unnecessary `website/docs-notes.d/` note since `CONTRACT/harness-muse.md`
    and the changelog fragment already capture the change clearly for the next docs refresh.

### Planned work (1 PR)

- **PR 1 (`plan/muse-model-catalog/01-muse-model-catalog`):**
  1. Update `crates/farhelm-helm/src/launches.rs`:
     - Replace `MUSE_EFFORTS` with `[Minimal, Low, Medium, High, Xhigh, Max]` and add
       `MUSE_EFFORTS_THROUGH_XHIGH = &[Minimal, Low, Medium, High, Xhigh]`.
     - Replace the `muse-spark-1.3-contributor` row in `CATALOG` with `muse-wonder-1.0` (`wonder`, `latest: true`,
       `MUSE_EFFORTS_THROUGH_XHIGH`), `muse-ember-1.1` (`ember`, `latest: true`, `MUSE_EFFORTS`), and `muse-spark-1.3`
       (`spark`, `latest: true`, `MUSE_EFFORTS_THROUGH_XHIGH`).
     - Replace `muse_contributor_catalog_stops_at_xhigh` with tests verifying the three Muse catalog entries, per-model
       effort boundaries (`Minimal` accepted across all three, `Max` accepted on `muse-ember-1.1` and
       custom/omitted-model Muse launches, `Max` refused on `muse-wonder-1.0` and `muse-spark-1.3`, `Off`/`Ultra`
       refused), update the compile test from `muse-spark-1.3-contributor` to `muse-ember-1.1`, and add
       `muse-spark-1.3-contributor` to `a_retired_catalog_model_requires_an_explicit_agent`.
  2. Update `crates/farhelm-proto/src/launcher.rs`: add `"wonder"` and `"ember"` to `CATALOG_FAMILIES` (keeping
     `"spark"`).
  3. Update `crates/farhelm/tests/e2e/structured_launches.rs`: update the explicit Muse test from
     `"muse-spark-1.3-contributor"` to `"muse-ember-1.1"`.
  4. Clean up drift tests & guide:
     - `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`: remove `drift_catalog()` and `MUSE_DRIFT_MODEL`,
       inline `"muse-ember-1.1"` in `profile(LaunchHarness::Muse).model`, and change
       `profile(LaunchHarness::Muse).composer` to a model-independent Muse composer cue (verified against the Muse 1.5.1
       screen fixtures in `crates/farhelm-supervisor/tests/fixtures/screens/muse/1.5.1/`).
     - `crates/farhelm/tests/e2e/real_agent_capture/drift/model_selection.rs` and `reasoning_effort.rs`: switch
       `drift_catalog()` callers back to `farhelm_helm::launch_catalog()` (or existing catalog helper) and update
       `muse_catalog_cases_exercise_the_live_profile_model`.
     - `docs/harness-drift-tests.md`: remove the temporary retired-contributor substitution note.
  5. Apply the `CONTRACT/harness-muse.md` spec additions in `## Spec compliance` `### Must change` below (minting fresh
     rule IDs, wiring `enforced_by:` to the new `launches.rs` tests, and updating its `scope`), record the 2026-12-19
     maintainer confirmation (`R-SMCM7`) and Muse Code 1.5.1 probe observation citing both newly minted rule IDs in
     `spec-lore/HISTORY.md`, and run `python3 -B scripts/spec-for check`.
  6. Remove the covered `TODO.md` entry in `## Immediate` and add a `releasing/changelog.d/` fragment per `AGENTS.md`
     ("Changelog fragments"). Do **not** edit `website/src/content/docs/docs/agents/muse.md`.
  7. Validate with targeted unit & non-ignored e2e tests (`farhelm-helm`, `farhelm-proto`, `structured_launches`,
     `real_agent_capture::drift::`) via `scripts/record-test-run.py`, `cargo clippy`, `cargo fmt`,
     `python -B scripts/check-test-sleeps.py`, `dprint check`, `python3 releasing/check-changelog.py format`, and
     `python3 -B scripts/spec-for check` per `.agents/test-evidence.md` and `.agents/validation.md`.

### Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this exact charter:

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

Supply the request, decisions, outline, current diff, and proposed departure. Apply the unattended fallback boundary
below.

## The checkout

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. Confirm that a remote of that nearest checkout points at GitHub repository
`scode/farhelm` before starting the resume protocol; otherwise stop and write nothing. Every project path here is
relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, obtain the plan's record directory with
`cargo xtask records path plan/muse-model-catalog` (`plans/.agents/outside-files.md`, "Files outside the repository")
and invoke `agent-resumeable` with that record's `log.md`. Cross-check any existing `log.md` against open
`plan/muse-model-catalog/*` PRs on GitHub and any `## Decisions` in this file. Follow `plans/.agents/executing.md`,
"Executing one plan".

## Execution mode

Explicit **no-workhorse mode**: do not delegate work to weaker models or lower effort, and do not invoke, load, or
follow `scode-galaxy-brain` or `scode-model-routing` (stop `scode-galaxy-brain` if active). Same-model sub-agents at the
executing session's own model and effort are allowed at the executing agent's judgment. The sub-agents required by
`plans/AGENTS.md`, "Sub-agents this file requires", and the Opus 5.5 high review gate below are exempt. Launch
non-native models via `scode-harness-shellout`.

## PR discipline

Build a linear stack of draft PRs on the step-6 base (`main@origin`, or this plan's own open PRs on resume, never
rebasing mid-stack or before delivery per `plans/.agents/executing.md`, steps 6, 8, and 11) using `jjstack`. Name
bookmarks `plan/muse-model-catalog/<nn>-<short-name>`. Never mark a PR ready, never merge, never edit `plans/`, and
never edit `website/src/content/docs/`. Restructure PRs in place rather than stacking fixups. Follow `AGENTS.md`
("Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and validation").

## Review gate

Before finishing any PR, run a single fresh-context **Opus 5.5** agent at **high** effort (explicit demand; native or
via `scode-harness-shellout`) with this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named findings file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
> state.

Pass the executing checkout root, PR commit range or bookmark, this goal file with any `## Decisions`, and a scratch
findings path. Resolve findings before spec-compliance review.

## Resource watchdog

Right after the resume protocol and before the first delegation, start `scode-build-goal`'s Deno `scripts/watchdog`
(resolved with `realpath`). Place its status file at `farhelm-plan-muse-model-catalog-watchdog.json` in the parent
directory of the executing checkout (never in the record directory). Watch the executing checkout root, `$HOME`, `/tmp`,
the status file's parent directory, your `/tmp/farhelm-tmp/<id>/` scratch directory, and any worktree/build directory on
another filesystem at a 60-second interval with default alert thresholds. Verify on throwaway scratch files first, run
`watchdog check` before launches and at natural boundaries, act immediately on alerts/stale states, and stop owned
monitors at close.

## Decision logging and unattended fallback

Log major decisions in `log.md` with a `DECISION` label and alternatives considered. Per `plans/AGENTS.md`, "Unattended
means no questions", never ask the maintainer anything in conversation — not even an optional question or offer. Resolve
routine forks within agreed scope and log them; block via `queue block` (`plans/.agents/executing.md`, step 10) for any
material scope expansion, weakened guarantee, or unlisted maintainer-gated spec change. Put things to know and optional
follow-ups into the final report as statements.

## Done criterion

Every PR exists as a draft, passes its Opus 5.5 high review gate and combined step-8/step-11 spec-compliance review (no
in-app wording changes are planned, so user-facing text review applies only if any user-visible wording changes), passes
validation, removes the covered `TODO.md` entry, and satisfies the latest `## Decisions` entry if any. Delivering the
report is the executor's closing step.

## Spec compliance

Governs execution-time spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) and
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change needing the maintainer is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

### Must honor

- `R-79PS0`, `R-98DHP`, `R-PZTP9`, `R-0WA5C`, `R-XB084`, `R-SBTHP` (`CONTRACT/launch-agent-options.md`): One latest
  model per family/harness, deliberate removal of obsolete IDs, retired IDs require an explicit agent and still launch
  as custom models, exact family-word matching, current models listed first.
- `R-HX6HR` (`crates/farhelm-proto/src/launch/CONTRACT.md`): `CATALOG_FAMILIES` in
  `crates/farhelm-proto/src/launcher.rs` stays an exact set-match with `CATALOG`.
- `R-X51GJ`, `R-KPES3` (`crates/farhelm-helm/src/launches/CONTRACT.md` & `INTERNALS.md`): Helm owns the released model
  catalog without probing binaries at runtime.
- `R-6HYAQ` (`CONTRACT/agent-cli-approvals.md`), `R-NZB2S` (`crates/farhelm-helm/src/launches/CONTRACT.md`): Launch
  compilation depends only on the selection, and existing Guarded Muse launches (including historical
  `muse-spark-1.3-contributor`) keep compiling identically for `yolo_guard`.
- `R-48XTJ`, `R-SMCM7` (`INTERNALS.md`): Exhaustive harness dispatch only; record maintainer confirmations in
  `spec-lore/HISTORY.md`.
- `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`): Drift tests never mutate user vendor config.

### Must change

1. **New catalog model & effort rules in `CONTRACT/harness-muse.md` (under Launch and status, mirroring `R-EJJFQ` and
   `R-MM2GQ` in `CONTRACT/harness-antigravity.md`, plus updating front-matter `scope` and recording confirmation in
   `spec-lore/HISTORY.md`) — Confirmed with maintainer (2026-12-19; mint fresh rule IDs during execution):**
   - **Current:** No rule in `CONTRACT/harness-muse.md` specifies Muse's suggested catalog models or per-model effort
     tiers, and front-matter `scope` omits model and effort choices.
   - **Planned new (rule 1, summary):**
     ``The launcher suggests three Muse models (list in detail) and accepts literal custom IDs, carried by \``--model\`
     and
     \`--reasoning-effort\`.``(Detail lists``muse-wonder-1.0``, ``muse-ember-1.1``, and ``muse-spark-1.3``with family words``wonder``, ``ember``, and ``spark``; wire ``enforced_by:``to the new``launches.rs`
     catalog tests.)
   - **Planned new (rule 2, summary):**
     `All three Muse suggestions offer minimal, low, medium, high and xhigh effort; muse-ember-1.1, custom IDs and omitted-model Muse launches also offer max.`
     (Detail gives the live rationale without a point-in-time vendor version number — Muse rejects `none` on
     `--provider meta`, gates `ultra`, offers `max` in `/effort` on Ember only, and starts cleanly without warnings when
     `--reasoning-effort max` is passed without `--model` or with custom/other models — and wires `enforced_by:` to the
     new `launches.rs` effort tests.)
   - **History (`spec-lore/HISTORY.md`, per `R-SMCM7`):** Add dated `2026-12-19` entries citing both freshly minted rule
     IDs to record the maintainer confirmation (retiring `muse-spark-1.3-contributor`, suggesting the three latest
     models without backfilling `muse-ember-1.0` / `muse-spark-1.2`, and the per-model effort tiers) and the live Muse
     Code 1.5.1 `/effort` and startup probe observations (mirroring the `2026-12-08` `R-EJJFQ` / `R-MM2GQ` entries).

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-QMPWJ`, `R-C5698`: All No (`LaunchEffort::Minimal` and `Max` already exist in
  `farhelm-proto`; no wire or stored-launch format change).
- `R-ZM4W8` (persisted state): Yes — opened `CONTRACT/launch-agent-options.md` (`R-79PS0`, `R-98DHP`, `R-XB084`) and
  `CONTRACT/templates.md`. Existing saved templates/recents naming `muse-spark-1.3-contributor` keep working as literal
  custom models on explicit `LaunchHarness::Muse` (`R-XB084`).
- Outbound connection / credential / trust / destructive action: No.
- Per-harness branch: Stays inside `launches.rs` catalog and `harness_efforts`.

## Release note

No release note needed.
