# Plan: Real-agent drift tests for wrapper prefixes and declared command launches

## Goal

Add opt-in real-agent drift test coverage under `crates/farhelm/tests/e2e/real_agent_capture/drift/` across two new
categories — `wrapper_prefix` and `declared_command` — covering all eight tracked terminal agents (`Claude`, `Codex`,
`Muse`, `Antigravity`, `GrokBuild`, `Omp`, `Goose`, and `Pi`), verify the new categories with non-ignored Rust
unit/guard tests and one live `--no-upgrade` drift run against the installed CLIs, update `docs/harness-drift-tests.md`
(and any touched runner tests or validation inventory entries), and remove the covered `Near term` entry from `TODO.md`.

### Source request (verbatim `TODO.md` entry)

- **Drift tests: wrapper prefixes and declared command launches.** Verify shell (`bash -c`) and `env` wrapper prefixes
  and declared command launches (`{farhelm_args}`, `{cwd}`, `{codex:trusted-cwd}`) end to end across agents,
  specifically proving conversation capture and Restart survive `exec`-based wrappers on Grok and OMP and resident
  wrappers on Claude, Codex, Muse, and Antigravity.

### Acceptance criteria

1. **Two registered drift categories:** `wrapper_prefix`
   (`crates/farhelm/tests/e2e/real_agent_capture/drift/wrapper_prefix.rs`) and `declared_command`
   (`crates/farhelm/tests/e2e/real_agent_capture/drift/declared_command.rs`) are registered in
   `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs` via `drift_cases!` and discovered by
   `python3 -B scripts/run-harness-drift.py --list`, each covering the eight tracked terminal agents (`Claude`, `Codex`,
   `Muse`, `Antigravity`, `GrokBuild`, `Omp`, `Goose`, `Pi`) and excluding untracked `OpenCode`, direct-agent
   `AntigravityAcp`, shells (`Bash`, `Zsh`), `Custom`, and retired harnesses (`Cursor`, `Grok`).
2. **`wrapper_prefix` end-to-end coverage:** Exercises `LaunchSelection::wrapper_prefix` through
   `farhelm_helm::compile_agent_launch` and the real supervisor in one 2-turn Start + Restart session per agent
   (combining an `env` sentinel and a `bash -c` wrapper so each case stays within `DEFAULT_CASE_BUDGET = 1000` s):
   - Uses an `exec`-based shell wrapper (`env` + `bash -c 'exec "$@"' _`, with raw words properly shell-quoted per
     `R-NQHRB`/`R-ERPMS`) on `GrokBuild`, `Omp`, `Goose`, and `Pi`.
   - Uses a **resident** shell wrapper (`env` + `bash -c '"$@"; rc=$?; exit $rc' _` or equivalent resident script that
     stays alive as an intermediary parent above the agent rather than `exec`ing it) on `Claude`, `Codex`, `Muse`, and
     `Antigravity` (`R-JJ44G`).
   - Proves the wrapper-injected environment variable reaches the launched session (and on `Codex` that the structured
     `app-server --listen stdio://` home probe runs through the wrapper per `R-T7RS3`/`R-JNRYZ`, keeping stdout clean,
     tolerating absent `FARHELM_SESSION_TOKEN`/`FARHELM_SUPERVISOR_SOCK`, and running cleanly on both probe and launch
     invocations).
   - Proves conversation capture, Stop, Restart, recall of a random code word (`RECALL-<label>`), and fresh post-Restart
     hook evidence for all eight agents via the shared tracked-Restart helper.
