# Fix spec-for manifest routing and checker gaps

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `spec-manifest-routing`
- Dependencies: none.

## The goal

Execute the 2 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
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

1. PR 01 (`plan/spec-manifest-routing/01-spec-for-tooling-gaps`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-spec-for-tooling-gaps.md` (`review_feedback_queue/trailing-spec-for-tooling-gaps.md`)
2. PR 02 (`plan/spec-manifest-routing/02-module-manifests-under-declare`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-module-manifests-under-declare.md` (`review_feedback_queue/trailing-module-manifests-under-declare.md`)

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

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **How should the spec checker treat historical spec links inside queued review-feedback files?** Settled choice:
  Exempt individual queued feedback files from the old-spec check (keep AGENTS.md, INDEX.md, FILTER.md, and docs
  checked) Context: One of the checker fixes flags references to the archived old root specs. Eighteen still-queued
  review-feedback files intentionally reference those archived paths and will remain on main until later plans drain
  them — after this head-of-queue plan lands.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-spec-for-tooling-gaps.md`

- Outcome: `fix code`.
- Assessment: All 6 of 6 sub-items confirmed on main (04a8d5a6): (1) c15/f1: owners_of() in scripts/spec-for:1532-1536
  has no directory check, so passing an existing directory inside a mixed dir (verified live read-only:
  `python3 -B scripts/spec-for crates` exits 1 with "error: new file in mixed directory . must be claimed by a module's
  `owns` (crates)" and "-> modules none"). (2) c15/f2: old_citations() in scripts/spec-for:3159-3161 skips any mention
  whose prefix has `/` other than pure `./`/`../`, letting `spec-lore/frozen/SPEC.md` and
  `spec-lore/frozen/SPEC_impl.md` bypass Check 12 (latent gap; no live hits outside exempt paths). (3) c17/f1:
  crates/gui/farhelm-gui/CONTRACT.md:69-71 marks tests/goldens.txt as `[[bookkeeping]]`, contradicting
  scripts/spec-for:122-124 ("Test code and format fixtures are never marked, even where a test directory holds them",
  though line 123 also says "a marked list may itself live under `tests/`"). (4) c16/f1:
  NewIdTest.test_minted_ids_avoid_used_ones_and_each_other (scripts/test-spec-for.py:3401-3407) checks 50 random draws
  from 32^5 (~33.5M) against 32 used IDs (~5e-5 collision odds if both guards were deleted). (5) c16/f2:
  test_any_test_covers_the_repositorys_test_naming_conventions (scripts/test-spec-for.py:511-525) uses only
  omp-conversation.test.mjs for *-tests/, which already matches *.test.mjs. (6) c16/f3: scripts/test-spec-for.py has no
  byte-budget tests for split CONTRACT/ or INTERNALS/ directories summed across parts, root INTERNALS.md, or non-global
  product parts (ROOT_PART_BUDGET); only global part (line 2724) and single-file module specs are tested.
- Decision: Accepted Q6 per-item recommendation (`fix code`: All six gaps are straightforward, well-scoped fixes in one
  Python tool and its test suite, and fixing them keeps spec routing and structural checks trustworthy for agents.) on
  the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In scripts/spec-for, scripts/test-spec-for.py, and (if chosen)
  crates/gui/farhelm-gui/CONTRACT.md: (1) handle existing directory inputs in owners_of/resolve (either routing them or
  giving a clear directory-not-allowed error rather than the mixed-dir new-file error); (2) flag
  spec-lore/frozen/SPEC*.md citations in old_citations(); (3) either drop the [[bookkeeping]] mark on tests/goldens.txt
  or document the generated golden-list exception explicitly in scripts/spec-for; (4) inject/mock chooser randomness in
  test_minted_ids_avoid_used_ones_and_each_other to force both a used-ID hit and a duplicate; (5) add a non-.test.* file
  under a *-tests/ directory (e.g. scenarios.mjs) to test_any_test_covers_the_repositorys_test_naming_conventions; (6)
  add Check 8 byte-budget tests for a split module summing over budget across parts, root INTERNALS.md, and a non-global
  product part. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-module-manifests-under-declare.md`

- Outcome: `fix spec`.
- Assessment: Partly correct on current main (`04a8d5a68`): 42 of 43 bundled reviewer sections still have confirmed gaps
  (37 wholly open, 5 partly fixed), while 1 section is fully fixed on main. Summary of the 43 sections across three
  trailing review passes (29 original from `b2d540a8..0707b891`, 3 additions through `c077ca07`, 11 follow-ups through
  `f677bd92`): - **Fully fixed on main (1 section):** - `m10/f4`: `crates/farhelm-supervisor/src/store/CONTRACT.md` now
  declares `hosts-connection` in `implements` (fixed in `65877eaec`, #5306). - **Partly fixed on main (5 sections):** -
  `m01/f2`: `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` gained `security` in `implements` (`6e9144dd0`, #5234),
  fixing its primary claim; its secondary note that `crates/gui/farhelm-gui/src/approvals/CONTRACT.md` omits `security`
  remains open (also filed separately as `link/l22`). - `m06/f4`: `crates/farhelm-helm/src/credentials/CONTRACT.md`
  gained `crates/farhelm-helm/src/sessions` in `depends` (`15f6ee58e`, #5226); still omits
  `crates/farhelm-helm/src/tensorlake` (`credentials.rs:128,182` and `provisioning/credential_delivery.rs` still import
  `tensorlake::recipes`). - `m07/f1`: `crates/farhelm-helm/src/environment/CONTRACT.md` gained
  `crates/farhelm-helm/src/credentials` in `depends` (`15f6ee58e`, #5226); `environment` still omits `approvals`,
  `sessions`, and `session_list` (`sessions/sandbox.rs`, `environment/podman_probe.rs`), and
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md` still omits `crates/farhelm-proto` and
  `crates/farhelm-helm/src/session_list`. - `m11/f3`: `crates/farhelm-supervisor/src/service/capture/CONTRACT.md` gained
  `harness-grok` in `implements` (`65877eaec`, #5306); still omits `harness-codex` (R-WVNE3). - `p05/f2`:
  `service/capture` gained `harness-grok` (`65877eaec`, #5306), but still omits `harness-codex`, `harness-omp`,
  `harness-muse`, `harness-antigravity`, `harness-custom`; `procs/CONTRACT.md` still omits `harness-custom` and
  `harness-antigravity` (`procs/positional.rs` still has `PositionalReporter::Custom`); `launch/CONTRACT.md` and
  `service/sweep/CONTRACT.md` still omit `harness-claude`. - Note on `m12/f12`:
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md` gained
  `exports = ["crates/farhelm-supervisor/src/service/core/host_handover", "crates/farhelm-supervisor/src/service/core/host_launch"]`
  in `e527fe255` (#5247), making `host_launch` now reachable from `service/sweep`, though `service/sweep/CONTRACT.md`
  still omits `service/core`, `service/core/host_launch`, and `service/capture` from `depends`. - **Wholly open on main
  (37 sections):** - High-sensitivity `implements` / participant gaps: `m12/f11` (`service/core/host_launch/CONTRACT.md`
  lacks `environments-credentials` in `implements`, `farhelm-common` and `agent_kind` in `depends`, and
  `crates/SHARED/agent-credentials.md` lacks `host_launch` in `participants`); `m07/f3` (`helm/environment` and
  `helm/tensorlake` lack `environments-credentials` for R-JABXZ / R-CZ971); `p05/f3` (`gui/approvals`,
  `gui/session_list`, `helm/store`, `helm/preferences` lack `session-identity`); `p01/f3` (`helm/manager` and
  `gui/hosts` lack `agent-cli-approvals`; `gui/approvals` lacks `agent-cli-core`); `link/l22` (`gui/approvals` lacks
  `security`); `agents/l5` (`helm/launches` lacks `agent-cli-approvals`); `restore/r10` (`supervisor/direct_agent` lacks
  `destructive-consent`, verified `direct_agents.rs:1732-1733`); `link/l7` (`helm/sessions` lacks `security` for
  `tunnels.rs` / R-ZRGPV). - Other `implements` gaps: `m01/f4` (`farhelm-grid-model` lacks `open-url-and-tunnels` and
  `depends` on `crates/farhelm-proto`); `m09/f1` (`supervisor/launch` lacks `terminal-tabs`); `m10/f3`
  (`supervisor/hosts` lacks `session-view` for R-KXZG3); `p04/f3` (`helm/manager`, `gui/hosts`, `supervisor/service`,
  `helm/store`, `helm/provisioning` lack `environments-containers` and/or `environments-sandbox-sessions`); `p06/f4`
  (`helm/provisioning` lacks `host-operation-waits`); `p07/f2` (`gui/focus` and `gui/layers` lack
  `templates-quick-launch`); `p08/f4` (`helm/ui_channel` lacks `session-view`); `p08/f5` (`gui/layers` lacks
  `session-status-row`); `g15/f8` (`supervisor/launch`, `service/core/host_launch`, `service/core/host_handover` lack
  `direct-agents` — note `g15/f8`'s summary-vs-detail part on R-HQJ57/R-E956A is tracked separately in
  `trailing-direct-agent-spec-summary-mismatches.md`); `g22/l2` & `g23/f5` (`gui/focus`, `gui/desktop`, `gui/store` lack
  `direct-agents`); `link/l21` (`gui/layers` lacks `open-url-and-tunnels`); `retire/r5` (`helm/store` lacks
  `harness-cursor` and `depends` on `crates/farhelm-proto/src/launch`); `retire/r6` (`helm/environment` lacks `depends`
  on `helm/sessions` and `implements` `harness-cursor`); `ready/r9` (`farhelm-proto/src/direct_agent` lacks
  `sessions-restart` for R-MG4R6 / R-TK73X); `slash/l8` (`gui/layers` lacks `direct-agents`). - `depends`-only gaps:
  `m01/f3` (`gui/hosts`, `gui/focus`, `gui/desktop`, `gui/approvals`); `m03/f1` (`gui/templates`, `gui/terminal`,
  `gui/settings`, `gui/store`); `m06/f3` (`helm/launches` -> `helm/manager`); `m10/f2` (`supervisor/hosts` ->
  `farhelm-common`, `dir.rs:26`, `stop.rs:105`); `m12/f9` (`service/status` -> `launch`, `service/sweep`); `m12/f10`
  (`service/core/host_handover` -> `launch`, `host_launch`, `service/sweep`, `service/status`); `m12/f12`
  (`service/sweep` -> `service/core` / `host_launch`, `service/capture`); `m13/f2` (`farhelm-helm-client` ->
  `farhelm-proto/src/launch`); `link/l19` (`gui/approvals` -> `farhelm-input-mapping`). - Non-array / structural items:
  `m11/f2` (five hook-injection rules R-ACMZQ, R-YD5T9, R-T37C2, R-KRQ5X, R-QGPGP still sit in
  `crates/farhelm-supervisor/src/service/capture/INTERNALS.md:130-142` while their code lives in `service/core.rs` and
  `agent_kind/*.rs`); `m12/f1` (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:16-29` `[[owns]]` move claims
  for `session_hosts.rs` and `teardown.rs` still cite nonexistent `service/teardown/`); `link/l11`
  (`website/CONTRACT.md:104-105,148-149` `[[docs]]` entries for `security-model.md` and `settings.md` still omit
  `open-url-and-tunnels`). - Verification of `p05/f1` (originally unverified): `CONTRACT/harness-shells.md` R-T1YQK
  explicitly cites `crates/farhelm-supervisor/src/service/ticker.rs` tests (owned by `service/status`), confirming
  `harness-shells`; `CONTRACT/harness-opencode.md` R-ZMSBZ promises generic activity status via `service/status` +
  `agent_kind` with no OpenCode-specific code in `service/status`, making `harness-opencode` a judgment call.
  `python3 -B scripts/spec-for check --warnings` exits 0 with 0 errors and 307 warnings. Confirmed via
  `scripts/spec-for` that `host_launch.rs` still omits `environments-credentials`, `agent-credentials`, `direct-agents`,
  `farhelm-common`, and `agent_kind`.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Updating the remaining confirmed manifests, documentation
  mappings, and rule placement strengthens automated spec-compliance reviews on sensitive areas (credential delivery,
  sandbox preparation, approvals, destructive confirmations, security escaping, and hook injection) with zero runtime
  code changes. Because adding many links can enlarge routed review bundles and a few placements involve minor judgment
  calls, confirming full vs. scoped cleanup with the maintainer is worthwhile.) on the 2026-12-12 triage page
  (submission 1). Planning priority (maintainer): queue this plan at the head of the queue as much as possible so spec
  reviewers for remaining work see these fixes first.
- Completion criteria: Update the remaining confirmed manifest and spec-tree routing gaps from
  `review_feedback_queue/trailing-module-manifests-under-declare.md` (skipping entries already present on `main`:
  `m10/f4`, `m01/f2` `hosts` + `security`, `m06/f4` `credentials` + `sessions`, `m07/f1` `environment` + `credentials`,
  `m11/f3`/`p05/f2` `capture` + `harness-grok`, and `m12/f12` `service/core` `exports`): 1. Add the confirmed missing
  `implements` and `depends` entries across the ~30 affected module `CONTRACT.md` manifests (settling the minor scoping
  choices explicitly: `p05/f1` add `harness-shells` to `service/status` and decide `harness-opencode`; `retire/r6` map
  `harness-cursor` to the owning admission boundary; `m12/f12` add `service/core`, `service/core/host_launch`, and
  `service/capture` to `service/sweep`; `p08/f5` add `session-status-row` to `layers` or relocate R-A6A1B). 2. Add
  `crates/farhelm-supervisor/src/service/core/host_launch` to `crates/SHARED/agent-credentials.md` `participants`
  (`m12/f11`). 3. Relocate the five hook-injection rules (`R-ACMZQ`, `R-YD5T9`, `R-T37C2`, `R-KRQ5X`, `R-QGPGP`) from
  `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` to
  `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` and/or
  `crates/farhelm-supervisor/src/service/core/INTERNALS.md` where their implementing code lives (`m11/f2`). 4. Fix the
  two stale `[[owns]]` move-claim destinations in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` from
  `service/teardown/` to `service/sweep/` (`m12/f1`). 5. Add `open-url-and-tunnels` to the `security-model.md` and
  `settings.md` entries in `website/CONTRACT.md` (`link/l11`). 6. Run `python3 -B scripts/spec-for check`, verify
  `scripts/spec-for` routes the newly linked sensitive paths (`host_launch.rs`, `environment`, `tensorlake`,
  `direct_agents.rs`, `approvals`, `layers`, `website/CONTRACT.md`), and verify must-read bundle sizes do not regress
  past sharding limits unexpectedly. No product code changes. Remove the feedback file and its index entry.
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

The two-PR plan matches the two accepted triage outcomes cleanly with no unnecessary subsystems or duplicated
mechanisms, and PR 02's ~40 `depends` additions and 5 rule relocations pass Check 3 (visibility) and Check 8
(budgets/allowances) cleanly on `main`. However, one concrete premise contradiction blocks unattended execution of PR
01: `outcomes.md` assumed `c15/f2` (flagging `spec-lore/frozen/SPEC*.md` in `old_citations()`) had no live hits outside
exempt paths, whereas 18 remaining `review_feedback_queue/trailing-*.md` files on `main` rely on
`spec-lore/frozen/SPEC*.md` to pass `spec-for check` and are not in `OLD_CITATION_EXEMPT`. That requires a user decision
on Check 12's exemption boundary before PR 01 runs at queue head. The review also identifies the smallest coherent
choices for `c15/f1` (refuse directory inputs cleanly rather than inventing directory-routing semantics), `c17/f1`
(document the generated golden-index exception in `scripts/spec-for`'s docstring), `c16/f1` (`mock.patch.object` on
`sf.secrets.choice` instead of adding a test-only parameter), and `draft.md`'s incomplete routing command.

PR 01 (`trailing-spec-for-tooling-gaps.md`): (1) `scripts/spec-for` `owners_of()` (`:1502-1540`): reject existing
directories (`path in mapping.tree.dirs and path not in mapping.tree.paths`) before the `mixed`-dir error at `:1533`,
pointing callers to file paths, `--diff`, or `--part` (avoids duplicating file-oriented routing/triggers/claims logic);
(2) `scripts/spec-for` `old_citations()` (`:3124-3170`): stop skipping slash prefixes resolving to `FROZEN_DIR`
(`spec-lore/frozen/`) at `:3160`, paired with the chosen exemption handling for the 18 live
`review_feedback_queue/trailing-*.md` files (recommended: mirror `landed_plan_files(tree)` at `:3113-3121`); (3)
`scripts/spec-for` docstring `"Bookkeeping paths"` (`:122-124`): explicitly document the narrow generated golden-index
list exception (`tests/goldens.txt`) to match `crates/gui/farhelm-gui/CONTRACT.md:69-71` without touching that manifest
in PR 01; (4) `scripts/test-spec-for.py`: patch `sf.secrets.choice` via `mock.patch.object` (existing idiom at `:2917`)
in `NewIdTest.test_minted_ids_avoid_used_ones_and_each_other` (`:3401`) rather than adding a chooser parameter to
`new_ids()`, add `crates/farhelm-supervisor/asset-js-tests/scenarios.mjs` to
`test_any_test_covers_the_repositorys_test_naming_conventions` (`:511`), add Check 8 byte-budget tests near
`test_root_part_budget` (`:2718`) reusing `test_a_module_split_into_parts_is_capped_as_a_whole` (`:2563`) for split
`CONTRACT/`/`INTERNALS/`, root `INTERNALS.md`, and a non-global product part, plus tests for directory inputs and
`spec-lore/frozen/SPEC*.md`; remove `review_feedback_queue/trailing-spec-for-tooling-gaps.md` and its `INDEX.md` entry.
PR 02 (`trailing-module-manifests-under-declare.md`): extend existing `implements`/`depends` arrays across the ~30
confirmed `CONTRACT.md` manifests (all ~40 proposed `depends` edges verified clean under `visibility_error()` with zero
new `exports` needed; skip the 6 already-landed entries noted in `outcomes.md`; settle `p05/f1` as `harness-shells`
only, `retire/r6` on `environment/CONTRACT.md`, `m12/f12` adding `service/core`, `service/core/host_launch`, and
`service/capture` to `service/sweep`, and `p08/f5` adding `session-status-row` to `layers/CONTRACT.md`); add
`service/core/host_launch` to `crates/SHARED/agent-credentials.md` `participants`; move `R-ACMZQ` and `R-T37C2` from
`service/capture/INTERNALS.md` to `service/core/INTERNALS.md` and `R-YD5T9`, `R-KRQ5X`, `R-QGPGP` to
`agent_kind/INTERNALS.md` (all three files already have active `size`+`summary` allowances and stay over budget, and all
`enforced_by` paths are already repo-root-relative); fix the two stale `service/teardown/` move reasons in
`service/sweep/CONTRACT.md:16-29`; add `open-url-and-tunnels` to `security-model.md` and `settings.md` in
`website/CONTRACT.md`; remove `review_feedback_queue/trailing-module-manifests-under-declare.md` and its `INDEX.md`
entry; route PR 02 via `scripts/spec-for --diff <base>` rather than the partial file list in `draft.md:18`.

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
with any `## Decisions`), obtain this plan's record directory with `cargo xtask records path plan/spec-manifest-routing`
(`plans/.agents/outside-files.md`, "Files outside the repository"). Its `log.md` is this plan's working log — never
create a log file beside the checkout. Invoke the `agent-resumeable` skill on that `log.md` path. If `log.md` already
exists or open `plan/spec-manifest-routing/*` PRs exist on GitHub, read the entire log, all open
`plan/spec-manifest-routing/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against GitHub (GitHub
is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`, "Executing one
plan", step 7 before doing new work. If neither exists, this is a fresh start.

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
  on `main@origin` (or on this plan's own open `plan/spec-manifest-routing/*` PRs when resuming, after a careful rebase
  onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/spec-manifest-routing/<nn>-<short-name>` (for example `plan/spec-manifest-routing/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/spec-manifest-routing/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/spec-manifest-routing executor -m 'push <bookmark>'`), then push the
  bookmark, and log the pushed commit ID in `plan/spec-manifest-routing`'s `log.md` (`plans/.agents/executing.md`, step
  9).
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

- **Status file:** `farhelm-plan-spec-manifest-routing-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/spec-manifest-routing` record directory.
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

Log major design and implementation decisions in `plan/spec-manifest-routing`'s `log.md` as they happen with a scannable
`DECISION` label and the alternatives considered, especially choices that could reasonably have gone another way.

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

This goal is done when the linear stack of open draft `plan/spec-manifest-routing/*` PRs (open, not ready, not merged)
covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/harness-opencode.md CONTRACT/harness-shells.md crates/SHARED/agent-credentials.md crates/farhelm-helm/src/credentials/CONTRACT.md crates/farhelm-helm/src/environment/CONTRACT.md crates/farhelm-helm/src/tensorlake/CONTRACT.md crates/farhelm-supervisor/src/agent_kind/INTERNALS.md crates/farhelm-supervisor/src/service/capture/CONTRACT.md crates/farhelm-supervisor/src/service/capture/INTERNALS.md crates/farhelm-supervisor/src/service/core/CONTRACT.md crates/farhelm-supervisor/src/service/core/INTERNALS.md crates/farhelm-supervisor/src/service/sweep/CONTRACT.md crates/farhelm-supervisor/src/service/ticker.rs crates/farhelm-supervisor/src/store/CONTRACT.md crates/gui/farhelm-gui/CONTRACT.md crates/gui/farhelm-gui/src/approvals/CONTRACT.md crates/gui/farhelm-gui/src/hosts/CONTRACT.md scripts/spec-for scripts/test-spec-for.py website/CONTRACT.md
```

### Must honor

- R-3BX7G: scripts/spec-for --diff keeps firing the supervisor-wire concern trigger after PR 01's tool edits.
- R-6D400: scripts/spec-for --diff keeps firing the terminal/agent-host-wire concern trigger after PR 01's tool edits.
- R-RDJKN: scripts/spec-for --diff keeps firing the release-site-and-web concern trigger after PR 01's tool edits.
- R-ZM4W8: scripts/spec-for --diff keeps firing the persisted-state concern trigger after PR 01's tool edits.
- R-QMPWJ: scripts/spec-for --diff keeps firing the running-sessions concern trigger after PR 01's tool edits.
- R-C5698: scripts/spec-for --diff keeps firing the installer-and-updater-layout concern trigger after PR 01's tool
  edits.
- R-JABXZ: Prepared snapshots and container images remain free of Farhelm-delivered credentials and tunnels, routed via
  environment and tensorlake manifests.
- R-CZ971: Named credential resolution remains routed via environment and tensorlake manifests.
- R-HGDWZ: Environment pre-admission refusal of retired agents stays intact and routed to harness-cursor on the owning
  admission manifest(s).
- R-6HYAQ: Exact launch composition for non-YOLO classification stays intact and routed via
  crates/farhelm-helm/src/launches/CONTRACT.md.
- R-532BN: Independent same-host and fleet-wide permission switches stay intact and routed via
  crates/farhelm-helm/src/manager/CONTRACT.md.
- R-3B3G0: Single automatic start of a Stopped container stays intact and routed via
  crates/farhelm-helm/src/manager/CONTRACT.md.
- R-778KG: Container launch progress wording stays intact and routed via
  crates/farhelm-helm/src/provisioning/CONTRACT.md.
- R-RQ73C: Failed initial container launch cleanup stays intact and routed via
  crates/farhelm-helm/src/provisioning/CONTRACT.md.
- R-0Z07M: Bounded container host removal stays intact and routed via crates/farhelm-helm/src/provisioning/CONTRACT.md.
- R-QNERE: Session-owned sandbox registration and ownership stay intact and routed via
  crates/farhelm-helm/src/store/CONTRACT.md.
- R-708AY: Recording session-owned host and reserved sandbox name before billed work stays intact and routed via
  crates/farhelm-helm/src/store/CONTRACT.md.
- R-TDR5H: Saving the seal before first destruction attempt stays intact and routed via
  crates/farhelm-helm/src/store/CONTRACT.md.
- R-H2AN6: Refusing malformed bare session IDs stays intact and routed via crates/farhelm-helm/src/store/CONTRACT.md.
- R-KNJ10: Entry UUID lifetime across host re-adds stays intact and routed via
  crates/farhelm-helm/src/store/CONTRACT.md.
- R-MG4R6: RESTART_SEPARATOR constant and direct-agent stream schema remain unchanged while adding sessions-restart
  routing.
- R-VZT7S: Tunnel consent and native-route rules remain unchanged while adding security routing on
  crates/farhelm-helm/src/sessions/CONTRACT.md.
- R-STXSN (INTERNALS.md): Keep observable product promises authoritative; manifest and rule-relocation edits must not
  silently change product behavior.
- R-JZ3D1 (INTERNALS.md): Keep scripts/spec-for within single-user-machine development-tooling assumptions.
- R-6HKFY (INTERNALS.md): Keep scripts/spec-for and scripts/test-spec-for.py within one-run-per-checkout assumptions.
- R-3BX7G (INTERNALS.md): Preserve scripts/spec-for --diff firing the supervisor-wire concern trigger.
- R-6D400 (INTERNALS.md): Preserve scripts/spec-for --diff firing the terminal- and agent-host-wire concern trigger.
- R-RDJKN (INTERNALS.md): Preserve scripts/spec-for --diff firing the release-site-and-web concern trigger.
- R-ZM4W8 (INTERNALS.md): Preserve scripts/spec-for --diff firing the persisted-state concern trigger.
- R-QMPWJ (INTERNALS.md): Preserve scripts/spec-for --diff firing the running-sessions concern trigger.
- R-C5698 (INTERNALS.md): Preserve scripts/spec-for --diff firing the installer-and-updater-layout concern trigger.
- R-A6A1B (CONTRACT/session-status-row.md): Keep in CONTRACT/session-status-row.md (satisfy p08/f5 by adding
  session-status-row to layers/CONTRACT.md).
- R-ZXCRA (CONTRACT/session-status-row.md): Preserve blocked-session waiting-sound routing to session-status-row via
  layers/CONTRACT.md.
- R-ZMSBZ (CONTRACT/harness-opencode.md): Preserve OpenCode generic activity status promise unchanged.
- R-ACMZQ (crates/farhelm-supervisor/src/service/capture/INTERNALS.md -> service/core/INTERNALS.md): Preserve rule ID,
  meaning, and enforced_by verbatim across relocation.
- R-YD5T9 (crates/farhelm-supervisor/src/service/capture/INTERNALS.md -> agent_kind/INTERNALS.md): Preserve rule ID,
  meaning, and enforced_by verbatim across relocation.
- R-T37C2 (crates/farhelm-supervisor/src/service/capture/INTERNALS.md -> service/core/INTERNALS.md): Preserve rule ID,
  meaning, and enforced_by verbatim across relocation.
- R-KRQ5X (crates/farhelm-supervisor/src/service/capture/INTERNALS.md -> agent_kind/INTERNALS.md): Preserve rule ID,
  meaning, and enforced_by verbatim across relocation.
- R-QGPGP (crates/farhelm-supervisor/src/service/capture/INTERNALS.md -> agent_kind/INTERNALS.md): Preserve rule ID,
  meaning, and enforced_by verbatim across relocation.
- R-TNYV2 (crates/farhelm-supervisor/src/service/capture/INTERNALS.md -> agent_kind/INTERNALS.md): Preserve rule ID and
  meaning verbatim if relocated with the hook-injection section.
- R-W4C4Z (crates/farhelm-supervisor/src/service/capture/INTERNALS.md -> agent_kind/INTERNALS.md): Preserve rule ID and
  meaning verbatim if relocated with the hook-injection section.
- R-Q5FB2 (crates/SHARED/agent-credentials.md): Preserve the 0600 1 MiB agent-credentials contract when adding
  host_launch to participants.
- R-EAJ19 (crates/SHARED/agent-credentials.md): Preserve the 0600 github-token contract when adding host_launch to
  participants.
- R-EWAC4 (crates/SHARED/agent-credentials.md): Preserve the supervisor token-reader contract when adding host_launch to
  participants.
- R-7TQEK (crates/SHARED/agent-credentials.md): Preserve keeping the GitHub token out of launch descriptions and host
  argv/env.
- R-STXSN (INTERNALS.md): Keep product parts authoritative; do not edit product parts to resolve manifest routing gaps.
- R-JZ3D1 (INTERNALS.md): Keep scripts/spec-for and scripts/test-spec-for.py within single-user development tooling
  norms.
- R-6HKFY (INTERNALS.md): Keep scripts/spec-for within single-run-per-checkout tooling norms.
- R-ZXHK1 (crates/gui/farhelm-gui/src/components/CONTRACT.md): Preserve golden-screenshot verification coverage for
  crates/gui/farhelm-gui/tests/goldens.txt.
- R-07RYQ (CONTRACT/security.md): Preserve escaping obligations routed to GUI approvals and hosts.
- R-ZTSHZ (CONTRACT/security.md): Preserve compared-identity visibility obligations routed to GUI approvals and hosts.
- R-B9RH8 (crates/gui/farhelm-gui/src/approvals/CONTRACT.md): Preserve raw-reference copy/display rules when updating
  approvals manifest edges.
- R-4PRNS (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Preserve raised tunnel-warning visibility rules when updating
  layers manifest edges.
- R-JTDP4 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Preserve tunnel-warning veil layering when updating layers
  manifest edges.
- R-JARBF (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Preserve direct-agent slash-menu popover clamping rules when
  updating layers manifest edges.
- R-X9JFN (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Preserve never-focus popover behavior for direct-agent slash
  menus.
- R-QHC43 (CONTRACT/direct-agents.md): Preserve direct-agent slash-menu placement contract when routing layers to
  direct-agents.
- R-X7A0R (CONTRACT/direct-agents.md): Preserve Welcome-pane experimental-agent omission when routing desktop to
  direct-agents.
- R-T1YQK (CONTRACT/harness-shells.md): Preserve shell activity sampling behavior when routing service/status to
  harness-shells.
- R-WQSFF (CONTRACT/harness-cursor.md): Preserve saved Cursor readability when routing helm/store and helm/environment
  to harness-cursor.
- R-51X61 (crates/gui/farhelm-gui/src/store/CONTRACT.md): Preserve focus-coordinator moved-on gating when adding focus
  to store depends.

### Must change

None. No spec rule edits are planned for this plan.

### Planning spec-compliance findings carried into execution

- In the written goal file for PR 02, explicitly settle the retire/r6 scoping choice from outcomes.md by adding
  "harness-cursor" to crates/farhelm-helm/src/environment/CONTRACT.md (which owns R-HGDWZ and sessions/sandbox.rs) and
  crates/farhelm-helm/src/tensorlake/CONTRACT.md (while provisioning/tensorlake_add.rs remains claimed there).
- Update the goal file's ## Spec-for routing commands to include the 7 edited shard-1 CONTRACT.md manifests omitted from
  draft.md (crates/farhelm-helm/src/{launches,manager,provisioning,sessions,store,ui_channel}/CONTRACT.md and
  crates/farhelm-proto/src/direct_agent/CONTRACT.md) so step-7 blast-radius routing covers every edited manifest
  directly.
- p08/f5 (CONTRACT/session-status-row.md R-A6A1B, R-ZXCRA): commit explicitly in the goal file to adding
  "session-status-row" to crates/gui/farhelm-gui/src/layers/CONTRACT.md instead of relocating R-A6A1B out of
  CONTRACT/session-status-row.md (relocating R-A6A1B would touch a root product part unnecessarily and still leave
  R-ZXCRA unrouted).
- m11/f2 (crates/farhelm-supervisor/src/service/capture/INTERNALS.md): pin the exact relocation destinations (R-ACMZQ,
  R-T37C2 -> service/core/INTERNALS.md; R-YD5T9, R-KRQ5X, R-QGPGP -> agent_kind/INTERNALS.md), co-relocate sibling
  hook-injection rules R-TNYV2 and R-W4C4Z to agent_kind/INTERNALS.md rather than stranding them in service/capture,
  keep all rule IDs and enforced_by paths verbatim (leaving frozen spec-lore/ledger/ untouched), and update
  service/capture/INTERNALS.md:4 and service/capture/CONTRACT.md:39,44 allowance prose.
- Settle remaining author-owned scoping choices in the goal file: for p05/f1, add "harness-shells" to
  crates/farhelm-supervisor/src/service/status/CONTRACT.md and omit "harness-opencode" (recording why: service/status
  has no OpenCode-specific logic and already implements agent-integration); for PR 01 sub-items 1 and 3, pick explicit
  behavior for existing directory inputs and tests/goldens.txt [[bookkeeping]].
- Add the eight omitted edited shard-2 supervisor CONTRACT.md paths (service/core/host_launch,
  service/core/host_handover, launch, hosts, procs, service, service/status, direct_agent) to the goal file's
  scripts/spec-for routing command.
- Update the goal file's scripts/spec-for routing path list to include all ~32 edited module manifests (adding the 26
  omitted CONTRACT.md files, including unrouted crates/farhelm-helm/src/preferences/CONTRACT.md) and remove the 4
  unedited paths (CONTRACT/harness-opencode.md, CONTRACT/harness-shells.md,
  crates/farhelm-supervisor/src/service/ticker.rs, and already-fixed crates/farhelm-supervisor/src/store/CONTRACT.md).
- Settle p08/f5 on the manifest-only option in the goal file: add "session-status-row" to
  crates/gui/farhelm-gui/src/layers/CONTRACT.md implements and do NOT relocate R-A6A1B out of
  CONTRACT/session-status-row.md (keeps all root product parts untouched and also covers layers-owned R-ZXCRA tests and
  notices_bell.rs).
- Settle c17/f1 in the goal file by dropping [[bookkeeping]] on crates/gui/farhelm-gui/tests/goldens.txt in
  crates/gui/farhelm-gui/CONTRACT.md rather than adding a docstring exception in scripts/spec-for, because
  components/CONTRACT.md R-ZXHK1 explicitly names tests/goldens.txt as verifying component and dialog-frame golden
  screenshots (refuting the mark's "no rule governs its lines" reason).
- Explicitly settle the remaining minor execution choices in the goal file: c15/f1 (route existing directory inputs vs
  return a clear directory-not-allowed usage error), p05/f1 (add "harness-shells" to service/status/CONTRACT.md and
  decide whether to also add "harness-opencode"), and retire/r6 (add helm/sessions to environment/CONTRACT.md depends
  and assign "harness-cursor" to environment/CONTRACT.md and/or tensorlake/CONTRACT.md).
- For m11/f2 rule relocations (R-ACMZQ, R-YD5T9, R-T37C2, R-KRQ5X, R-QGPGP from service/capture/INTERNALS.md to
  agent_kind/INTERNALS.md and/or service/core/INTERNALS.md): preserve IDs and texts verbatim without adding retired:
  entries in capture/HISTORY.md, update [[allowance]] reason counts/summaries in capture/CONTRACT.md,
  agent_kind/CONTRACT.md, and service/core/CONTRACT.md so spec-for check reports no stale allowance, and decide whether
  the two remaining rules under capture/INTERNALS.md's Hook injection section (R-TNYV2, R-W4C4Z) move with them or stay
  under an accurate heading.
- In PR 02, run python3 -B scripts/spec-for check and verify must-read bundle sizes on the newly linked sensitive paths
  (host_launch.rs, environment, tensorlake, direct_agents.rs, approvals, layers, website/CONTRACT.md) per outcomes.md
  criterion 6, and ensure both PRs remove their review_feedback_queue/ files and index entries.

### Concern checklist answers

- **R-3BX7G (supervisor wire): Does it change what an older or newer helm or supervisor sends or accepts?:** no — no
  changes to farhelm-proto, wire messages, framing, hello, grid/direct-agent streams, or stored launches.
- **R-6D400 (terminal and agent host wire): Does it change what a running terminal or agent host, its client tag, hello
  negotiation, adoption/replay, or stored snapshot/checkpoint means?:** no — no changes to terminal-host or agent-host
  wire frames, client tags, hello negotiation, adoption/replay, or stored snapshots/checkpoints.
- **R-RDJKN (release site and web): Does it change what the app or helm fetches from get.farhelm.io or farhelm.io, or
  what the feedback endpoint accepts?:** no — no changes to what the app or helm fetches from get.farhelm.io or
  farhelm.io or to the feedback endpoint (website/CONTRACT.md only adds open-url-and-tunnels to two existing [[docs]]
  entries).
- **R-ZM4W8 (persisted state): Does it change what survives a restart, or what an older or newer build reads back?:** no
  — no changes to schemas, file formats, state-directory layouts, stored data meanings, or defaults.
- **R-QMPWJ (running sessions): Could a session started by an older farhelm, or a resumed conversation, hand this build
  something it no longer accepts, or reach a path this change moves or deletes?:** no — no changes to what an older
  session or resumed conversation hands to a new build, and no paths moved or deleted.
- **R-C5698 (installer and updater layout): Does it change what the installer writes, what the updater or uninstall
  reads, what a release publishes, or what an older installer or app expects to find?:** no — no changes to installer
  writes, updater/uninstall reads, release artifacts, or Mac bundle layout.
- **Does it change what an older or newer component sees: wire message, protocol version, persisted row/file format,
  field meaning/default, or snapshot fixture?:** no — maintainer tooling (scripts/spec-for, scripts/test-spec-for.py)
  and spec-tree manifests only.
- **Does it change what survives a restart of the helm, supervisor or desktop app, or what a running session needs after
  an update?:** no — zero runtime code changes.
- **Does it change the installer's or updater's layout, the Mac bundle, or what the release site serves?:** no — none
  touched.
- **Does it change the CLI surface agents are taught, or what an agent sees in its terminal?:** no — none touched.
- **Does it add an outbound connection, a credential flow, a trust decision or a destructive action?:** no — PR 02 only
  adds missing spec-routing links to existing credential, approval, and security contracts with no runtime behavior
  changes.
- **Does it add a per-harness or per-provider branch outside the places AGENTS.md Code rules names?:** no — no Rust
  product code changes.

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
