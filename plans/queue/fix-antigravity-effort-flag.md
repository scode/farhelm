# Goal: Update Antigravity model catalog and document bare `--effort` caveat (`fix-antigravity-effort-flag`)

## Source and intent

Original `TODO.md` entry (`## Immediate`):

> **Fix unsupported `--effort` flag warning on Antigravity sessions with high reasoning level.** Chose high reasoning
> level with an Antigravity session and it seems like it is being passed an argument it doesn't support for the model.
> On Antigravity CLI 1.5.27 with `Gemini 4 Neon (High)`, it prints:
> `Warning: --effort is not supported for the current model. Ignoring the flag.`

Additional instruction from the maintainer when selecting this entry:

> During planning, investigate what's actually going on. Is it that the flag is just incorrectly named? Is it that some
> models don't support explicit effort choices, which seems weird? What is actually going on here?

### Planning investigation findings (verified live on `agy 1.5.27`)

- `--effort` is **not** misnamed (`--effort <none|low|medium|high|xhigh|max>`), and `gemini-4-neon` **does** support
  `low`, `medium`, `high`, and `xhigh` (`agy --model gemini-4-neon --effort high` runs cleanly with zero warning).
- The exact warning `Warning: --effort is not supported for the current model. Ignoring the flag.` is only reachable in
  `agy 1.5.27` when `--model` is omitted (Model left on Default, so Farhelm runs bare `agy --effort <level>`), from
  either of two upstream causes: (1) an upstream `agy` startup initialization race where an internal model-config lookup
  cancels before OAuth/`fetchAvailableModels` finishes, printing the warning even though `agy` applies the requested
  effort once models load; or (2) `agy`'s saved model being one of its three Orchestrator models (which reject
  `--effort` while displaying `Gemini 4 Neon (High)` in the status line when planner and executor match).
- The investigation also uncovered a real Farhelm bug on `agy 1.5.27`: Farhelm's launcher catalog still suggests
  `gemini-4-argon` and `gemini-3.8-flash` (and the Antigravity drift tests pin `gemini-3.8-flash`), both of which
  `agy 1.5.27` rejects as unrecognized. Current `agy 1.5.27` Gemini models are `gemini-4-neon` (`low–xhigh`),
  `gemini-4-carbon` (`low–high`), and `gemini-4-hydrogen` (`low–xhigh`).

### Goal and acceptance criteria

Keep `--effort` allowed when Antigravity's Model is left on Default, refresh Farhelm's Antigravity catalog and drift
tests for `agy`'s current Gemini models, and document the bare-`--effort` upstream caveat in the Antigravity spec and
docs — all in one PR.

Done when:

1. `crates/farhelm-helm/src/launches.rs` suggests `gemini-4-neon` (`low–xhigh`), `gemini-4-carbon` (`low–high`), and
   `gemini-4-hydrogen` (`low–xhigh`) for Antigravity, with obsolete `gemini-4-argon` and `gemini-3.8-flash` removed.
2. `CATALOG_FAMILIES` in `crates/farhelm-proto/src/launcher.rs` adds `"carbon"` and removes `"argon"` and `"flash"`
   (`R-HX6HR`), passing `catalog_families_match_the_launchers_reserved_words` and
   `each_catalog_family_has_one_latest_per_harness`.
3. Antigravity's drift profile (`crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`), pinned outside argv
   (`drift/persistent_hooks.rs`), and dead `"flash"` entry (`drift/reasoning_effort.rs`) use `gemini-4-hydrogen` instead
   of removed `gemini-3.8-flash`.
4. `CONTRACT/harness-antigravity.md` carries the approved updates to `R-EJJFQ` and `R-MM2GQ` plus the approved
   bare-`--effort` accepted-gap rule (with the `agy 1.5.27` vendor observation recorded in `spec-lore/HISTORY.md`, not
   in live rule text).
5. `website/src/content/docs/docs/agents/antigravity.md` has one bullet under `## Gotchas and quirks` explaining the
   bare-`--effort` caveat (without duplicating a model-ID list in website prose).
6. The `## Immediate` TODO entry is removed and a changelog fragment is added under `releasing/changelog.d/`.