3. **`declared_command` end-to-end coverage:** Exercises `SessionLaunch::Command(CommandLaunch { ... })` validated via
   `SessionLaunch::validate_new` with a declared `LaunchHarness` and an explicit user-written `resume` command carrying
   `{conversation}` and `{farhelm_args}` (`R-4Y697`, `R-2XND9`, `R-C1SZ9`):
   - Proves `{farhelm_args}` expansion at spawn (`R-V7NRR`, `R-07Q6M`, `R-ZW5KV`, `R-QXYF0`, `R-Y307A`) and user-written
     `resume` command Restart, recall of a random code word, and fresh post-Restart hook evidence across all eight
     tracked agents.
   - Proves `{cwd}` single-quoted working-directory expansion on start and resume (`R-GR9KH`, `R-PGWQ6`) via a workspace
     marker file on the seven harnesses that tolerate a leading shell marker statement (`Claude`, `Codex`, `Muse`,
     `GrokBuild`, `Antigravity`, `Goose`, `Pi`); for `Omp`, starts the `CommandLaunch` directly with `omp` (or flagless
     `env NAME=value omp`) so its version-1 launch-program proof under `R-X4A5H` stays admitted without production
     runtime changes.
   - Proves `{codex:trusted-cwd}` on `Codex` (`R-AFG7P`, `R-B4ZCE`) by launching with `-c {codex:trusted-cwd}` in a
     fresh workspace and verifying no trust prompt appears (`TrustPolicy::FailOnPrompt`, reusing the `pub(super)` cues
     from `drift/workspace_trust.rs`), without overriding `CODEX_HOME` inline in the command text (`R-T7RS3`).
   - Preserves per-harness invariants: `--no-leader` explicit in `GrokBuild` start and resume commands (`R-ZWC3B`,
     `R-SJG9F`), private `GROK_HOME` mirror routing preserved in both start and resume commands (`R-J8PDG`, `R-TX2BM`),
     no `{antigravity:trusted-cwd}` in command launches (`R-9YE65`), and `GOOSE_MODE=auto` with empty `{farhelm_args}`
     on `Goose` resume (`R-Y307A`).
4. **Private configuration and cleanup invariants:** Both categories keep persistent hook files (`GrokBuild`,
   `Antigravity`) exclusively in `private_config::PrivateConfig` mirrors (`R-J8PDG`, `R-TX2BM`, `R-7241Y`), Delete every
   session (including `Codex`) on exit and panic via `env.with_session`, and use exhaustive
   `#[warn(clippy::wildcard_enum_match_arm)]` matches over `LaunchHarness` (`R-48XTJ`).
5. **Non-ignored unit/guard tests:** Deterministic tests (zero vendor turns) pass under
   `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` covering:
   - exhaustive harness-coverage guards for both categories,
   - `wrapper_prefix` composition via `compile_agent_launch` (including OMP adjacent-`env` collapse verified with
     `farhelm_proto::yolo::effective_program_index` so `PI_CONFIG_FILES` + `env` wrapper stays a single leading flagless
     `env`),
   - `declared_command` construction, `SessionLaunch::validate_new` acceptance and refusal cases (`R-TG9PR`, `R-14MQV`,
     `R-4Y697`, `R-2XND9`), OMP leading-program admission via `effective_program_index`, private `GROK_HOME` routing on
     both start and resume, and absence of inline `CODEX_HOME` overrides on `Codex`.
6. **Live verification with `--no-upgrade`:** Run
   `python3 -B scripts/run-harness-drift.py --no-upgrade --category wrapper_prefix --category declared_command` once
   against the installed CLIs (never upgrading installed agents). Passing cases confirm live end-to-end correctness; any
   agent lacking a local login or required CLI version reports `COULD NOT RUN` and is documented in the delivery report
   rather than blocking, whereas a `FAILED` case caused by a bug in the new test code is fixed before delivery.
7. **Docs and TODO cleanup:** `docs/harness-drift-tests.md` documents both new categories (and if
   `scripts/run-harness-drift.py` changes, `scripts/test-run-harness-drift.py` and `.agents/validation.md` update in the
   same PR per `AGENTS.md`, "Tests and validation"). `TODO.md` removes the covered `Near term` entry in the second PR.
   No production runtime code or spec rule changes.

