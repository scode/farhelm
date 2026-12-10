# Plan: Drift tests for subagent and nested-agent report rejection

## Goal

Wire Claude's standalone shelled-out `claude -p` audit into the opt-in real-agent drift runner
(`scripts/run-harness-drift.py`) and add live drift coverage for both **native subagents** and **shelled-out nested
agents** across all six foreground-ownership harnesses: Claude, Codex, Muse, OMP, Grok, and Antigravity.

The work is complete when a linear stack of draft PRs on `plan/drift-subagent-report-rejection/<nn>-<short-name>`:

- Adds a new `subagent_rejection` drift category
  (`crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs`) discovered automatically by
  `scripts/run-harness-drift.py --list --category subagent_rejection` with six ignored entry points: `drift_claude`,
  `drift_codex`, `drift_muse`, `drift_omp`, `drift_grok`, and `drift_antigravity`.
- Exercises both native subagent execution and shelled-out nested agent execution for each of the six harnesses in one
  YOLO session per harness after a Turn-1 foreground capture pins the parent emitter, proving through positive execution
  witnesses and hook-log verdicts that child invocations cannot replace or corrupt the foreground session's captured
  conversation ID, `RestartOffer::Resume`, or `resume_argv`.
- Retires `real_claude_shelled_out_child_cannot_replace_the_session_conversation` and its seven standalone-only helpers
  from `crates/farhelm/tests/e2e/real_agent_capture.rs`, updates the synthetic non-drift fixture line in
  `scripts/test-run-harness-drift.py`, documents `subagent_rejection` in `docs/harness-drift-tests.md`, and removes the
  TODO entry from `TODO.md` in the last code PR.
- Applies the manifest routing fixes listed under `## Spec compliance` and passes all applicable validation checks,
  including live execution of all six `subagent_rejection` cases via
  `python3 -B scripts/run-harness-drift.py --no-upgrade --category subagent_rejection`.

## Requirement sources

Keep these three sources distinct so reviewers can challenge planner proposals without eroding user decisions or binding
specs:

1. **User request (verbatim TODO entry) and settled maintainer decisions:**
   - Verbatim TODO entry:
     > **Drift tests: subagent and nested-agent report rejection.** Wire Claude's standalone shelled-out `claude -p`
     > test into the drift runner and add live coverage for both native subagents and shelled-out nested agents across
     > all six foreground-ownership harnesses (Claude, Codex, Muse, OMP, Grok, Antigravity), proving child invocations
     > cannot replace or corrupt the foreground session's conversation ID.
   - **End-of-case integrity check (settled):** Verify parent integrity via supervisor snapshot and resume command only
     (`reconcile_for_test()`, zero foreign `committed` lines in the hook log, exact equality of `captured_conversation`,
     `RestartOffer::Resume`, and `resume_argv` against the Turn-1 baseline). Do **not** add Stop + Restart + Recall at
     the end of each case; `base` already covers Restart + Recall for all six harnesses, and snapshot verification keeps
     each harness comfortably inside the 720-second case budget.
   - **Coverage guard placement (settled):** Keep the unit coverage guard as an exhaustive
     `#[warn(clippy::wildcard_enum_match_arm)]` match inside `drift/subagent_rejection.rs`, with **zero production-crate
     edits** (do not add a test seam in `crates/farhelm-supervisor`).
   - **Codex and Muse shell-out triggers (settled):** Trigger Codex's shelled-out child via Codex's `!` shell mode (zero
     parent turn cost, executes in the exact same app-server process tree as model tool calls) and run Muse's
     shelled-out `muse exec` with the real contributor model (`muse-spark-1.3-contributor`) and explicit
     `--session-id`/`--supervisor-socket` in its child hook command.
   - **Per-PR review gate (settled):** Single fresh-context agent on **Opus 5.5 at high effort** with the general review
     charter below.
   - **Release note (settled):** `No release note needed.`