## Requirement sources and settled decisions

1. **Maintainer request and settled decisions** (do not silently reverse):
   - **Direction (Option A):** Keep `--effort` allowed when Model is left on Default; update the Antigravity catalog and
     drift profile, and document the bare-`--effort` caveat in spec and docs.
   - **Catalog membership (Gemini-only):** Suggest `gemini-4-neon`, `gemini-4-carbon`, and `gemini-4-hydrogen`;
     deliberately remove obsolete `gemini-4-argon` and `gemini-3.8-flash` per `R-79PS0` (do not add `claude-opus-5-5` or
     `claude-sonnet-5-5`, which would collide with Claude catalog ownership under `R-0WA5C`/`R-98DHP`/`R-PZTP9`).
   - **Product rule updates:** Approved wording for `R-EJJFQ`, `R-MM2GQ`, and the new bare-`--effort` accepted-gap rule
     in `CONTRACT/harness-antigravity.md` (exact text in `## Spec compliance`), landed in the same PR as the catalog
     change so `R-EJJFQ`/`R-MM2GQ` are never stale.
   - **Review gate:** Fresh-context Opus 5.5 agent at high effort with the general review charter below.
2. **Binding repository constraints:**
   - `AGENTS.md` ("The live install is off-limits", "Code rules", "Conventional Commits", "Changelog fragments",
     "TODO.md and FLAKES.md", "Tests and validation"), `plans/AGENTS.md` ("Unattended means no questions", "Public-repo
     hygiene", "Editing rules"), `plans/.agents/executing.md` ("Executing one plan"),
     `.agents/spec-compliance-review.md`, `.agents/validation.md`, `.agents/test-evidence.md`,
     `.agents/test-authoring.md` (supply verbatim to the reviewer since tests change), `website/AGENTS.md` (incidental
     docs edit starts no preview server and names the changed page), and `R-HX6HR` / `R-79PS0` / `R-KPES3` / `R-0MJYJ` /
     `R-J5SR4`.
3. **Planner-proposed implementation choices:**
   - Single PR combining catalog, `CATALOG_FAMILIES`, drift profile/test updates, `CONTRACT/harness-antigravity.md`,
     `spec-lore/HISTORY.md`, `website/src/content/docs/docs/agents/antigravity.md`, changelog fragment, and `TODO.md`.
   - Leave line 9 of `website/src/content/docs/docs/agents/antigravity.md` ("pick a Gemini model and effort") untouched
     rather than duplicating model IDs in docs prose.

## Implementation outline

Existing mechanisms reused (zero new mechanisms or subsystems):

- `CATALOG` in `crates/farhelm-helm/src/launches.rs` and `CATALOG_FAMILIES` in `crates/farhelm-proto/src/launcher.rs`
  (`R-HX6HR`).
- `drift/mod.rs::profile()` and `drift/persistent_hooks.rs::the_outside_argv_is_the_vendors_own_launch`.
- Existing unit tests `antigravity_catalog_and_compiler_preserve_model_effort_and_conversation`,
  `catalog_families_match_the_launchers_reserved_words`, `each_catalog_family_has_one_latest_per_harness`, and
  `a_retired_catalog_model_requires_an_explicit_agent`.

### Single PR — `plan/fix-antigravity-effort-flag/01-antigravity-catalog-and-effort-caveat`

- `crates/farhelm-helm/src/launches.rs`:
  - Remove `gemini-4-argon` and `gemini-3.8-flash` from `CATALOG`.
  - Add `gemini-4-carbon` (`family: "carbon"`, `latest: true`, `ANTIGRAVITY_EFFORTS_THROUGH_HIGH`).
  - Update `antigravity_catalog_and_compiler_preserve_model_effort_and_conversation` to assert the 3-model Gemini
    catalog (`gemini-4-neon` with `xhigh`, `gemini-4-carbon` accepting `Low`/`Medium`/`High` and rejecting `Xhigh`,
    `gemini-4-hydrogen` with `xhigh`) and that `model: None, effort: Some(High)` compiles to `--effort high` without
    `--model` (no need to duplicate `a_retired_catalog_model_requires_an_explicit_agent`'s template scaffolding).
- `crates/farhelm-proto/src/launcher.rs`:
  - Update `CATALOG_FAMILIES`: add `"carbon"`, remove `"argon"` and `"flash"`.
- `crates/farhelm/tests/e2e/real_agent_capture/drift/{mod.rs,persistent_hooks.rs,reasoning_effort.rs}`:
  - Update Antigravity's drift profile model (`drift/mod.rs`) and pinned outside argv (`drift/persistent_hooks.rs`) from
    `"gemini-3.8-flash"` to `"gemini-4-hydrogen"`.
  - Remove dead `"flash"` from `boundary_choices` in `drift/reasoning_effort.rs`.
- `CONTRACT/harness-antigravity.md` and `spec-lore/HISTORY.md`:
  - Update `R-EJJFQ` and `R-MM2GQ` and add the approved bare-`--effort` accepted-gap rule under `Launch choices` (do not
    embed vendor version numbers or upstream Go file/line references in the live rule text).
  - Record the `agy 1.5.27` verification observation in `spec-lore/HISTORY.md` citing the newly minted rule ID.
- `website/src/content/docs/docs/agents/antigravity.md`:
  - Add one bullet under `## Gotchas and quirks` explaining that setting reasoning effort without picking an explicit
    model relies on `agy`'s saved model and can trigger an upstream startup warning or refusal when the saved model is
    an Orchestrator, and that choosing a model explicitly avoids both. Leave line 9 untouched (do not enumerate model
    IDs).
- `releasing/changelog.d/<mnemonic>.md` and `TODO.md`:
  - Add a normal changelog fragment (for the folded full list; `## Release note` suppresses a highlight) and remove the
    `## Immediate` TODO entry.

## Scope reassessment

Before implementing a substantial departure from the outline above — or after repeated corrective reviews of the same
component — run a fresh-context review at the executing session's own model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure. Apply the unattended
decision boundary below.

## Checkout, resume protocol, execution mode, and watchdog

### Checkout check (first action)

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. Confirm that one of its remotes points at GitHub repository `scode/farhelm` (comparing
host, owner, and name, SSH or HTTPS, with or without `.git`). If not, stop before the resume protocol, write nothing
(the log included), and report the error. All repository paths in this file are relative to that checkout's root.

### Resume protocol

Right after the checkout check, resolve the plan's record directory with
`cargo xtask records path plan/fix-antigravity-effort-flag` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log. Invoke the `agent-resumeable` skill with that resolved `log.md` path: if
`log.md` already exists, read all of it, cross-check against GitHub (`plan/fix-antigravity-effort-flag/*` PRs are
authoritative for what was pushed) and local jj state, and run the resume check (`plans/.agents/executing.md`,
"Executing one plan", step 7); if it does not exist, this is a fresh start.

### Execution mode

Explicit **no-workhorse mode** (if `scode-galaxy-brain` is active, this goal file is the express instruction to stop
it):

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than its own, and
  never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point.
- Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
  costing quality (launch via native sub-agent or `$scode-harness-shellout`).
- Exempt from any no-delegation rule: the per-PR review gate (demanded model/effort below), the scope reassessment
  review (executing session's own model and effort), and every fresh-context read-only native sub-agent required by
  `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, and spec-compliance reviews).

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` resource watchdog (script
at `scripts/watchdog` inside the `scode-build-goal` skill directory, resolved with `realpath` at run time; requires
`deno` — without `deno`, launches pause as a dead monitor). Put its status file at
`farhelm-plan-fix-antigravity-effort-flag-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files", never inside the `plan/fix-antigravity-effort-flag` record directory). Watch
the executing checkout root, home directory, `/tmp`, parent directory holding the status file, executing session's
scratch directory, and any worktree/build directory on another filesystem, at a 60-second interval with default alert
thresholds (filesystem under 5 GiB free, or under a quarter if smaller than 20 GiB, or under 10% while under 20 GiB;
memory including cgroup limit under 10% available while under 4 GiB). Verify the mechanism on throwaway `--interval 5`
status files in the scratch directory before arming the real monitors (Claude Code paired Monitors, Codex
`skillette-codex-wake-on-exit`, or background fallback with `check` before launches/boundaries), act on `ALERT`/`WORSE`/
`STALE`/`ERROR`, reconcile any earlier session's sampler on resume, log handles/paths/mechanism, and stop owned monitors
at close.

## PR discipline, validation, and review gate

- **Stack and bookmarks:** Base on `main@origin` (or the plan's own open PR on resume, per `plans/.agents/executing.md`,
  step 6), never on another plan's PRs. Use `jjstack` with bookmark
  `plan/fix-antigravity-effort-flag/01-antigravity-catalog-and-effort-caveat`. Keep the PR as a draft; never mark ready
  and never merge. Restructure commits instead of stacking corrections on top. Never edit anything under `plans/`.
  Follow the `queue status` claim-id fence before every bookmark push (`plans/.agents/executing.md`, step 9).
- **Conventions:** Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests
  and validation"), `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` (supplying
  `.agents/test-authoring.md` verbatim to the reviewer). Run `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format`, `dprint check`, `python -B scripts/check-test-sleeps.py`, and targeted
  `farhelm-helm` / `farhelm-proto` / `farhelm` unit tests (including `the_outside_argv_is_the_vendors_own_launch` and
  `catalog_families_match_the_launchers_reserved_words`) through `python3 scripts/record-test-run.py`. Do not run opt-in
  live vendor drift tests that spend real vendor turns (`AGENTS.md`, "Flows" — "Real agent tests").
- **Review gate (explicit demand):** Before finishing the PR, launch a fresh-context **Opus 5.5** reviewer at **high**
  effort (natively or via `$scode-harness-shellout`; do not hardcode a launch command) with no other context besides the
  repo root, commit range/bookmark, private findings file in the executor's scratch directory,
  `.agents/test-authoring.md` verbatim, and this charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address what it finds before moving on.

## Decision logging, unattended fallback, and done criterion

- Log consequential implementation decisions in the working log with a scannable `DECISION` label and the alternatives
  considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no direct
  questions, no harness question tool, no optional menus or offers. Decide routine implementation forks within agreed
  scope and log them as `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or
  unlisted rule change that needs the maintainer blocks per `plans/.agents/executing.md`, "Executing one plan", step 10.
  Things the maintainer should know and optional follow-ups go into the delivery report as statements.
- **Done criterion:** The PR exists as a draft on `plan/fix-antigravity-effort-flag/*` and has passed its Opus 5.5 high
  review gate, the execution-time spec-compliance reviews pass with no unresolved findings, and the latest
  `## Decisions` entry (if any) is satisfied. Delivering the report is the executor's closing step
  (`plans/.agents/executing.md`, step 11), not part of this goal.

## Spec compliance

Run the execution-time spec-compliance review (`.agents/spec-compliance-review.md`) per `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11: before the push carrying the spec edit and on the whole stack before delivery. Any
rule change not listed below that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
maintainer") is a block (step 10).

### Must honor

- `crates/farhelm-proto/src/launch/CONTRACT.md`: `R-HX6HR` (`CATALOG_FAMILIES` adds `"carbon"`, removes `"argon"` and
  `"flash"`), `R-0MJYJ`, `R-AZKKN`, `R-53JY9`, `R-TZYXB`, `R-Q9RWS`, `R-5EZHH`, `R-Q543M`.
- `CONTRACT/launch-agent-options.md`: `R-79PS0`, `R-65SFS`, `R-GGZXH`, `R-KRCHY`, `R-N4N6K`, `R-98DHP`, `R-PZTP9`,
  `R-0WA5C`, `R-XB084`, `R-58YZZ`, `R-SBTHP`, `R-8RFZD`, `R-EGCND`, `R-T8V44`.
- `crates/farhelm-helm/src/launches/CONTRACT.md` & `INTERNALS.md`: `R-X51GJ`, `R-NZB2S`, `R-DHX8N`, `R-TQZ9Q`,
  `R-YPZ4N`, `R-KPES3`, `R-T25SQ`.
- `CONTRACT/launcher-composer.md`: `R-5N5HH`; `CONTRACT/agent-cli-launch.md`: `R-CYK8Y`; `CONTRACT/session-creation.md`:
  `R-DMGBE`; `CONTRACT/sessions-lifecycle.md`: `R-QK6P5`, `R-EFS5P`, `R-YXP5M`.
- `CONTRACT/agent-integration.md`: `R-J5SR4`.
- `crates/farhelm/INTERNALS.md`: `R-J8PDG`, `R-TX2BM`, `R-7241Y`.
- `crates/gui/farhelm-gui/src/launcher/CONTRACT.md`: `R-6S398`.
- `INTERNALS.md`: `R-48XTJ`, `R-STXSN`; `CONTRACT/global.md`: `R-765KA`, `R-EF0DR`; `crates/INTERNALS.md`: `R-WKWRY`.

### Must change

All three changes below live in `CONTRACT/harness-antigravity.md`, were explicitly approved by the maintainer on the
planning questions page, and land in the single PR alongside the catalog change:

1. **`R-EJJFQ`** (`CONTRACT/harness-antigravity.md`):
   - Current: Summary:
     `Antigravity runs the agy CLI; the launcher suggests four Gemini models (list in detail) and accepts literal custom IDs, carried by --model and --effort.`
     Detail: `The launcher suggests gemini-4-neon, gemini-4-argon, gemini-4-hydrogen and gemini-3.8-flash.`
   - Approved: Summary:
     `Antigravity runs the agy CLI; the launcher suggests three Gemini models (list in detail) and accepts literal custom IDs, carried by --model and --effort.`
     Detail: `The launcher suggests gemini-4-neon, gemini-4-carbon and gemini-4-hydrogen.`
2. **`R-MM2GQ`** (`CONTRACT/harness-antigravity.md`):
   - Current:
     `All four Antigravity suggestions offer low, medium and high effort; Neon, Hydrogen and custom IDs also offer xhigh.`
   - Approved:
     `All three Antigravity suggestions offer low, medium and high effort; Neon, Hydrogen and custom IDs also offer xhigh.`
3. **New accepted-gap rule (`CONTRACT/harness-antigravity.md`, under `Launch choices`):**
   - Current: no current rule.
   - Approved summary:
     `Passing --effort without an explicit --model relies on Antigravity's saved model and may trigger an upstream startup warning or a refusal when the saved model does not accept effort; choosing an explicit model avoids both (accepted gap).`
   - Detail explains the user-visible behavior without vendor version numbers or upstream Go file/line references;
     record the `agy 1.5.27` observation in `spec-lore/HISTORY.md` citing the newly minted rule ID.

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire):** No.
- **`R-6D400` (terminal host wire):** No.
- **`R-RDJKN` (release site and web):** No — only static docs page `website/src/content/docs/docs/agents/antigravity.md`
  changes.
- **`R-ZM4W8` (persisted state):** Yes (narrow behavioral shift on stored model-only templates; opened
  `crates/farhelm-helm/src/store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/launch-agent-options.md`, `CONTRACT/templates.md`, and `crates/farhelm-proto/src/launch/CONTRACT.md`). No
  schema or format changes; retired IDs stop auto-selecting Antigravity in model-only templates (`R-98DHP`, `R-5EZHH`)
  while explicit Antigravity selections continue compiling as custom IDs (`R-EJJFQ`, `R-XB084`).
- **`R-QMPWJ` (running sessions):** No — stored launches keep their saved argv verbatim (`R-Q543M`, `R-T8V44`).
- **`R-C5698` (installer and updater layout):** No.
- **Path-independent checklist:** Wire/persisted/snapshot: No for wire/format/fixtures; narrow Yes for
  `GET /api/launch-catalog` membership and `CATALOG_FAMILIES` (opened `crates/farhelm-helm/src/launches/CONTRACT.md`,
  `crates/farhelm-proto/src/launch/CONTRACT.md`, `CONTRACT/launch-agent-options.md`). Restart survival: No.
  Installer/updater/release site: No. Taught CLI / terminal view: No. Outbound connection / credential / trust /
  destructive action: No. Ad-hoc per-harness branch: No.

## Release note

No release note needed.