## Decisions already made

- **Category layout:** Two separate categories (`wrapper_prefix` and `declared_command`), matching existing
  single-concern drift categories so either can be run independently with `--category`.
- **Agent coverage matrix:** All eight tracked terminal agents (`Claude`, `Codex`, `Muse`, `Antigravity`, `GrokBuild`,
  `Omp`, `Goose`, `Pi`); exclude untracked `OpenCode` and direct-agent `AntigravityAcp`.
- **Wrapper prefix session shape:** Combine `env` and `bash -c` into one 2-turn Start + Restart session per agent (fits
  within `DEFAULT_CASE_BUDGET = 1000` s with no custom runner budget needed and halves vendor turn cost).
- **Live CLI verification during execution:** Run the two new categories once live with `--no-upgrade` (never upgrades
  installed CLIs; `COULD NOT RUN` due to missing credentials or CLI version is recorded in the report rather than
  blocking).
- **Review gate:** Single fresh-context agent with the general review charter below on **Opus 5.5** at **high** effort.
- **Execution mode:** No-workhorse mode (settled for all Farhelm plans).
- **Release note:** `No release note needed.` (opt-in internal test coverage only; no user-facing change).

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and settled decisions:** Verbatim `TODO.md` entry and the seven decisions above.
- **Binding repository constraints:** `crates/farhelm/INTERNALS.md` (`R-J8PDG`, `R-TX2BM`, `R-7241Y`), `INTERNALS.md`
  (`R-48XTJ`, `R-NVVVC`), `crates/INTERNALS.md` (`R-B7SE2`, `R-WKWRY`), `CONTRACT/session-creation.md` (`R-1R3C6`,
  `R-TG9PR`, `R-14MQV`, `R-4Y697`, `R-2XND9`, `R-GR9KH`, `R-PGWQ6`), `CONTRACT/sessions-restart.md` (`R-JJ44G`,
  `R-H03G0`), `CONTRACT/harness-codex.md` (`R-07Q6M`, `R-AFG7P`, `R-T7RS3`, `R-MV6RX`, `R-33R2M`),
  `CONTRACT/harness-grok.md` (`R-WCS3E`, `R-SJG9F`, `R-ZWC3B`), `CONTRACT/harness-omp.md` (`R-QXYF0`, `R-D3WQT`),
  `CONTRACT/launch-agent-options.md` (`R-ERPMS`, `R-A2100`), `AGENTS.md`, "Tests and validation" (co-updating
  `.agents/validation.md` if `scripts/run-harness-drift.py` changes), and `.agents/test-authoring.md`.
- **Planner-proposed implementation choices:**
  - Extract the ~85-line tracked Start → settle → Stop → reconcile → Restart → recall → fresh-hook sequence from
    `drift/base.rs::check_base_session` into a shared helper in `drift/mod.rs` (parameterized by `TrustPolicy` and an
    optional post-ready hook) so `base`, `wrapper_prefix`, and `declared_command` share one copy rather than
    triplicating it.
  - Collapse adjacent leading flagless `env` words inside `with_drift_supervisor_core` in `drift/mod.rs` so combining
    OMP's `PI_CONFIG_FILES` update-override prefix with a test's `env` wrapper yields one leading flagless `env` block
    instead of `env ... env ...` (which `farhelm_proto::yolo::effective_program_index` classifies as `Unknown`).
  - Extract a plain `with_drift_fixture` helper in `drift/mod.rs` (owning tempdirs, private mirror, supervisor startup,
    and unwind-safe teardown) and have `with_drift_supervisor_core` delegate to it; let `declared_command` build its
    `SessionLaunch::Command` inside `run` using `env.state`, `env.private` redirects, and `update_override_prefix`
    rather than inventing a closure-based launch compiler abstraction.
  - Expose `composer_cues`, `extra_trust_prompt`, and `check_startup_through_composer` as `pub(super)` in
    `drift/workspace_trust.rs` (keeping `check_codex_trust_profile` private) so `declared_command` reuses Codex's
    trust-free startup check for `{codex:trusted-cwd}`.
  - Keep OMP unit guards on the already-`pub` `farhelm_proto::yolo::effective_program_index` instead of widening
    `pub(crate)` supervisor APIs.
  - Because both new categories run one 2-turn session per agent (~820–830 s worst case), both fit within
    `DEFAULT_CASE_BUDGET = 1000` s in `scripts/run-harness-drift.py` without adding `CATEGORY_BUDGETS` entries (note
    `scripts/test-run-harness-drift.py` asserts every `CATEGORY_BUDGETS` value is strictly greater than `1000`). If any
    case's recounted worst-case budget genuinely exceeds `1000` s, add its entry to `scripts/run-harness-drift.py`,
    update `scripts/test-run-harness-drift.py`, and update `.agents/validation.md` in that same PR.

