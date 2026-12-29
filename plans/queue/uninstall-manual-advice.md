# Plan: Qualify manual uninstall deletion advice and verify Antigravity hook folders

Execute the three related `fix spec+code` uninstall-advice triage outcomes from `TRIAGE_OUTCOMES.md`
(`linux-manual-neighbor-removal.md`, `dedicated-hook-receipt-check.md`, and
`trailing-manual-uninstall-says-delete-preview.md`) as one linear stack of three draft PRs (one PR per outcome, in
`TRIAGE_OUTCOMES.md` ledger order), following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage
outcomes".

## Checkout

This goal runs inside a checkout of `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace containing
the executing session's working directory (a `.git` file counts as well as a `.git` directory or `.jj` directory). That
is the innermost checkout; never fall back to an enclosing checkout if the nearest one fails.

Before doing anything else, verify that a remote of that nearest checkout points at `scode/farhelm` (comparing host,
owner, and repository name; SSH and HTTPS URLs match, with or without `.git`). If it does not, stop before the resume
protocol, write nothing (including the log), and tell the caller to run from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by running
`cargo xtask records path plan/uninstall-manual-advice` from the checkout root (`plans/.agents/outside-files.md`, "Files
outside the repository"). The working log is `log.md` in the directory that command prints.

Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already exists, read it in full and cross-check
it against reality (VCS state, open `plan/uninstall-manual-advice/*` PRs on GitHub, and any `## Decisions` entries in
this plan file, per `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over. If `log.md`
does not exist, this is a fresh start.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the user's instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed when they will finish the work sooner without costing quality, at your
  judgment. Concurrent sub-agents that would otherwise conflict may run in separate worktrees or jj workspaces whose
  results you merge back; you still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the exact model and effort demanded under `## Review gate` below (`opus` at `high`
  effort). Any scope reassessment runs at your own model and effort. When a demanded model is not available as a native
  sub-agent type, launch it through `scode-harness-shellout`.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the whole-stack spec-compliance review at step 11, and the step 11 user-facing text review) are
  exempt from any delegation restriction and are never routed through galaxy-brain.

## Resource watchdog

Right after the resume protocol and before launching any sub-agent, start the `scode-build-goal` resource watchdog so
memory and disk stay monitored for the rest of the run.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-uninstall-manual-advice-watchdog.json` in the parent directory of
  the executing checkout (derived per `scode-build-goal`, "Placing the files", never inside the
  `plan/uninstall-manual-advice` record directory).
- **Watched paths and thresholds:** Pass `--path` for the root of the executing checkout, the user's home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restarting the sampler when adding one; a removed path is
  measured at its nearest existing parent). Sample every 60 seconds using the script's default alert levels (a
  filesystem under 5 GiB free, or under a quarter of its size below 20 GiB, or under 10% free while under 20 GiB;
  memory, including any cgroup limit, under 10% available while under 4 GiB).
- **Verification:** In each session, before starting the real monitors, verify the delivery mechanism on throwaway
  status files in your scratch directory with `--interval 5`: confirm a `--synthetic-alert` sampler delivers `ALERT`, a
  sampler killed via the `pid` in its status file reports an exit, and a `--stall-after 2` sampler watched by an
  observer armed first delivers `STALE` within two intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum 30-minute timeout. Keep
  them in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then
  `watchdog sample --status <file> --path <dir>...` as two separate `skillette-codex-wake-on-exit` runs (load
  `skillette` and follow that entry), then run `watchdog check --status <file>`. On an observer exit (status 10),
  acknowledge it, re-arm the observer, and on `STALE` stop the hung sampler via `wake-on-exit stop`, act on any alert in
  its `stdout.log`, arm a fresh sampler, and run `watchdog check --status <file>`. Stop your own runs only through their
  handles.
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop new
  launches, reclaim run-owned worktrees or temp files, wait for or stop the offending sub-agent, and resume only once
  `check` passes. On `STALE`, `ERROR`, a monitor exit, or an unreadable source, pause launches until monitoring is
  restored and `check` passes (stopping any hung sampler first so two never share the status file). Log unrecoverable
  shortages or repeated monitor failures as blockers. Run `watchdog check --status <file>` before every new workload
  launch and at natural boundaries.
- **Fallback and lifecycle:** If neither delivery mechanism is available or verification fails, record that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the interval). Without `deno`, launches stay paused until `deno` is available.
  Record handles, watched paths, and delivery mechanism in `log.md`; on resume, stop any still-fresh previous session's
  monitors before starting yours and run `check` before the first launch. Stop owned monitors when the run closes.

## Goal and acceptance criteria

### Goal

1. Qualify Linux manual-removal refusal advice so Farhelm directs deleting only the invoked `farhelm` program
   unconditionally and qualifies any present neighboring installer artifacts (`.farhelm-installation`,
   `.farhelm-install.lock`, `.farhelm.old`) to delete only if they belong to this Farhelm installation and no install or
   update is running.
2. Check in both local and remote uninstall hook detectors that folder-based hook places (Antigravity's plugin folder,
   `~/.gemini/config/plugins/farhelm`) are real directories — never regular files or symlinks — before attributing them
   to Farhelm and printing deletion instructions.
3. Qualify all three Mac lock-refusal manual-removal flows (both uninstall lock refusals and the installer's
   lockless-volume refusal) through a shared helper so Farhelm tells users to check after rebooting that the named app
   path is the Farhelm app they meant to remove before deleting it by hand, and otherwise leave it alone.

### Acceptance criteria

1. All three outcomes execute as three separate reviewable draft PRs in one linear stack in `TRIAGE_OUTCOMES.md` ledger
   order (`plan/uninstall-manual-advice/01-...` through `03-...`).
2. Each PR moves its `TRIAGE_OUTCOMES.md` entry (with final `Execution` change ID, bookmark, and PR URL) to the end of
   `TRIAGE_OUTCOMES_ARCHIVE.md`, removes its feedback file and `review_feedback_queue/INDEX.md` entry, records its
   2026-12-28 maintainer confirmation in `spec-lore/HISTORY.md` (`R-SMCM7`), and adds its changelog fragment under
   `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").
3. Linux manual-removal refusals unconditionally tell the user to stop Farhelm and delete only the invoked `farhelm`
   program, and qualify any present `.farhelm-installation`, `.farhelm-install.lock`, and `.farhelm.old` (identifying
   `.farhelm.old` as a previous copy of `farhelm` from an interrupted update) to delete only if they belong to this
   Farhelm installation and no install or update is running, leaving unrelated files and directories alone — without
   claiming file existence proves a running process (`R-2MJM0`).
4. Both local (`persistent_hooks::existing_places`) and remote (`provisioning::backend::inspect_uninstall` +
   `provisioning::service`) uninstall detectors check folder type via `PersistentHookPlace::is_folder` (no per-harness
   branch in shared code, honoring `R-48XTJ`) and omit a regular file, symlink to a directory, or dangling symlink at
   Antigravity's plugin folder path while keeping Grok's file-based hook detection unchanged.
5. All three Mac lock refusals (`crates/farhelm/src/uninstall/locks.rs::unsupported_refusal`,
   `crates/farhelm/src/uninstall.rs::cannot_lock`, and
   `crates/farhelm-supervisor/src/installation/install.rs::unsupported_refusal`) reuse a shared helper in
   `crates/farhelm-supervisor/src/installation/mod.rs` that tells the user to verify after rebooting that the named app
   path is the Farhelm app they meant to remove before deleting it by hand, and otherwise leave it alone.
6. `CONTRACT/install-local.md` (`R-K6457`, `R-S2GM6`, `R-99RQA`), `CONTRACT/hosts-provisioning.md` (`R-D9RM5`), and
   `docs/install_uninstall.md` (`R-GD5AH`) are updated in their owning PRs, and `persistent_hooks.rs`'s stale docstring
   is updated in PR 2. No files under `website/src/content/docs/`, `scripts/docs-shots/`, or `plans/` are edited.
7. All new and updated unit tests pass, `cargo clippy` passes on touched crates,
   `python -B scripts/check-test-sleeps.py` passes, `python3 -B scripts/spec-for check` passes with 0 errors,
   `python3 releasing/check-changelog.py format` passes, and `dprint check` passes on changed Markdown files.

## Settled decisions

### From the planning questions page (2026-12-29)

- **PR 3 Mac lock-refusal scope:** **Option A — Update all three Mac lock refusals via a shared helper** in
  `crates/farhelm-supervisor/src/installation/mod.rs` (updating
  `crates/farhelm/src/uninstall/locks.rs::unsupported_refusal`, `crates/farhelm/src/uninstall.rs::cannot_lock`, and
  `crates/farhelm-supervisor/src/installation/install.rs::unsupported_refusal` along with its pinned test
  `an_unsupported_volume_refusal_puts_the_restart_before_deletion`), keeping `R-99RQA` uniform across all lock refusals.
- **Execution mode:** Explicit `no-workhorse` (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — single fresh-context reviewer on `opus` at `high` effort with the general charter.
- **Release note:** `No release note needed.`

### Verbatim triage decisions from `TRIAGE_OUTCOMES.md` (2026-12-28)

- **`linux-manual-neighbor-removal.md`** (`fix spec+code`):
  - **Decision:** One question settled 3 findings: "Uninstall telling you to delete files by hand: should Farhelm check
    or qualify what it names?" The maintainer chose "Fix all three (qualify Linux and Mac advice; check Antigravity
    folder type)" on 2026-12-28. For this finding that means `fix spec+code` (update `CONTRACT/install-local.md`).
  - **Completion criteria:** Qualify Linux manual-removal refusal advice in `ownership.rs` so it instructs the user to
    delete `.farhelm-installation`, `.farhelm-install.lock`, and `.farhelm.old` only if they belong to this Farhelm
    installation and no install or update is running (noting what `.farhelm.old` is), update `CONTRACT/install-local.md`
    and `docs/install_uninstall.md` to match, and update/add tests.
- **`dedicated-hook-receipt-check.md`** (`fix spec+code`):
  - **Decision:** One question settled 3 findings: "Uninstall telling you to delete files by hand: should Farhelm check
    or qualify what it names?" The maintainer chose "Fix all three (qualify Linux and Mac advice; check Antigravity
    folder type)" on 2026-12-28. For this finding that means `fix spec+code` (update `CONTRACT/install-local.md` R-S2GM6
    and `CONTRACT/hosts-provisioning.md` R-D9RM5).
  - **Completion criteria:** Check in both local (`persistent_hooks.rs`) and remote (`provisioning/backend.rs`,
    `service.rs`) uninstall detectors that the Antigravity plugin path is an actual directory (not a regular file or
    symlink) before attributing it to Farhelm and printing the removal note. Update R-S2GM6 / R-D9RM5 if needed and add
    tests covering a file and symlink at the Antigravity hook path locally and remotely.
- **`trailing-manual-uninstall-says-delete-preview.md`** (`fix spec+code`):
  - **Decision:** One question settled 3 findings: "Uninstall telling you to delete files by hand: should Farhelm check
    or qualify what it names?" The maintainer chose "Fix all three (qualify Linux and Mac advice; check Antigravity
    folder type)" on 2026-12-28. For this finding that means `fix spec+code` (update `CONTRACT/install-local.md`
    R-99RQA).
  - **Completion criteria:** Qualify the Mac manual-removal app deletion step in `locks.rs::unsupported_refusal` (and
    `uninstall.rs::cannot_lock` if shared) to tell the user to verify after rebooting that the named path is still the
    Farhelm app they meant to remove before deleting it by hand. Update `CONTRACT/install-local.md` R-99RQA,
    `docs/install_uninstall.md`, and unit tests.

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer decisions:** The 2026-12-28 three-item decision in `TRIAGE_OUTCOMES.md` and the 2026-12-29 planning-page
  decisions (Option A shared helper across all three Mac lock refusals, no-workhorse mode, `opus` high review gate, no
  release note).
- **Binding repository constraints:** `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes"
  (one PR per outcome, never splitting `fix spec+code`); `INTERNALS.md` `R-48XTJ` (no per-harness branch in shared
  code), `R-7NVTN` (no new locks, sweeps, or receipt markers), `R-SMCM7` (record maintainer confirmations in
  `spec-lore/HISTORY.md`), and `R-4DGJ9` (reconcile all consumers of `R-99RQA`); `CONTRACT/install-local.md` `R-GD5AH`
  (update `docs/install_uninstall.md` in the same PR) and `R-2MJM0` (never state a file's existence proves a running
  process); `crates/farhelm-helm/src/provisioning/INTERNALS.md` `R-3VAC4` (POSIX `sh` only, no `stat` on Darwin) and
  `R-YWXCQ` (preserve per-path symlink detection); `AGENTS.md`, "Testability and tests" and `.agents/test-authoring.md`.
- **Planner choices (from scope and spec-compliance reviews):**
  - Keep `remove_by_hand` single-mode with no boolean flag; tighten the preamble in `locks.rs` if the journal-branch
    composition reads repetitively.
  - Define `HostPath::dir` with one clean convention — "real directory, not a symlink" (`[ -d "$1" ] && [ ! -L "$1" ]`
    emitted in `resolve()` as `1`/`0`, `0` in `resolve_if_known()`'s empty branch, strictly parsed as `b"1"`/`b"0"`) —
    so `service.rs` checks `found.exists && (!is_folder || found.dir)` without repeating `!found.symlink`.
  - Place `pub fn mac_manual_removal_app_step(app_path: &str) -> String` in
    `crates/farhelm-supervisor/src/installation/mod.rs` beside `MAC_MANUAL_REMOVAL_RESTART_STEP` and
    `MAC_MANUAL_REMOVAL_COMMAND_STEP`, using neutral phrasing that fits both `"~/Applications/Farhelm.app"` (installer)
    and `path_text(app_root)` (uninstall) without referencing a preview.

### Existing paths and mechanisms reused

- `crates/farhelm/src/uninstall/ownership.rs::remove_by_hand` (shared by `linux_way_on` and
  `crates/farhelm/src/uninstall/locks.rs::InstallLock::acquire`).
- `crates/farhelm-proto/src/lib.rs` (`AgentKind::persistent_hook_place`,
  `PersistentHookPlace { under_home, is_folder }`, `AgentKind::kept_hooks_note`) — reused as-is with zero changes to
  `farhelm-proto`.
- `crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::existing_places` (reuses `std::fs::symlink_metadata`
  like `agent_kind/antigravity.rs`, where `metadata.is_dir()` is `true` only for a real directory).
- `crates/farhelm-helm/src/provisioning/backend.rs` (`HostPath`, `inspect_uninstall` shell helper `resolve()` /
  `resolve_if_known()`, `parse_uninstall_inspection`) and `crates/farhelm-helm/src/provisioning/service.rs`
  (`kept_hooks` filter).
- `crates/farhelm-supervisor/src/installation/mod.rs` (`MAC_MANUAL_REMOVAL_RESTART_STEP`,
  `MAC_MANUAL_REMOVAL_COMMAND_STEP`), reused by `crates/farhelm/src/uninstall/locks.rs::unsupported_refusal`,
  `crates/farhelm/src/uninstall.rs::cannot_lock`, and
  `crates/farhelm-supervisor/src/installation/install.rs::unsupported_refusal`.
- `docs/install_uninstall.md` (co-updated per `R-GD5AH`).

### PR stack (3 draft PRs, ledger order)

Use bookmark names `plan/uninstall-manual-advice/<nn>-<short-name>`. Follow `AGENTS.md`, "Conventional Commits", and
`AGENTS.md`, "Changelog fragments" (`kind: fixed` in each PR).

1. `01-linux-manual-neighbor-removal` — `fix: qualify Linux manual uninstall neighbor deletion advice`
   - Rewrite `crates/farhelm/src/uninstall/ownership.rs::remove_by_hand` (single-mode, no boolean flag) so:
     - With no present neighbors: `"stop Farhelm, then delete <cli> by hand"` (the invoked `farhelm` program).
     - With one or more present neighbors (`FLAT_RECORD`, `INSTALL_LOCK`, `.farhelm.old`): keep deleting `<cli>` by
       hand, then add a qualified sentence naming the present neighbors (explaining `.farhelm.old` as a previous copy of
       `farhelm` from an interrupted update when present) and telling the user to delete them only if they belong to
       this Farhelm installation and no install or update is running, leaving unrelated files and directories alone.
     - Check composition in `crates/farhelm/src/uninstall/locks.rs::InstallLock::acquire` (journal branch) so both
       callers read cleanly without double periods or awkward repetition (adjusting the preamble in `locks.rs` rather
       than parameterizing `remove_by_hand`).
   - Update `CONTRACT/install-local.md` `R-K6457` (summary, detail, `enforced_by`), `spec-lore/HISTORY.md` (2026-12-28
     confirmation citing `R-K6457`), and `docs/install_uninstall.md` (Linux refusal paragraph).
   - Update existing unit tests in `ownership.rs` (`missing_flat_record_names_the_ways_to_remove_it`,
     `mismatched_flat_digest_refuses`) and `locks.rs` (`an_interrupted_installers_lock_names_the_by_hand_removal`), and
     add tests covering a user backup directory at `.farhelm.old` and an existing `.farhelm-install.lock`.
   - Triage bookkeeping for `linux-manual-neighbor-removal.md` and `releasing/changelog.d/` fragment.

2. `02-antigravity-hook-folder-check` — `fix: require a real directory for Antigravity hook folder detection`
   - In `crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::existing_places`:
     - Carry `hook_place.is_folder` from `kind.persistent_hook_place()` (never branch on `AgentKind::Antigravity`,
       honoring `R-48XTJ`).
     - Admit an entry only when `!hook_place.is_folder || metadata.is_dir()` on `fs::symlink_metadata(&path)`.
     - Update the stale docstring on `existing_places` (around line 104: `"Existence is all it checks..."`) to state
       that folder-shaped hook places require a real directory (not a file or symlink), while file contents and owning
       installation remain unverified, keeping the `R-S2GM6` citation.
   - In `crates/farhelm-helm/src/provisioning/backend.rs`:
     - Add `pub(super) dir: bool` to `HostPath` meaning "real directory, not a symlink".
     - In `inspect_uninstall`'s `resolve()`, emit `[ -d "$1" ] && [ ! -L "$1" ]` as a `1`/`0` flag (and `0` in
       `resolve_if_known()`'s empty branch). Keep `HostPath::symlink` (`[ -L "$1" ]`) intact (`R-YWXCQ`).
     - Parse `dir` strictly as `b"1"`/`b"0"` in `parse_uninstall_inspection`, update the `known_path` field-count
       comment (`five` -> `six`), and update every `HostPath` / raw-output test fixture across
       `crates/farhelm-helm/src/provisioning.rs` and `crates/farhelm-helm/src/provisioning/e2e.rs` (preserving
       `uninstall_inspection_parses_symlink_flags_per_path`).
   - In `crates/farhelm-helm/src/provisioning/service.rs`:
     - Keep `place.is_folder` alongside each `hook_places` entry and filter `kept_hooks` with
       `found.exists && (!is_folder || found.dir)`.
   - Update `CONTRACT/install-local.md` `R-S2GM6` (summary, detail, `enforced_by`), `CONTRACT/hosts-provisioning.md`
     `R-D9RM5` (detail, `enforced_by`), `spec-lore/HISTORY.md` (2026-12-28 confirmation citing `R-S2GM6, R-D9RM5`), and
     check/align `docs/install_uninstall.md`'s hooks paragraph.
   - Add local tests in `persistent_hooks.rs` and remote tests in `provisioning.rs` verifying a real directory at
     Antigravity's plugin path is reported while a regular file, symlink to a directory, and dangling symlink are
     omitted (and Grok's file hook behavior stays unchanged).
   - Triage bookkeeping for `dedicated-hook-receipt-check.md` and `releasing/changelog.d/` fragment.

3. `03-mac-manual-uninstall-preview-advice` — `fix: qualify Mac lock-refusal app deletion advice`
   - In `crates/farhelm-supervisor/src/installation/mod.rs`: add
     `pub fn mac_manual_removal_app_step(app_path: &str) -> String` beside `MAC_MANUAL_REMOVAL_RESTART_STEP` and
     `MAC_MANUAL_REMOVAL_COMMAND_STEP`, instructing the user to verify after rebooting that `app_path` is the Farhelm
     app they meant to remove before deleting it by hand, and otherwise leave it alone.
   - Update all three Mac lock refusals to use `mac_manual_removal_app_step`:
     - `crates/farhelm/src/uninstall/locks.rs::unsupported_refusal` (passing `path_text(app_root)`)
     - `crates/farhelm/src/uninstall.rs::cannot_lock` (passing `path_text(app_root)`; a small private composition helper
       in `uninstall.rs` is fine to avoid duplicating the surrounding uninstall lines)
     - `crates/farhelm-supervisor/src/installation/install.rs::unsupported_refusal` (passing
       `"~/Applications/Farhelm.app"`)
   - Update all three pinned tests:
     - `crates/farhelm/src/uninstall/locks.rs::an_unsupported_installation_lock_requires_restart_before_deletion`
     - `crates/farhelm/src/uninstall.rs::a_refusal_keeps_its_causes_and_one_period_before_the_note`
     - `crates/farhelm-supervisor/src/installation/install/tests.rs::an_unsupported_volume_refusal_puts_the_restart_before_deletion`
   - Update `CONTRACT/install-local.md` `R-99RQA` (summary and detail), `spec-lore/HISTORY.md` (2026-12-28 confirmation
     citing `R-99RQA`), and `docs/install_uninstall.md` (lockless-volume paragraph).
   - Triage bookkeeping for `trailing-manual-uninstall-says-delete-preview.md` and `releasing/changelog.d/` fragment.

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/validation.md`, and `.agents/test-evidence.md` (running slow Rust
builds/tests on the slot's remote worker or boat when `cargo xtask records settings` enables them):

- Focused Rust unit tests via `python3 scripts/record-test-run.py` covering `farhelm` (`uninstall::`),
  `farhelm-supervisor` (`agent_kind::persistent_hooks::` and `installation::`), and `farhelm-helm` (`provisioning::`).
- `cargo clippy` on touched crates (`farhelm`, `farhelm-supervisor`, `farhelm-helm`, `--all-targets -- -D warnings`).
- `python -B scripts/check-test-sleeps.py` (per `AGENTS.md`, "Tests and validation").
- `python3 -B scripts/spec-for check`.
- `python3 releasing/check-changelog.py format`.
- `dprint check` on touched Markdown files.
- At step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11), run both the whole-stack spec-compliance
  review and the single holistic user-facing text review (`gemini-4-neon`, `high`, via Antigravity) because all three
  PRs change user-visible CLI refusal or uninstall-plan wording.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, introducing a receipt/marker file,
changing `farhelm-proto`, adding a second SSH probe, or adding a mode flag to `remove_by_hand`), run a fresh-context
review at your own model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call within agreed scope is
decided after reassessment and logged as `DECISION`. Repeated corrective reviews of the same component also require
reassessing necessity before another repair round. Give any same-model sub-agent bounded units within the outline; if an
unapproved mechanism is discovered mid-unit, leave it unimplemented and report the dependency back.

## PR discipline

- Follow `jjstack` and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, and 9).
- Base the stack on `main@origin` (or the plan's own open `plan/uninstall-manual-advice/*` PRs when resuming, never
  another plan's PRs). Stay on the step-6 base; never rebase onto `main@origin` mid-run or before delivery.
- Bookmarks: `plan/uninstall-manual-advice/<nn>-<short-name>`.
- Keep every PR a draft; never mark one ready and never merge.
- Restructure a PR that needs fixing rather than stacking a correction PR on top (including PRs built in an earlier
  run).
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing each PR in the stack, run an independent review using a single fresh-context agent on **`opus` at
`high` effort** (launched natively if available, otherwise through `scode-harness-shellout`, which owns the launch
mechanics). Address its findings before moving on to the next PR.

The review prompt must give the reviewer:

- The root of the executing checkout (filled in at run time).
- The commit range or bookmark for the PR under review.
- A private file path in your scratch directory where the reviewer writes its findings.
- This complete charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
  > first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.
- For PRs that add or modify tests or test fixtures, also include the full text of `.agents/test-authoring.md` verbatim
  per `AGENTS.md`, "Tests and validation".

Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not** commission a per-PR spec-compliance review;
the single whole-stack spec-compliance review runs at step 11.

## Decision logging

Log every consequential judgment call in `log.md` as it happens with a scannable `DECISION` label and the alternatives
considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct questions, no harness question
prompts, no approval prompts, and no "should I ...?" offers (`plans/AGENTS.md`, "Unattended means no questions"). Every
fork goes one of two ways:

- Routine implementation forks within the agreed scope: choose the option that best fits this plan, its `## Decisions`,
  and the specs, log it as `DECISION` with alternatives considered, and continue. Remove unnecessary planner-invented
  machinery when requested behavior and repository constraints still hold.
- Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that requires
  maintainer approval under `.agents/spec-compliance-review.md`, "Rules that need the maintainer": push everything that
  is consistent and block via `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10). A review
  finding or a `DECISION` log entry never authorizes an unapproved scope or rule change.

Things the maintainer should know and optional follow-ups go into the delivery report as statements, never as questions
or blocks.

## Done criterion

The goal is achieved when all three draft PRs exist on GitHub in a linear stack, each has passed its `opus` `high`
review gate and required validation, all three triage outcomes are archived with their feedback files, index entries,
and changelog fragments in place, and the latest `## Decisions` entry (if any) is satisfied. Running the step 11
whole-stack spec-compliance review, the step 11 user-facing text review, and delivering the report are the executor's
closing steps (`plans/.agents/executing.md`, "Executing one plan", step 11), not part of the goal itself. Merging
belongs to the landing monitor.

## Spec compliance

### Routing commands

Paths command:

```sh
python3 -B scripts/spec-for \
  crates/farhelm/src/uninstall/ownership.rs \
  crates/farhelm/src/uninstall/locks.rs \
  crates/farhelm/src/uninstall.rs \
  crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs \
  crates/farhelm-supervisor/src/installation/mod.rs \
  crates/farhelm-supervisor/src/installation/install.rs \
  crates/farhelm-helm/src/provisioning/backend.rs \
  crates/farhelm-helm/src/provisioning/service.rs \
  crates/farhelm-helm/src/provisioning.rs \
  crates/farhelm-helm/src/provisioning/e2e.rs \
  docs/install_uninstall.md \
  CONTRACT/install-local.md \
  CONTRACT/hosts-provisioning.md
```

Relevant product-part commands: `--part install-local`, `--part hosts-provisioning`, `--part harness-grok`,
`--part harness-antigravity`.

### Must honor

- `INTERNALS.md` `R-48XTJ`, `R-7NVTN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-STXSN`: Dispatch folder-type hook detection
  via `PersistentHookPlace::is_folder` (never `kind == AgentKind::Antigravity`); add no start-up sweep, lock, or
  ownership/receipt marker; record the 2026-12-28 maintainer confirmation in `spec-lore/HISTORY.md`; reconcile all three
  Mac lock refusals governed by `R-99RQA`.
- `CONTRACT/global.md` `R-0GZCQ`, `R-039HR`, `R-GKP1N`, `R-569FE`, `R-BN9KY`, `INTERNALS.md` `R-KT45S`,
  `CONTRACT/security.md` `R-07RYQ`, `R-4MRGE`: Keep refusal messages concrete and actionable; preserve non-UTF-8 path
  handling (`path_text`, raw `PathBuf` `symlink_metadata`, NUL-delimited byte parsing); keep remote home-alias guards
  intact; parse the new remote `dir` flag strictly as `0`/`1`.
- `crates/INTERNALS.md` `R-8F135`, `R-WKWRY`: Keep `farhelm-helm` independent of `farhelm-supervisor` outside tests and
  keep `cargo clippy --all-targets -- -D warnings` green.
- `CONTRACT/install-local.md` `R-2MJM0`, `R-PN6JS`, `R-B3FPQ`, `R-6BRNM`, `R-BEPD8`, `R-E9EEE`, `R-6VBM2`, `R-KS4PZ`,
  `R-CW4MZ`, `R-RG8MT`, `R-6W247`, `R-P7V02`, `R-FTED3`, `R-N455F`, `R-4MCFN`, `R-GNVT1`, `R-GD5AH`, `R-C7RX7`,
  `R-8VVRD`: Never claim file existence proves a running process; preserve refusal diagnostics, ownership verification,
  preview/confirmation locking, and update `docs/install_uninstall.md` in each owning PR.
- `crates/farhelm/src/uninstall/CONTRACT.md` `R-1DBM1`, `R-FNGF0`, `R-5N176`, `R-PPCBS`, `R-AGGYF`, `R-AGMA3`,
  `R-VNP95`, `R-5P1FX`, `R-TN1R7`, `R-TKN0C`, `R-1782V` and `INTERNALS.md` `R-VB57Y`, `R-ZV7F9`, `R-EXSAF`, `R-EJ6ZB`:
  Preserve ownership checks, removal order, lock shapes/timings, and post-stop refusal notes.
- `CONTRACT/harness-grok.md` `R-HR0F4`, `CONTRACT/agent-integration.md` `R-VH2PB`,
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-4RW2Y`, `R-DZ94T`, `INTERNALS.md` `R-EDK1T`, `R-64K90`, and
  `crates/farhelm-supervisor/src/installation/CONTRACT.md` `R-B7QRR`, `R-5GHFY`, `R-9TVZN`: Leave installed Grok and
  Antigravity hooks untouched on uninstall and preserve hook setup and installation lock behavior.
- `CONTRACT/hosts-provisioning.md` `R-X4H7J`, `R-8E8F5`, `R-C8FF5`, `R-GW9SV`, `R-SJSYW`,
  `CONTRACT/hosts-supported-setup.md` `R-ET42T`, `R-AV7W7`, `crates/farhelm-helm/src/provisioning/CONTRACT.md`
  `R-SX9JE`, `R-3ZEX9`, `R-7YS6V`, `R-7WGKD`, and `INTERNALS.md` `R-2TYD7`, `R-WSWT6`, `R-3VAC4`, `R-PTQC6`, `R-YWXCQ`:
  Keep `kept_hooks` outside the numbered action rail and frozen in `ProvisioningPlan`; keep `inspect_uninstall` on
  `require_shell` with POSIX `sh` tests (no `stat` on Darwin) and intact per-path symlink detection.

### Must change

1. **`R-K6457`** (`CONTRACT/install-local.md`, PR 1) — _follows directly from settled 2026-12-28 triage decision
   (`linux-manual-neighbor-removal.md`)._
   - **Current summary:**
     `Ambiguous ownership or an unsupported installation produces an actionable refusal before any change.`
   - **Planned summary:**
     `Ambiguous ownership or an unsupported installation produces an actionable refusal before any change; Linux manual-removal advice directs deleting only the invoked farhelm program unconditionally and qualifies any present neighboring installer artifacts (.farhelm-installation, .farhelm-install.lock, .farhelm.old, explaining .farhelm.old) to delete only if they belong to this installation and no install or update is running, leaving unrelated files and directories alone.`
   - **Current detail:** Empty (`enforced_by` lines only).
   - **Planned detail:**
     `When a Linux refusal gives manual-removal steps, it directs deleting only the invoked farhelm program unconditionally. Any present neighboring installer artifacts (.farhelm-installation, .farhelm-install.lock, and .farhelm.old, identified as a previous copy of farhelm from an interrupted update) are named with a qualification to delete them only if they belong to this Farhelm installation and no install or update is running, leaving unrelated files and directories alone.`
     Add `ownership.rs::mismatched_flat_digest_refuses` and
     `locks.rs::an_interrupted_installers_lock_names_the_by_hand_removal` to `enforced_by`, and record the 2026-12-28
     confirmation in `spec-lore/HISTORY.md`.
2. **`R-S2GM6`** (`CONTRACT/install-local.md`, PR 2) — _follows directly from settled 2026-12-28 triage decision
   (`dedicated-hook-receipt-check.md`)._
   - **Current summary:**
     `Uninstall retains persistent user data and the hook files Farhelm set up for Grok and Antigravity (list in detail), reports known retained data folders (including none, exclusions and preview wording in detail), names discovered hook files with deletion instructions in both preview and completion (gap in detail), and never presents itself as erasing all traces.`
   - **Planned summary:**
     `Uninstall retains persistent user data and the hook files Farhelm set up for Grok and Antigravity (list in detail), reports known retained data folders (including none, exclusions and preview wording in detail), names discovered hook files (real directories only for folder-based hook places) with deletion instructions in both preview and completion (gap in detail), and never presents itself as erasing all traces.`
   - **Current detail (paragraph 3):**
     `The hook files Farhelm set up for Grok and Antigravity (R-HR0F4) also stay. When uninstall finds them, the preview and completion name them and say how to delete them. It looks in their standard places and, for Grok, under the GROK_HOME of the shell it runs in.`
   - **Planned detail (paragraph 3):** Append
     `For a folder-based hook place (Antigravity's plugin folder), uninstall names it only when the path is a real directory, not a regular file or symlink.`
     Add the new `persistent_hooks.rs` test to `enforced_by`, and record the 2026-12-28 confirmation in
     `spec-lore/HISTORY.md` (citing `R-S2GM6, R-D9RM5`).
3. **`R-D9RM5`** (`CONTRACT/hosts-provisioning.md`, PR 2) — _follows directly from settled 2026-12-28 triage decision
   (`dedicated-hook-receipt-check.md`)._
   - **Current:** Summary unchanged (`(plan contents in detail)` stays accurate). Detail excerpt:
     `The hook files Farhelm set up for Grok and Antigravity (R-HR0F4) stay too; when they exist in their standard places, the plan names them and says how to delete them.`
   - **Planned:** Detail excerpt:
     `The hook files Farhelm set up for Grok and Antigravity (R-HR0F4) stay too; when they exist in their standard places (for a folder-based hook place such as Antigravity's plugin folder, only when the path is a real directory, not a regular file or symlink), the plan names them and says how to delete them.`
     Add the new remote hook-folder-type test to `enforced_by`.
4. **`R-99RQA`** (`CONTRACT/install-local.md`, PR 3) — _follows directly from settled 2026-12-28 triage decision
   (`trailing-manual-uninstall-says-delete-preview.md`) and 2026-12-29 Option A confirmation._
   - **Current summary:**
     `Every Mac refusal that tells the user to remove Farhelm by hand first says that Farhelm's background service keeps running after the app quits, and to restart the Mac with reopening windows turned off and not open Farhelm again until removal is finished. When a lock refusal gives these steps, it tells the user to remove the Terminal command only if it belongs to this installation and to keep other links and wrappers.`
   - **Planned summary:**
     `Every Mac refusal that tells the user to remove Farhelm by hand first says that Farhelm's background service keeps running after the app quits, and to restart the Mac with reopening windows turned off and not open Farhelm again until removal is finished. When a lock refusal gives these steps, it tells the user to check after rebooting that the named app path is the Farhelm app they meant to remove before deleting it (otherwise leaving it alone), to remove the Terminal command only if it belongs to this installation, and to keep other links and wrappers.`
   - **Planned detail addition:**
     `Lock refusals can occur before ownership inspection (in the installer) or before rechecking the previewed app path (in uninstall), and always precede a reboot, so the app deletion step tells the user to verify after rebooting that the named path holds the intended Farhelm app before deleting it by hand, and otherwise leave it alone.`
     Record the 2026-12-28 confirmation in `spec-lore/HISTORY.md`.

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:**
  - `R-3BX7G` (supervisor wire): No (`inspect_uninstall` is an internal SSH probe in `farhelm-helm/src/provisioning`).
  - `R-6D400` (terminal/agent host wire): No.
  - `R-RDJKN` (release site/web): No.
  - `R-ZM4W8` (persisted state): No.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): **Yes** — opened `CONTRACT/install-local.md`, `CONTRACT/app-updates.md`,
    `crates/farhelm/src/uninstall/CONTRACT.md`, `crates/farhelm-supervisor/src/installation/{CONTRACT,INTERNALS}.md`,
    `packaging/installer/CONTRACT.md`, `SHARED/mac-bundle-layout.md`, and `SHARED/updater-installer.md`. No on-disk
    layout, ownership record format, lock format, or updater handoff changes.
- **Path-independent concerns:**
  1. Older/newer component compatibility: No (`inspect_uninstall` script and parser run in the same helm binary).
  2. Restart survival or running-session update needs: No.
  3. Installer/updater layout, Mac bundle, release site: No layout or bundle change (contracts opened under `R-C5698`).
  4. Agent CLI surface or terminal output: No (`farhelm uninstall` and `farhelm internal install` are not agent CLI
     verbs).
  5. Outbound connection, credential flow, trust decision, or destructive action: No (qualifies human-facing manual
     deletion advice and narrows hook-folder attribution; adds no automatic deletion).
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`PersistentHookPlace::is_folder`
     dispatch).
- **Short UI operations:** Not applicable (no GUI action added or changed).

### Execution-time spec review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 (sharded as `scripts/spec-for` directs), and follow `.agents/spec-compliance-review.md`, "Repeating a review",
for any follow-up fixes. Any rule change not listed under `### Must change` above that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