2. **Binding repository constraints:**
   - `crates/farhelm/INTERNALS.md`: `R-J8PDG`, `R-TX2BM`, `R-7241Y` (drift tests never write Farhelm hook files into the
     user's real vendor config; Grok and Antigravity run in `PrivateConfig` mirrors).
   - `crates/farhelm-supervisor/src/service/capture/CONTRACT.md` & `INTERNALS.md`: `R-FEZ5T`, `R-NMAB1`, `R-0ZHE4`,
     `R-H7ARM`, `R-X4A5H`, `R-JCX4P`, `R-RGS9M`, `R-24QZG`, `R-S5SEF`, `R-SX2Z1`, `R-617YW`, `R-RAMF6`, `R-NEACN`,
     `R-Z5C7S`.
   - `crates/farhelm/src/hook/CONTRACT.md`: `R-M5VE1` (Muse strips `FARHELM_*` from hook children, so Muse hook commands
     carry explicit `--session-id` and `--supervisor-socket`), `R-86WE2` (`bad-payload subagent-report`), `R-NVQND`,
     `R-2XD34`, `R-B8WFP`, `R-3ZGTQ`.
   - `crates/farhelm-supervisor/src/procs/CONTRACT.md`: `R-T2GB1` (report chain anchoring).
   - `CONTRACT/sessions-restart.md`: `R-H4XZZ`, `R-8XGJP`, `R-JCVYT`, `R-4D6R9`, `R-KFY26`, `R-3VMY2`, `R-75ND8`.
   - `CONTRACT/notifications-notices.md`: `R-EZETZ` (rejected subagent/child reports never post session-tracking
     notifications).
   - `CONTRACT/harness-{claude,codex,muse,omp,grok,antigravity}.md` and
     `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`: `R-4425D`, `R-PEF8B`, `R-R4BC1`, `R-3RSJY`, `R-RA9ED`,
     `R-RA2K6`, `R-33R2M`, `R-X97H8`, `R-WB6GW`, `R-EFH4B`, `R-9V221`, `R-SQ07F`, `R-5QE7A`, `R-D3WQT`, `R-KZNCQ`,
     `R-C75GB`, `R-A4311`, `R-QA4HN`, `R-SJG9F`, `R-ZWC3B`, `R-5JY58`, `R-J5WYD`, `R-BJG3D`, `R-J9N9H`, `R-4TKCD`,
     `R-F9NYV`.
   - `INTERNALS.md`: `R-48XTJ` (exhaustive per-harness dispatch; no `kind == X`, `matches!` over specific harnesses, or
     `_` arms), `R-JZ3D1`, `R-6HKFY`, `R-NVVVC`, `R-7NVTN`.
   - `crates/INTERNALS.md`: `R-B7SE2`, `R-WKWRY`.
   - `AGENTS.md`, "Tests and validation" (`.agents/test-authoring.md`, `docs/test-sleep-check.md`,
     `.agents/validation.md`, `.agents/test-evidence.md`), `docs/harness-drift-tests.md`, `.agents/real-agent-tui.md`,
     and `AGENTS.md`, "The live install is off-limits".

3. **Planner-proposed implementation choices:**
   - Run Turn 1, the native-subagent phase, and the shelled-out nested-agent phase inside one `LaunchPermission::Yolo`
     session per harness using `ordinary_selection(harness, &profile)` with
     `.permissions = Some(LaunchPermission::Yolo)` and `Terminal::attach_with_width(..., 200)` (preventing prompt
     wrapping from tripping `type_text` echo matching).
   - Reuse `farhelm_supervisor::agent_kind::integration_for(kind).unwrap().hook_argv(farhelm_bin(), &policy)` (with
     `AgentInstructions::Off`, `extra_instructions: None`, `session_id: id`, and `supervisor_socket: Some(socket_str)`
     where `socket_str` comes from `env.state.join("supervisor.sock")` converted fallibly via `.to_str()` per `R-039HR`
     and `R-55NEN`, matching every other e2e test in `crates/farhelm/tests/e2e/`) to generate child hook arguments for
     Claude, Codex, and Muse instead of hand-rolling JSON/TOML/shell-quoting builders.
   - For OMP's shelled-out check, read the live parent's `-e <asset>` path via promoted `child_argv` and run only a
     PTY-launched interactive `omp --no-extensions -e <asset>` child (via a short Python `pty` helper that exits once
     `refused conflict` lands in the hook log or a bounded timeout hits, cleaning up its child process on exit). Do
     **not** add a redundant `omp -p` check: native OMP subagents already exercise the
     `ctx.hasUI === true && ctx.mode === "tui"` JS gate (`R-QA4HN`) and the PTY interactive child exercises
     `procs::omp_corridor` (`R-SX2Z1`, `R-D3WQT`) at zero child API turns.
   - For Grok's shelled-out child, **always** pass `--no-leader` (`grok --no-leader --always-approve -p ...`) inside the
     inherited `GROK_HOME` mirror so it never connects to the symlinked maintainer `leader.sock` and actually exercises
     the `ReportPin` refusal (`R-ZWC3B`, `R-5JY58`).
   - For Antigravity's shelled-out child, run
     `agy --dangerously-skip-permissions --model gemini-4-hydrogen --effort low -p ...` inside the inherited `HOME`
     mirror (exercises `ReportPin` refusal on `SessionStart` and quiet `acked ... ignored` on `Stop`). For Antigravity's
     native subagent, expect `refused conflict ... does not verify a main conversation` (`R-NEACN`, `R-J9N9H`) and/or
     `acked ... ignored` on `Stop` (`R-4TKCD`, `R-Z5C7S`).
   - For Claude's shelled-out child, check whether current installed Claude sets `CLAUDECODE=1` in its Bash tool
     environment and unset it in `child.sh` if needed so `claude -p` actually launches and fires its hooks rather than
     refusing with a nested-session error.
   - Check that each harness also produces a **positive witness** that its native subagent actually ran (not a vacuous
     pass where the parent ignored the prompt and answered directly) — for example a workspace witness file created by
     the subagent, subagent hook-log rejection (`bad-payload subagent-report` or Antigravity's
     `does not verify a main conversation`), or TUI/vendor subagent trace — and assert zero session-tracking
     notifications (`R-EZETZ`) after the child phases.

## Implementation outline

### Existing mechanisms to reuse or generalize

- **`crates/farhelm/tests/e2e/real_agent_capture.rs`:** Extend `reported_runtime_identity` in place (~6 lines) to
  extract `session_id` for `pi:` and `omp:` locators via
  `farhelm_supervisor::agent_kind::{LocatorVendor, parse_locator}`, and remove the duplicate `omp:`/`pi:` loop from
  `drift/capture_timing_hooks.rs::turn_identity` so all drift categories share one runtime-ID helper. Keep the 6 shared
  helpers (`SCREEN_BYTES`, `StreamText`, `serving_supervisor`, `reported_runtime_identity`, `hook_log_names_identity`,
  `which_binary`) and `mod drift;` in `real_agent_capture.rs` so `scripts/run-harness-drift.py`'s `CASE_PATTERN`
  (`real_agent_capture::drift::<category>::drift_<harness>`) stays intact without moving 600 lines into `drift/mod.rs`.
- **`crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`:**
  - Promote `drift/base.rs::wait_until_settled` into `drift/mod.rs` with a `busy: &[&str]` parameter so `base.rs`
    (`&[]`), `conversation_rotation.rs` (unifying `wait_until_at_rest`), and `subagent_rejection.rs` share one settle
    helper.
  - Promote `drift/base.rs::child_argv` and `drift/base.rs::run_in_shell_mode` (adding a `turned: bool` parameter) into
    `drift/mod.rs`. Keep `base.rs`'s `ShellTree`/`ChainEntry` `/proc` parser separate (different contract).
  - Reuse `drift_cases!`, `run_case`, `profile`, `ordinary_selection`, `with_drift_supervisor`,
    `DriftEnv::with_session`, `Terminal::attach_with_width`, `Terminal::ready`, `split_nonce_prompt`, `send_prompt`,
    `wait_for_turn`, `hook_log_names_identity`, `pace()`, and `private_config.rs` mirrors (automatic for Grok and
    Antigravity).
- **`farhelm_supervisor::agent_kind::integration_for` & `AgentIntegration::hook_argv`:** Already `pub`; use directly to
  generate child hook arguments for Claude, Codex, and Muse without duplicating JSON/TOML/quoting code.
- **`scripts/run-harness-drift.py`:** Auto-discovers `drift::subagent_rejection::drift_<harness>`; no runner code edits
  required.

### Proposed PR stack

1. **`plan/drift-subagent-report-rejection/01-shared-drift-helpers`:** Generalize `reported_runtime_identity` for
   `pi:`/`omp:` (trimming the duplicate in `capture_timing_hooks.rs`), promote `wait_until_settled(busy)`, `child_argv`,
   and `run_in_shell_mode(turned)` into `drift/mod.rs`, and apply the `crates/farhelm/CONTRACT.md` manifest `depends`
   fixes (`crates/farhelm-supervisor/src/service/capture` and `crates/farhelm/src/hook`).
2. **`plan/drift-subagent-report-rejection/02-subagent-rejection-category`:** Add
   `crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs` (wired in `drift/mod.rs`) with per-harness
   native-subagent and shelled-out nested-agent descriptors, child script builders backed by
   `AgentIntegration::hook_argv` and `child_argv`, baseline-sliced hook-log verdict matchers (handling both
   `refused conflict ...`, `bad-payload subagent-report`, rival `acked ... ignored`, and zero foreign `committed`
   lines), exhaustive `#[warn(clippy::wildcard_enum_match_arm)]` coverage guard unit test, and unit tests for the
   matchers and builders. Run all six live cases
   (`python3 -B scripts/run-harness-drift.py --no-upgrade --category subagent_rejection`) and confirm every harness
   passes with positive witnesses.
3. **`plan/drift-subagent-report-rejection/03-retire-standalone-and-docs`:** Delete
   `real_claude_shelled_out_child_cannot_replace_the_session_conversation` and its seven standalone-only helpers
   (`screen`, `wait_for_agent_tui_ready`, `wait_for_reported_identity`, `hook_acked`, `resume_identity`,
   `assert_resume_names`, `real_claude_launch`) plus stale comments from
   `crates/farhelm/tests/e2e/real_agent_capture.rs`; replace the stale test name in `scripts/test-run-harness-drift.py`
   with a generic synthetic non-drift test name; document `subagent_rejection` in `docs/harness-drift-tests.md`; and
   remove the TODO entry from `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline — for example, adding production-crate edits, adding a new
`PrivateConfig` mirror mechanism, splitting into multiple categories, or changing how a harness runs hooks — or after
repeated corrective reviews of the same component, run a fresh-context review at the executing agent's own model and
effort with this charter verbatim:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure. A close
reuse-versus-duplication call within agreed scope is decided after reassessment and logged as `DECISION`; a material
scope expansion, weakened guarantee, or omitted required behavior is a block. Give any same-model sub-agent bounded
units within the outline; unapproved new mechanisms are outside its task.

## Checkout, resume protocol, and execution mode

- **Checkout identity:** This goal runs inside a checkout of `scode/farhelm` (the nearest Git worktree or jj workspace
  containing the executing session's working directory must have a remote pointing at `scode/farhelm`, comparing host,
  owner, and name). Confirm this first; if not, stop before touching any log and report. All project paths in this file
  are relative to the checkout the executing session runs in.
- **Resume protocol:** After confirming the checkout and claiming the plan per `plans/.agents/executing.md`, resolve the
  working log path by running `cargo xtask records path plan/drift-subagent-report-rejection` and using `log.md` inside
  that directory (`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill
  on that `log.md`. If the log already exists or open `plan/drift-subagent-report-rejection/*` PRs exist, cross-check
  against GitHub and jj state and run the resume check (`plans/.agents/executing.md`, "Executing one plan", step 7)
  before editing.
- **Execution mode (no-workhorse, explicit):** This goal explicitly selects **no-workhorse mode**
  (`plans/.agents/planning.md`). Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
  point; if `scode-galaxy-brain` is already active, stop it. Do not send any unit of your own decomposition to a weaker
  model or lower effort than your own. Same-model sub-agents at your own effort are allowed when they speed up
  independent investigations or bounded implementation (using separate worktrees/jj workspaces if concurrent writers
  would conflict; you still own the `jjstack` stack and every PR).
- **Exempt sub-agents (`plans/AGENTS.md`, "Sub-agents this file requires"):** The resume check, cold reads of Blocked
  questions and reports, mandatory spec-compliance reviews (`.agents/spec-compliance-review.md`, one per shard when
  sharded), the demanded per-PR review gate (Opus 5.5 high), and scope reassessment reviews (own model and effort) are
  required and exempt from any no-delegation demand.

## PR discipline, conventions, and review gate

- **Stack setup:** Follow `plans/.agents/executing.md`, "Executing one plan", steps 6 and 9, and the `jjstack` skill.
  Base the stack on `main@origin` (or the plan's own open `plan/drift-subagent-report-rejection/*` PRs when resuming),
  never on another plan's PRs. Use bookmarks `plan/drift-subagent-report-rejection/<nn>-<short-name>`. Keep every PR a
  draft; never mark ready and never merge. Restructure a PR in the stack rather than stacking a fixup PR on top
  (including open PRs from an earlier run). Never edit `plans/`.
- **Repo conventions:** Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (`releasing/changelog.d/`,
  `kind: none` if test/docs-only with nothing user-facing), "Tests and validation" (`.agents/validation.md`,
  `.agents/test-evidence.md`, `.agents/test-authoring.md`, `docs/test-sleep-check.md`), `docs/harness-drift-tests.md`,
  and `.agents/real-agent-tui.md`. Remember `python3 -B scripts/spec-for check` for any PR editing a spec manifest
  (`AGENTS.md`, "Tests and validation").
- **Mandatory per-PR review gate (Opus 5.5 high):** Before finishing any PR in the stack, run a single fresh-context
  reviewer on **Opus 5.5 at high effort** (natively if available, otherwise through `scode-harness-shellout`; do not
  hardcode a launch command). Supply the repo root (resolved at run time), the PR's commit range or bookmark, the
  private findings file path in your scratch directory, the full text of `.agents/test-authoring.md` verbatim
  (`AGENTS.md`, "Tests and validation"), and this charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address every valid finding in place (restructuring the PR rather than stacking fixes) before moving on.
- **Live drift run discipline:** Run
  `python3 -B scripts/run-harness-drift.py --no-upgrade --category subagent_rejection` against the installed vendor CLIs
  to prove all six cases pass live. If a case fails because of genuine vendor drift in production behavior rather than a
  test bug, do **not** silently alter production code or weaken assertions to force a pass — block per step 10 with the
  retained run ID and evidence. If a required vendor login or prerequisite is missing (`COULD NOT RUN`), block per step
  10 rather than claiming live verification passed.

## Resource watchdog

Start the `scode-build-goal` resource watchdog right after the resume protocol and before any heavy work or sub-agent
launch (`plans/.agents/outside-files.md`, "Files outside the repository"):

- **Paths (resolved at run time):** Resolve the watchdog script `scripts/watchdog` next to the `scode-build-goal`
  skill's `SKILL.md` with `realpath`. Place its status file at
  `farhelm-plan-drift-subagent-report-rejection-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/drift-subagent-report-rejection` record
  directory.
- **Watched paths and thresholds:** Pass `--path` for the executing checkout root, `$HOME`, `/tmp`, the parent directory
  holding the status file, your session scratch directory, and any worktree/build directory on another filesystem.
  Interval: 60s. Default alert levels (filesystem under 5 GiB free or under 10% while under 20 GiB; memory under 10%
  available while under 4 GiB).
- **Verification and harness mechanics:** Verify on throwaway status files in your scratch directory (`--interval 5`:
  `--synthetic-alert`, killed pid exit, and `--stall-after 2` `STALE`), then stop the throwaway runs. Use Monitor tools
  in Claude Code, `skillette-codex-wake-on-exit` in Codex, or the plain background sampler + `watchdog check` fallback
  on other harnesses. Run `watchdog check --status <file>` before every new workload launch and at natural boundaries.
  Act immediately on `ALERT`/`WORSE`/`STALE` by pausing launches and reclaiming owned scratch/build leftovers; record
  handles, status path, watched paths, and delivery mechanism in `log.md`, and stop owned monitors on close.

## Decision logging and unattended fallback

- Log every consequential implementation decision in `plan/drift-subagent-report-rejection`'s `log.md` with a scannable
  `DECISION` label and alternatives considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no harness
  question tool, no approval or plan-mode prompt, no "want me to ...?" offer. Resolve routine implementation forks
  within agreed scope, log them as `DECISION`, and carry on. Any fork only the maintainer can decide (a material scope
  expansion, weakened guarantee, omitted required behavior, unapproved product-rule change, genuine vendor drift
  requiring product changes, or missing vendor credentials preventing live verification) is a **block** per
  `plans/.agents/executing.md`, "Executing one plan", step 10. Things the maintainer should know and optional follow-ups
  go into the final report as statements.

## Done criterion

Every PR in the linear stack exists as a draft PR on `plan/drift-subagent-report-rejection/<nn>-<short-name>`, has
passed its Opus 5.5 high review gate, has passed validation (including all six live `subagent_rejection` cases) and the
mandatory execution-time spec-compliance review, and satisfies the latest `## Decisions` entry (if any). Delivering the
report is the executor's closing step (`plans/.agents/executing.md`, step 11), not part of this goal.

## Spec compliance

Planning-stage spec-compliance review found **no product-rule changes** and **no maintainer approvals needed**. Every
execution-time spec-compliance review (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) is mandatory:
run it on every PR that edits a spec file (PR 1's manifest update) before the push carrying that edit, and on the whole
stack before delivery. Any rule change not listed under **Must change** below that requires the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a **block** (step 10).

### Must honor

- `R-48XTJ` (`INTERNALS.md`): Use exhaustive `#[warn(clippy::wildcard_enum_match_arm)]` dispatch for per-harness logic
  in `drift/subagent_rejection.rs`; no `kind == X`, `matches!` over specific harnesses, or `_` arms in shared code.
- `R-JZ3D1`, `R-6HKFY`, `R-NVVVC`, `R-7NVTN` (`INTERNALS.md`): Clean up all child processes, PTY helpers, supervisors,
  and temp directories on exit and unwind; add no startup sweeps or inter-process locking.
- `R-WKWRY`, `R-B7SE2` (`crates/INTERNALS.md`): Keep `cargo clippy --all-targets -- -D warnings` green and run sessions
  inside `farhelm-teststate` directories with explicit terminal-host shutdown.
- `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`): Never write Farhelm hook files into the user's real
  vendor config; run Grok and Antigravity inside `PrivateConfig` mirrors.
- `R-0T985`, `R-569FE`, `R-RCF9H`, `R-X654M`, `R-039HR` (`CONTRACT/global.md`) and `R-55NEN`
  (`crates/farhelm-supervisor/CONTRACT.md`): Use existing local vendor logins only in opt-in drift tests, introduce no
  credential shipping or production outbound connections, refuse non-UTF-8 paths (no lossy conversion on
  `env.state.join("supervisor.sock")`), and use `supervisor.sock` inside the supervisor's state directory.
- `R-FEZ5T`, `R-NMAB1`, `R-0ZHE4`, `R-H7ARM`, `R-X4A5H`, `R-JCX4P`, `R-P6AC4`, `R-WH6NC`
  (`crates/farhelm-supervisor/src/service/capture/CONTRACT.md`) and `R-RGS9M`, `R-24QZG`, `R-S5SEF`, `R-SX2Z1`,
  `R-617YW`, `R-RAMF6`, `R-NEACN`, `R-Z5C7S` (`service/capture/INTERNALS.md`): Pin the foreground parent on Turn 1
  before child phases to avoid the unpinned child-first slot race; match `refused conflict ...` on rival selecting
  reports and treat rival `Stop` callbacks as `acked ... ignored` (never foreign `committed`); keep hook command lines
  and attribution matching intact.
- `R-M5VE1`, `R-86WE2`, `R-NVQND`, `R-2XD34`, `R-B8WFP`, `R-3ZGTQ` (`crates/farhelm/src/hook/CONTRACT.md`): Pass
  explicit `--session-id` and `--supervisor-socket` on shelled-out Muse child hooks (via `AgentIntegration::hook_argv`)
  and recognize `bad-payload subagent-report`.
- `R-T2GB1` (`crates/farhelm-supervisor/src/procs/CONTRACT.md`): Run children inside the session's real terminal-host
  ancestry so refusals exercise the corridor/pin rather than an anchor miss.
- `R-EZETZ` (`CONTRACT/notifications-notices.md`): Rejected subagent and shelled-out child reports must not post
  session-tracking notifications.
- `R-H4XZZ`, `R-8XGJP`, `R-JCVYT`, `R-4D6R9`, `R-KFY26`, `R-3VMY2`, `R-75ND8`, `R-5JTFV`, `R-AHMF8`, `R-TMZS8`
  (`CONTRACT/sessions-restart.md`): Rejected child reports leave stored identity, resume offer, and `resume_argv`
  untouched; leave vendor-owned state unmodified outside approved opt-in mirrors.
- Harness rules: Claude (`R-4425D`, `R-PEF8B`, `R-R4BC1`, `R-3RSJY`), Codex (`R-RA9ED`, `R-RA2K6`, `R-33R2M`, `R-X97H8`,
  `R-WB6GW`, `R-EFH4B`, `R-ZW5KV`, `R-SDCTZ`, `R-89EZQ`, `R-B30XK` — omit `--no-daemon` on `codex exec`), Muse
  (`R-9V221`, `R-SQ07F`, `R-5QE7A`), OMP (`R-D3WQT`, `R-KZNCQ`, `R-C75GB`, `R-A4311`, `R-QA4HN`, `R-YT575`, `R-TA0BV`,
  `R-KX083`), Grok (`R-SJG9F`, `R-ZWC3B`, `R-5JY58`, `R-J5WYD`, `R-BJG3D`, `R-4RW2Y`, `R-DZ94T` — always pass
  `--no-leader` on nested Grok), Antigravity (`R-J9N9H`, `R-4TKCD`, `R-F9NYV`, `R-8JX2B`).

### Must change

No rule text changes. Explicit manifest routing step (in PR 1, validated with `python3 -B scripts/spec-for check`):

- **`crates/farhelm/CONTRACT.md` (manifest `depends` only; no maintainer approval needed):**
  - Current `depends`:
    `["crates/farhelm-helm","crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-terminal-emulator","crates/terminal-host"]`
  - New `depends`: add `"crates/farhelm-supervisor/src/service/capture"` (exported through `crates/farhelm-supervisor`
    -> `service`) and `"crates/farhelm/src/hook"` (direct child module of `crates/farhelm`), so changes under
    `crates/farhelm/tests/e2e/real_agent_capture/` mechanically route `service/capture/CONTRACT.md`
    (`hook_report::parse_log_line`) and `hook/CONTRACT.md` (`R-M5VE1`, `R-86WE2`, `R-NVQND`, `R-2XD34`, `R-B8WFP`,
    `R-3ZGTQ`).

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): No — no wire message, framing, hello, grid stream, or stored launch change.
- `R-6D400` (terminal host wire): No — no terminal-host protocol, client tag, adoption/replay, or snapshot change.
- `R-RDJKN` (release site and web): No — no network endpoint or website fetch change.
- `R-ZM4W8` (persisted state): No — no schema, file format, state-dir layout, or default change.
- `R-QMPWJ` (running sessions): No — no change to what running sessions or resumed conversations read or accept.
- `R-C5698` (installer and updater layout): No — no installer, updater, uninstall, or release change.
- Wire/persisted/snapshot compatibility: No.
- Survives restart / running session after update: No.
- Installer/updater/Mac bundle/release site: No.
- CLI surface agents are taught / what an agent sees: No.
- Outbound connection / credential flow / trust decision / destructive action: No production change (opt-in local drift
  tests use existing local vendor logins per `docs/harness-drift-tests.md`, isolate Grok/Antigravity hook files in
  `PrivateConfig` per `R-J8PDG`/`R-TX2BM`, and pass `--no-leader` on nested Grok).
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": Yes — exhaustive
  `#[warn(clippy::wildcard_enum_match_arm)]` per-harness dispatch inside `drift/subagent_rejection.rs` (zero
  production-crate edits; opened `INTERNALS.md` `R-48XTJ` and `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`).

## Release note

No release note needed.

## Decisions

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim af1f86).
>
> ### What this plan is for
>
> Claude, Codex, Muse, OMP, Grok and Antigravity can all start children inside a Farhelm session: a native subagent, or
> a second copy of the agent CLI run from the agent's shell tool. Those children run in the session's process tree with
> its reporting credential. If Farhelm accepted a child's conversation report, Restart would resume the child's
> conversation instead of the one the user was working in. This plan adds a live drift-test category
> (`subagent_rejection`) that, for each of the six agents, has one session start a native subagent and a nested copy of
> the agent, and checks that the session still offers to resume exactly its own conversation afterwards. The plan's
> settled rule for the live run: a case that fails because Farhelm no longer matches the agent is drift, and blocks the
> plan rather than being worked around by loosening the test or changing product code.
>
> ### What execution found
>
> Five of the six cases pass live: Codex 0.175.0, Muse 1.4.28, OMP 19.4.10, Grok 1.0.106 and Antigravity 1.5.27 each ran
> a real subagent, and Farhelm refused every nested child's report.
>
> Claude Code 2.1.341 fails, and the cause is a Farhelm bug that any user of that Claude version can hit, not a test
> problem. Claude now always runs its subagents in the background, even when asked to wait for them. While a subagent
> runs, Claude shows the line "Waiting for 1 background agent to finish" above its input box, and Farhelm's Claude
> status reading correctly treats that line as work. But when the subagent finishes and the turn ends, that line stays
> in the transcript, a few lines above the "Worked for 6s · done" line and the empty input box. Farhelm's status reading
> looks at the few lines just above the input box, still finds the old "Waiting for" line there, and keeps showing the
> session as Running while Claude sits idle waiting for the user. It stays that way until enough new output pushes the
> line out of that window. In the test, the session never left Running within the three-minute turn limit (retained runs
> 4cda496f-041f-46c1-87ca-ce826df9db31, 99a81e17-a4f3-423f-bcd1-1b118e3306b0 and, on the final code,
> c7460c86-d8f0-48d7-927a-647ed77e0303).
>
> The child-rejection behavior itself works for Claude. On a throwaway build that skipped only that one wait (not part
> of any PR), the whole Claude case passed: the subagent ran, the nested `claude -p` started with Farhelm's hook, and
> Farhelm refused its report (run 9df99dd4-0e7f-4813-a25b-37b52c32aade).
>
> What is pushed: the shared test helpers (draft #5240) and the new category with all six cases, the Claude one included
> and unloosened (draft #5244). Both passed their review gate; the final live run passed Antigravity, Codex, Grok, Muse
> and OMP (runs 5e7ff86c-c546-4733-a620-cb3a1c85857d, b11cf4e6-e78d-44d7-ac6f-b86329bc1756,
> f554d681-9d51-4d6e-baa7-0cdf9f2334ed, 60ec54d2-7a6d-4fee-b318-fb1e1aa0fb69 and 69542c1b-181d-494f-973f-520d186c67c3).
> Not yet built: the last PR, which retires the old standalone Claude-only check of the same thing, documents the
> category in the drift-test docs and removes the TODO entry.
>
> The plan counts as done only when all six cases pass live, and it settled two things that bear on the options below:
> no product code changes, and no release note.
>
> ### The question
>
> How should this plan handle the Claude status bug?
>
> - **A. File it and finish the plan as a test-only change (recommended).** Add the bug to TODO.md's "Plan follow-ups"
>   bucket (where every TODO entry that comes out of a plan goes), written the way a drift run files drift: the Claude
>   version, the failing case, what Claude now draws against what Farhelm expects, the run IDs, and where the fix
>   probably goes (Claude's status reading). Then build the last PR as planned and deliver. This delivers short of the
>   plan's done test: the Claude case fails live until the fix lands, knowingly. Retiring the old standalone check loses
>   nothing that ran routinely, because it was never part of the drift runner, and the new Claude case does the same
>   nested-child check once the status bug is fixed. If you want the bug treated as more urgent, say so and the entry
>   goes in "Immediate" instead.
> - **B. Fix it in this plan.** Add a product PR that stops Claude's status reading from counting a "Waiting for ...
>   background ..." line that a finished turn has left behind (for example, by ignoring it when a later turn-end line
>   sits below it), with unit tests for the screens seen here and a changelog entry. Then the Claude case should pass
>   and the plan delivers with all six green. This reverses both settled points above (it changes product code and needs
>   a release note), and it widens a test plan into a change to how Farhelm reads Claude's status, the part of the
>   product that decides Running versus idle for every Claude session.
> - **C. Like A, but keep the old standalone Claude check** until the status fix lands, and retire it in that fix's plan
>   instead. The point would be to keep a live Claude check of the nested-child refusal that can pass in the meantime.
>   It was not re-run against Claude Code 2.1.341 during this plan; it starts no subagent, so it should not meet the
>   stale line, but that is unverified. The cost is leaving the plan's retirement step for later.
>
> I recommend A. The bug is real and users will see it, so it should be fixed soon, but it deserves its own plan with a
> review focused on Claude's status reading rather than riding inside a test plan.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

Take option A, with the entry filed in "Immediate".

- File the Claude status bug as a TODO.md entry in "Immediate", not "Plan follow-ups". This is real drift found by a
  drift test, and users of Claude Code 2.1.341 see it: a session that ran a subagent stays listed as Running while
  Claude waits for them. `docs/harness-drift-tests.md` files real drift in "Immediate", and this entry follows the same
  rule. Write it the way a drift run files drift: the Claude version, the failing case, what Claude now draws ("Waiting
  for 1 background agent to finish" left above "Worked for 6s · done" and the empty input box) against what Farhelm
  expects, the run IDs (4cda496f, 99a81e17, c7460c86, and the passing throwaway 9df99dd4), and where the fix probably
  goes (Claude's status reading).
- Leave the Claude case as it is, without loosening it, so it fails live until the fix lands. Build the last PR as
  planned: retire the old standalone Claude check, document the category, and remove the TODO entry this plan
  implements. Then deliver.
- The done criterion changes for this plan only: five of the six cases pass live, and the Claude case fails only on the
  status bug filed above. The report says so plainly. It names the passing runs, the failing Claude run on the final
  code, and the throwaway run showing that the refusal of nested reports itself works on Claude.
- No product code and no release note, as the plan settled.

Why not B: another plan in flight, `drift-status-dialog-detection`, is changing Claude's screen-reading rules right now.
A second change to the same reader, made inside a test plan, would collide with it and get only a test plan's review.
The fix decides Running versus idle for every Claude session, so it deserves its own plan and a review focused on that.
Why not C: the old standalone check was never part of the drift runner, so keeping it saves nothing that runs routinely,
and it is unverified on Claude Code 2.1.341.