### Planned PR stack (2 PRs)

1. **`plan/drift-wrapper-and-command-launches/01-wrapper-prefix-drift`**
   (`test: add wrapper-prefix real-agent drift tests`):
   - Extract the shared tracked-Restart helper from `drift/base.rs` into `drift/mod.rs` and collapse adjacent leading
     flagless `env` words in `with_drift_supervisor_core`.
   - Add `crates/farhelm/tests/e2e/real_agent_capture/drift/wrapper_prefix.rs` covering all eight tracked terminal
     agents (`exec`-based wrappers on `GrokBuild`, `Omp`, `Goose`, `Pi`; resident wrappers on `Claude`, `Codex`, `Muse`,
     `Antigravity`), verifying wrapper-injected env reachability, Codex `app-server` home probe compatibility,
     conversation capture, Restart, recall, and fresh post-Restart hook evidence, plus non-ignored unit/guard tests.
   - Register `mod wrapper_prefix;` in `drift/mod.rs` and document `wrapper_prefix` in `docs/harness-drift-tests.md`.
2. **`plan/drift-wrapper-and-command-launches/02-declared-command-drift`**
   (`test: add declared-command real-agent drift tests`):
   - Extract `with_drift_fixture` in `drift/mod.rs` and expose `pub(super)` Codex trust cues in
     `drift/workspace_trust.rs`.
   - Add `crates/farhelm/tests/e2e/real_agent_capture/drift/declared_command.rs` covering all eight tracked terminal
     agents via `SessionLaunch::Command(CommandLaunch { ... })` + `SessionLaunch::validate_new`: `{farhelm_args}`,
     `{cwd}` marker verification on start and resume (for the seven harnesses that tolerate a leading shell statement;
     `Omp` starts directly with `omp` or flagless `env ... omp`), `{codex:trusted-cwd}` trust-free launch on `Codex`,
     `--no-leader` + private `GROK_HOME` on `GrokBuild`, `GOOSE_MODE=auto` on `Goose`, and user-written `{conversation}`
     - `{farhelm_args}` resume commands proving Restart, recall, and fresh post-Restart hook evidence, plus non-ignored
       unit/guard tests.
   - Register `mod declared_command;` in `drift/mod.rs`, document `declared_command` in `docs/harness-drift-tests.md`,
     and remove the covered `Near term` entry from `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, modifying production supervisor, helm,
or proto code, changing `pub(crate)` visibility on supervisor internals, introducing a new wrapper framework or test
harness beyond `drift/mod.rs`, or splitting into a third category), run a fresh-context review at the executing
session's own model and effort using this exact charter:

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

Supply the verbatim request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). Repeated corrective reviews of the same component also require
reassessing its necessity before another repair round. A close reuse-versus-duplication call that planning did not
foresee is a routine fork within the agreed scope: decide it after reassessment and log it as `DECISION`. If a live
drift run exposes a real product bug in Farhelm or an upstream vendor CLI regression, do not silently expand this plan
into production runtime fixes — follow the unattended fallback below.

## The checkout

This goal runs inside the checkout the executing session runs in, identified as GitHub repository `scode/farhelm` (the
nearest Git worktree or jj workspace containing the working directory; a `.git` file counts as well as a `.git`
directory, and an enclosing checkout is never tried after the nearest fails). Confirm that the nearest checkout has a
remote pointing at `scode/farhelm` before doing anything else. If it does not, stop before the resume protocol, write
nothing, and report that the goal must be started from a checkout of `scode/farhelm`. Every project path in this goal
file is relative to that checkout's root.

## Resume protocol

Right after confirming the checkout and claiming the plan per `plans/.agents/executing.md`, find the plan's record
directory with `cargo xtask records path plan/drift-wrapper-and-command-launches` (`plans/.agents/outside-files.md`,
"Files outside the repository"). Its `log.md` is the working log; invoke the `agent-resumeable` skill with that `log.md`
path. If `log.md` already exists, read all of it and cross-check against GitHub (open
`plan/drift-wrapper-and-command-launches/*` PRs, VCS state, and any `## Decisions` on freshly fetched `main@origin`)
rather than starting over. If it does not exist, this is a fresh start.

## Execution mode

No-workhorse mode applies for the entire run. Do not send any unit of the executing agent's own decomposition to a
weaker model or a lower effort than the executing session's own, and do not invoke, load, or follow `scode-galaxy-brain`
or `scode-model-routing` at any point (if `scode-galaxy-brain` is already active, this explicit no-workhorse demand
stops it). Sub-agents at the executing session's own model and effort are allowed at the executing agent's judgment
(using separate worktrees or jj workspaces if concurrent writers could conflict), while the executing agent owns the
`jjstack` stack and every PR.

The following sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and by this goal file, and
are exempt from the no-delegation demand:

- the resume check (`plans/.agents/executing.md`, step 7),
- the cold reads of any Blocked question or delivery report (steps 10 and 11),
- the spec-compliance review (`.agents/spec-compliance-review.md`, steps 8 and 11),
- the per-PR review gate demanded below (Opus 5.5 at high effort),
- any scope reassessment review (at the executing session's own model and effort), and
- the final holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at
  `high` effort via Antigravity — skipped for this plan because it changes no user-visible in-app wording).

When a required model is unavailable as a native sub-agent type, launch it through `scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before any build, test, or delegation, start the `scripts/watchdog` Deno script
bundled with the `scode-build-goal` skill (resolve its path with `realpath` at run time) to watch memory and disk for
the rest of the run:

- **Status file:** `farhelm-plan-drift-wrapper-and-command-launches-watchdog.json` in the parent directory of the
  executing checkout (never inside the `plan/drift-wrapper-and-command-launches` record directory).
- **Watched paths (`--path`):** the root of the checkout the executing session runs in, `$HOME`, `/tmp`, the parent
  directory holding the status file, the executing session's scratch directory under `/tmp/farhelm-tmp/<id>/`, and any
  worktree or build directory created on another filesystem.
- **Interval and thresholds:** 60 seconds, with the script's default alert thresholds.
- **Wiring and verification:** Follow `scode-build-goal`, "Resource watchdog" for Claude Code (`Monitor` pairs), Codex
  (`skillette-codex-wake-on-exit`), or fallback (background sampler plus `watchdog check --status <file>` before every
  workload launch and at natural boundaries). Verify the delivery mechanism on throwaway scratch status files with
  `--interval 5` before starting the real monitors, stop any earlier session's live sampler on resume, act immediately
  on `ALERT`/`WORSE`/`STALE`/`ERROR`, and stop owned monitors when the plan closes.

## PR discipline and conventions

- Build the linear 2-PR stack with `jjstack` on bookmarks
  `plan/drift-wrapper-and-command-launches/01-wrapper-prefix-drift` and
  `plan/drift-wrapper-and-command-launches/02-declared-command-drift`, based on `main@origin` (or the plan's own open
  PRs on resume; never another plan's PRs, and never rebase onto `main@origin` mid-run or before delivery per
  `plans/.agents/executing.md`, steps 6, 8, and 11).
- Follow `AGENTS.md`, "Conventional Commits" (`test: ...`), "Changelog fragments" (none needed for `test:` with no
  user-facing effect), and "Tests and validation" (including `.agents/test-authoring.md`, `.agents/test-evidence.md`,
  `.agents/validation.md`, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter in
  `docs/test-sleep-check.md` since Rust tests change).
- Never mark a PR ready, never merge, never edit `plans/`, and never edit `website/src/content/docs/` or
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- Restructure affected PRs in place rather than stacking fixup PRs on top (including across resumed runs). Before every
  bookmark push, confirm the plan still carries your claim id via `queue status` and push
  `plan/drift-wrapper-and-command-launches` and `executor` records (`plans/.agents/executing.md`, step 9).

## Review gate

Before finishing each PR, delegate a review of its changes to a single fresh-context agent on **Opus 5.5** at **high**
effort (explicit demand; launch natively or via `scode-harness-shellout`). Supply the repo root (resolved at run time),
the PR's commit range or bookmark, the findings output file in your scratch directory, `.agents/test-authoring.md`
verbatim, and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding before moving on.

## Decision logging and unattended fallback

Log major implementation choices in the plan's `log.md` under a scannable `DECISION` label with the alternatives
considered.

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional closing offer, and no turn ending while waiting for
confirmation. Resolve routine implementation forks inside the agreed scope, log them as `DECISION`, and continue.
Whenever a decision only the maintainer can make arises — for example, a live drift run uncovering a real production bug
in Farhelm that requires runtime or spec changes outside this test-only plan, or an unlisted spec change qualifying
under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" — push consistent work and block per
`plans/.agents/executing.md`, step 10. If a live `--no-upgrade` case reports `COULD NOT RUN` because a vendor login or
required CLI version is unavailable on the executor host, do not block; record the exact verdict and evidence in the
delivery report. Record any upstream CLI drift, things to know, and possible follow-ups in the delivery report rather
than asking in conversation.

## Done criterion

The goal is achieved when both draft PRs exist on `plan/drift-wrapper-and-command-launches/*`, collectively satisfy all
seven acceptance criteria, have passed their Opus 5.5 high review gates, required validation (including
`check-test-sleeps.py`, non-ignored drift unit/guard tests, `scripts/test-run-harness-drift.py` if touched, and the live
`--no-upgrade` verification run), and spec-compliance reviews, remove the covered `TODO.md` entry in the last PR, and
satisfy the latest `## Decisions` entry if any. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

Reviewed at planning across
`python3 -B scripts/spec-for crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs scripts/run-harness-drift.py docs/harness-drift-tests.md`
and product parts `session-creation`, `sessions-restart`, `agent-integration`, `harness-codex`, and
`launch-agent-options` (plus lead verification of the remaining harness parts; no spec edits required).

### Must honor

- `R-J8PDG` (`crates/farhelm/INTERNALS.md`): Never write persistent hook files into real vendor configs; Delete every
  `Codex` session created in both `wrapper_prefix` and `declared_command` (via `env.with_session`) so per-launch
  profiles in real `$CODEX_HOME` are cleaned up.
- `R-TX2BM` & `R-7241Y` (`crates/farhelm/INTERNALS.md`), `R-KPPX6`, `R-VH2PB` (`CONTRACT/agent-integration.md`),
  `R-4RW2Y`, `R-DZ94T` (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`), `R-8637G`
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`): Run `GrokBuild` and `Antigravity` persistent hook setup
  only in their `PrivateConfig` mirrors with full-authority opt-in across both categories, ensuring private `GROK_HOME`
  is preserved on both start and resume commands in `declared_command` (not only via `launch_env`), and keeping the
  persistent-hooks guard intact.
- `R-48XTJ` (`INTERNALS.md`): Use exhaustive `#[warn(clippy::wildcard_enum_match_arm)]` matches over `LaunchHarness` /
  `AgentKind` for all per-harness dispatch in the new drift modules and refactored `drift/mod.rs` helpers.
- `R-NVVVC` (`INTERNALS.md`), `R-B7SE2` & `R-WKWRY` (`crates/INTERNALS.md`): Clean up sessions, terminal hosts, and
  tempdirs on every exit and panic path via `with_drift_fixture` and `env.with_session`, and keep
  `cargo clippy --all-targets -- -D warnings` green.
- `R-039HR` & `R-3EAYV` (`CONTRACT/global.md`), `R-6G6MQ`, `R-9GVWJ`, `R-TP897`
  (`crates/farhelm-supervisor/src/launch/CONTRACT.md`): Preserve valid UTF-8 paths and keep wrapper prefixes, command
  lines, and resume commands valid for non-login, non-interactive `bash -c` execution.
- `R-1R3C6` (`CONTRACT/session-creation.md`), `R-NQHRB` (`crates/farhelm-proto/src/launch/CONTRACT.md`), `R-ERPMS`,
  `R-A2100`, `R-2EJVX` (`CONTRACT/launch-agent-options.md`): Store shell-quoted raw words in
  `LaunchSelection::wrapper_prefix` (with no Farhelm placeholders inside wrapper prefixes), placed before `Goose`'s
  leading `env` words and before `Codex`'s `app-server` home probe, and collapse adjacent leading flagless `env` words
  in `with_drift_supervisor_core` so `Omp`'s update-override prefix and test `env` wrapper stay admitted.
- `R-TG9PR`, `R-A5AER`, `R-FZ2CQ`, `R-J5W6K`, `R-4Z1DT`, `R-9811D`, `R-14MQV`, `R-9J7NV`, `R-GR9KH`, `R-PGWQ6`,
  `R-4Y697`, `R-2XND9`, `R-C1SZ9`, `R-Q5K2X`, `R-T396D`, `R-BPK4S`, `R-TFMRJ`, `R-Z3TQ4`
  (`CONTRACT/session-creation.md`), `R-89FMC` (`crates/farhelm-proto/src/launch/CONTRACT.md`), `R-JB7V7`, `R-DHX8N`
  (`crates/farhelm-helm/src/launches/CONTRACT.md`), `R-JB9SF`, `R-F9K19`, `R-AB6EZ`, `R-CMP9H`
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`): Validate every `CommandLaunch` with
  `SessionLaunch::validate_new`; place `{farhelm_args}`, `{cwd}`, `{conversation}`, and `{codex:trusted-cwd}` as
  standalone unquoted Bash words; supply explicit user-written `resume` commands using each harness's resume selector
  around `{conversation}` plus `{farhelm_args}`; exclude `AntigravityAcp`, `Bash`, `Zsh`, `Custom`, and retired
  `Cursor`/`Grok`.
- `R-RA9ED`, `R-07Q6M`, `R-SDCTZ`, `R-TYPC1`, `R-0VWHZ`, `R-AFG7P`, `R-T7RS3`, `R-ZED3J`, `R-MDMWV`, `R-V4SDY`,
  `R-MV6RX`, `R-33R2M`, `R-WB6GW`, `R-BBB1K` (`CONTRACT/harness-codex.md`), `R-B4ZCE`, `R-ZW5KV`, `R-46AQ9`
  (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`), `R-JNRYZ`, `R-R2YMX`
  (`crates/farhelm-supervisor/src/launch/CONTRACT.md`), `R-32V9K`
  (`crates/farhelm-supervisor/src/service/capture/CONTRACT.md`): On `Codex` `wrapper_prefix`, ensure the wrapper passes
  `app-server --listen stdio://` cleanly with silent stdout, tolerates absent `FARHELM_SESSION_TOKEN` /
  `FARHELM_SUPERVISOR_SOCK` during the probe, and tolerates twice-per-spawn invocation; on `Codex` `declared_command`,
  do not expect a home probe or override `CODEX_HOME` inline in the command text, place `{farhelm_args}` where
  `--no-daemon` and `--profile` are valid, use `-c {codex:trusted-cwd}` for workspace trust, and expect capture only
  after the first prompt.
- `R-JJ44G`, `R-H03G0`, `R-75ND8`, `R-3XDE5`, `R-3VMY2`, `R-4JAN2`, `R-S249S` (`CONTRACT/sessions-restart.md`),
  `R-T2GB1` (`crates/farhelm-supervisor/src/procs/CONTRACT.md`), `R-YNEAA`, `R-X4A5H`
  (`crates/farhelm-supervisor/src/service/capture/CONTRACT.md`), `R-4425D`, `R-PEF8B` (`CONTRACT/harness-claude.md`),
  `R-9V221` (`CONTRACT/harness-muse.md`), `R-D3WQT`, `R-QXYF0` (`CONTRACT/harness-omp.md`): Use resident `bash -c` +
  `env` wrappers on `Claude`, `Codex`, `Muse`, and `Antigravity` and `exec`-based wrappers on `GrokBuild`, `Omp`,
  `Goose`, and `Pi`; start `Omp`'s `declared_command` with `omp` (or flagless `env NAME=value omp`) so its version-1
  launch-program proof stays admitted without layout repair, verifying `{cwd}` marker expansion on the other seven
  harnesses.
- `R-WCS3E`, `R-SJG9F`, `R-ZWC3B`, `R-5JY58`, `R-VCH5M` (`CONTRACT/harness-grok.md`), `R-J5SR4`
  (`CONTRACT/agent-integration.md`), `R-XQKAZ` (`crates/farhelm-supervisor/src/launch/CONTRACT.md`): Target `GrokBuild`
  (2.x) only, passing `--no-leader` explicitly in `declared_command` start and resume commands.
- `R-9YE65`, `R-V7NRR`, `R-Y307A` (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`), `R-NGR72`
  (`CONTRACT/harness-antigravity.md`), `R-K1R78` (`CONTRACT/harness-goose.md`), `R-SRHNS`
  (`CONTRACT/session-creation.md`), `R-ANBTV` (`crates/farhelm-supervisor/src/launch/CONTRACT.md`): Do not use
  `{antigravity:trusted-cwd}` in `declared_command` (it stays literal); pass `GOOSE_MODE=auto` on `Goose` and let its
  resume expand `{farhelm_args}` to empty while `LaunchSpec.env` controls the persisted reporter.

### Must change

None.

### Concern answers

- `R-3BX7G` (helm/supervisor wire), `R-6D400` (terminal/agent host wire), `R-RDJKN` (release site/feedback), `R-ZM4W8`
  (persisted state/schemas), `R-QMPWJ` (older session/resume compatibility), `R-C5698` (installer/updater/release): all
  **no** — test-only changes exercising existing `SessionLaunch::Agent` and `SessionLaunch::Command` contracts.
- Path-independent concerns:
  - Wire/persisted format or snapshot fixtures, restart survival, installer/Mac bundle/release site, agent CLI/terminal
    view, product outbound connections/credentials/trust/destructive actions: all **no** (opt-in drift tests run local
    CLIs in private mirrors per `R-J8PDG`/`R-TX2BM` without changing product code).
  - Per-harness or per-provider branch outside mapped places: **no** — all per-harness dispatch in the new drift modules
    uses exhaustive `#[warn(clippy::wildcard_enum_match_arm)]` matches over `LaunchHarness` (`R-48XTJ`).

Execution-time spec-compliance reviews follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed in `### Must change` that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
