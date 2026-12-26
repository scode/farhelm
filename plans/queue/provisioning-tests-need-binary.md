# Require a built `farhelm` binary in host provisioning tests

NOTE: This is a plan for an unattended run, not a spec. The module spec tree (`AGENTS.md`, "Farhelm agent instructions")
stays authoritative over anything this file says, except where this file carries a spec edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

## Checkout and resume protocol

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at `scode/farhelm` (SSH and
HTTPS URLs both match, with or without `.git`). If none does, stop before the resume protocol, write nothing (no log
either), and say that the goal must be started from a checkout of `scode/farhelm`. Every project path in this file is
relative to the root of the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, "Executing one plan". Once you hold the plan's claim, run
`cargo xtask records path plan/provisioning-tests-need-binary`; `log.md` in that directory is this plan's working log
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that
`log.md` path. If `log.md` already exists, read all of it and resume where the previous session left off, cross-checking
against VCS state and any open `plan/provisioning-tests-need-binary/*` PRs rather than starting over. If it does not
exist, this is a fresh start.

## Execution mode, PR discipline, and watchdog

- **No-workhorse mode (explicit maintainer requirement):** Do not send any unit of your own decomposition to a weaker
  model or lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
  any point; if galaxy-brain is already active, stop it (this file is the maintainer's instruction to do so). Sub-agents
  at your own model and effort are allowed whenever they finish work sooner without costing quality (concurrent writers
  use separate worktrees or jj workspaces whose results you merge back). Launch any model you cannot reach natively via
  `scode-harness-shellout`. You own the stack and every PR.
- **Exempt reviews:** The review gate below, scope reassessment (at your own model and effort), and the sub-agents
  listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review,
  user-facing text review) are exempt from any delegation ban.
- **PR discipline:** Build a linear stack of draft PRs using the `jjstack` skill on `main@origin` (or on this plan's own
  open PRs when resuming), never on another plan's PRs. Use the bookmark
  `plan/provisioning-tests-need-binary/<nn>-<short-name>`. Restructure any PR that needs fixing instead of stacking a
  correction on top. Never mark a PR ready and never merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments", and "Tests and validation" (plus `.agents/test-evidence.md` and `.agents/validation.md`). Never edit
  anything under `plans/`, `website/src/content/docs/` (except `custom-agent-contract.md`), or `scripts/docs-shots/`.
- **Decision logging:** Log every non-trivial design choice as `DECISION` in the working log with the alternatives
  considered.
- **Resource watchdog:** Right after the resume protocol and before any delegation or large build, arm the watchdog
  script `scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` (with symlinks resolved via `realpath`),
  following `scode-build-goal`, "Resource watchdog". Status file:
  `farhelm-plan-provisioning-tests-need-binary-watchdog.json` in the parent directory of the executing checkout (never
  inside the record directory). Watched paths: the executing checkout root, `$HOME`, `/tmp`, the status file's parent
  directory, your scratch directory, and any worktree/build directory on another filesystem. Interval: 60 seconds,
  default alert levels.

### Scope reassessment

Before implementing a substantial departure from the outline below (a new subsystem, persistent state, compatibility
layer, or duplicate of an existing mechanism), or after repeated corrective reviews of the same component, run a
fresh-context sub-agent at your own model and effort with this charter in full, supplying this file, the current diff,
what changed and why, and the simpler alternative ruled out:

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

### Review gate

Before finishing any PR, run one fresh-context reviewer on **Opus at high effort** (explicit demand; launch natively or
via `scode-harness-shellout`). Supply the checkout root, commit range, output findings path in your scratch directory,
this file's goal/decisions/outline, the full text of `.agents/test-authoring.md` whenever tests or fixtures changed, and
this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve all findings before moving on, then run the spec-compliance review per `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11.

### Unattended fallback

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, and no turn that ends waiting for a reply (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope yourself and log them as `DECISION`. If a decision only the
maintainer can make is needed (a material scope change, weakened guarantee, omitted behavior, or an unlisted rule change
that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push what is consistent and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things worth knowing and possible follow-ups in the
delivery report as statements.

## Goal

Move the three real host install, update, and uninstall tests out of `crates/farhelm-helm/src/provisioning.rs` into
`crates/farhelm/tests/provisioning_real.rs` so Cargo always builds a fresh `farhelm` binary and provides
`env!("CARGO_BIN_EXE_farhelm")` under both `cargo nextest` and `cargo test`, eliminating silent `SKIPPED` green passes
and stale debug binaries while preserving `FARHELM_TEST_BINARY` for `scripts/test-provision-centos.sh`.

Original `TODO.md` entry (verbatim):

> **Make the three host install, update, and uninstall tests fail loudly instead of silently skipping when `farhelm` is
> not built.** Commit `d827e57d0` (`#6196`) already fixed `debug_farhelm()` in `crates/farhelm-helm/src/provisioning.rs`
> to walk up five ancestors for Rust 1.100+'s test binary layout, but its callers still print `SKIPPED` and return green
> whenever the workspace debug `farhelm` binary has not been built yet. Locate or build the binary automatically (or
> fail loudly when it is missing) so ordinary runs cannot silently pass without exercising host install, update, and
> uninstall. From plan `direct-agent-antigravity-questions`.

### Acceptance criteria

- `uninstall_stop_ends_a_live_terminal_host`, `provisioning_and_update_over_ssh_preserve_an_operable_session`, and
  `local_provisioning_and_update_preserve_a_running_session` live in `crates/farhelm/tests/provisioning_real.rs` and
  resolve the `farhelm` binary from `FARHELM_TEST_BINARY` (if set, asserting `is_file()`) or
  `PathBuf::from(env!("CARGO_BIN_EXE_farhelm"))` (asserting `is_file()`). None of them can silently skip when the binary
  is missing.
- Genuine substrate skips (unavailable systemd user manager on the local provisioning test, unavailable SSH destination
  on the SSH provisioning test) remain unchanged.
- A unit test (using an injected lookup helper, never mutating process environment variables) verifies that a missing
  configured `FARHELM_TEST_BINARY` path panics loudly.
- `debug_farhelm()` is removed from `crates/farhelm-helm/src/provisioning.rs`, and unused
  `terminal-host.workspace = true` is removed from `crates/farhelm-helm/Cargo.toml`'s `[dev-dependencies]`.
- Minimal `#[cfg(feature = "test-seams")] #[doc(hidden)]` re-exports in `crates/farhelm-helm/src/lib.rs` (a single
  `provisioning_test_seams` module plus a narrow `run_stop_step_in_fixture_home` helper for
  `uninstall_stop_ends_a_live_terminal_host`) keep `test-seams = []` with zero added crate dependencies (`R-8F135`) and
  never enter shipped `farhelm` or `farhelm-desktop` binaries (`R-F84Q2`, `R-20YJ5`).
- `scripts/test-provision-centos.sh` updates both `test_filter` (line 76) and the `-E` filter (line 510) to select
  `package(farhelm) & binary(provisioning_real) & test(=$test_filter)` while keeping
  `--workspace --exclude farhelm-desktop`.
- `crates/farhelm-helm/src/provisioning/CONTRACT.md` claims `crates/farhelm/tests/provisioning_real.rs` (`[[owns]]` with
  `tag = "permanent"`), and all five `enforced_by` targets (`R-1GV0H`, `R-B0KKN`, `R-K532M`, `R-VN3V4`, `R-W9YGA`) point
  to `crates/farhelm/tests/provisioning_real.rs` with `python3 -B scripts/spec-for check` passing cleanly.
- The covered `TODO.md` entry is removed in this PR.

## Decisions already made

### By the maintainer (2026-12-26)

- **Architecture (Option A):** Move the three tests to `crates/farhelm/tests/provisioning_real.rs` using
  `env!("CARGO_BIN_EXE_farhelm")` with `FARHELM_TEST_BINARY` override checked first.
- **Review gate:** Single fresh-context reviewer on Opus at high effort.
- **Release note:** `No release note needed.` (test-infrastructure only; use `test:` PR title type, no changelog
  fragment needed unless required).

### Repository constraints

- `R-8F135` (`crates/INTERNALS.md`): `farhelm-helm` must never gain a normal or build dependency on `farhelm-supervisor`
  (including under `--all-features`). `scripts/check-crate-layering.py` must pass.
- `R-F84Q2`, `R-20YJ5` (`crates/CONTRACT.md`): Shipped `farhelm` and `farhelm-desktop` binaries carry no test fixtures
  or `test-seams` (`crates/farhelm/Cargo.toml` enables `test-seams` only in `[dev-dependencies]`).
- `R-NK9MM`, `R-V1DGV` (`crates/farhelm-helm/src/provisioning/INTERNALS.md`): `scripts/test-provision-centos.sh` must
  still run the SSH provisioning/update test against the musl-static `farhelm` payload via `FARHELM_TEST_BINARY`.
- `R-WKWRY`: `cargo clippy --all-targets -- -D warnings` and `cargo clippy -p farhelm --bins -- -D warnings` must both
  pass with and without `test-seams`.
- `AGENTS.md`, "Tests and validation": Check `.agents/validation.md` and `.agents/run-all-tests.md` when touching
  `scripts/test-provision-centos.sh` and update them if any entry mentions the old test location.

## Implementation outline

One PR on `main@origin`:

1. **`plan/provisioning-tests-need-binary/01-move-real-provisioning-tests`** —
   `test(provisioning): move real binary tests to farhelm crate`
   - `crates/farhelm-helm/src/lib.rs` & `crates/farhelm-helm/src/provisioning.rs`:
     - Group the minimal `#[cfg(feature = "test-seams")] #[doc(hidden)]` re-exports needed by `real_provisioning_case`
       into one `#[cfg(feature = "test-seams")] #[doc(hidden)] pub mod provisioning_test_seams` (using a
       `SystemBackend::with_launcher` builder rather than exposing struct fields, `ProvisioningTarget::is_remote()`
       rather than exposing `access::RemoteRoute`, and keeping `ProvisioningService::injected`,
       `plan_update_for_local_executor_tests`, and `SystemBackend::with_simulated_linger` gated behind
       `#[cfg(any(test, feature = "test-seams"))]`), with `test-seams = []` and zero new dependency edges.
     - Share `wait_real_run`, `RunProgressWatch`, `STEP_STALL_TIMEOUT`, `OVERALL_RUN_DEADLINE`, `wait_real_client`, and
       `through_the_current_connection` via `#[cfg(any(test, feature = "test-seams"))]` so `macos_real_tests.rs`
       (staying in `farhelm-helm`) and `crates/farhelm/tests/provisioning_real.rs` share one copy without duplicating
       ~240 lines.
     - Expose one narrow `#[cfg(feature = "test-seams")] #[doc(hidden)]` helper (`run_stop_step_in_fixture_home(...)`)
       for `uninstall_stop_ends_a_live_terminal_host` so `FixtureHomeLauncher`, `ssh_stand_in`, `SystemBackend` fields,
       `LingerBehavior`, `ProvisioningTarget::ssh`, and `ProvisioningBackend::stop` stay private inside `farhelm-helm`
       with zero duplication.
     - Move `uninstall_stop_ends_a_live_terminal_host`, `provisioning_and_update_over_ssh_preserve_an_operable_session`,
       `local_provisioning_and_update_preserve_a_running_session`, and `teardown_guard_runs_on_failure` (which tests
       `UnitGuard::drop`, has no `enforced_by` citations, and uses no `farhelm-helm` internals) together with
       `UnitGuard` and its socket/process teardown helpers out of `crates/farhelm-helm/src/provisioning.rs` into
       `crates/farhelm/tests/provisioning_real.rs`, avoiding ~250 lines of `UnitGuard` duplication.
     - Remove dead `debug_farhelm()` from `provisioning.rs`.
   - `crates/farhelm-helm/Cargo.toml`:
     - Remove `terminal-host.workspace = true` from `[dev-dependencies]` (confirming no remaining caller in
       `farhelm-helm`) and update the `farhelm-supervisor` dev-dependency comment (still needed by manager and
       Tensorlake tunnel tests, no longer by `provisioning.rs`).
   - `crates/farhelm/tests/provisioning_real.rs`:
     - Implement a pure helper `resolve_farhelm_binary(override_env: Option<OsString>, cargo_bin: &str) -> PathBuf`
       checked by a unit test for missing override paths (zero process environment mutation).
     - Update the docstring of `uninstall_stop_ends_a_live_terminal_host` so it no longer mentions printing `SKIPPED`
       when the binary is missing.
     - Keep all assertions, `UnitGuard`/`RealHostsGuard`/`FixtureRoot` teardown guards, and genuine systemd/SSH
       substrate checks intact.
   - `scripts/test-provision-centos.sh`:
     - Line 76: `test_filter=provisioning_and_update_over_ssh_preserve_an_operable_session`
     - Line 495: update the stale `not '-p farhelm-helm'` comment to reflect `farhelm` / `provisioning_real`.
     - Line 510: `-E "package(farhelm) & binary(provisioning_real) & test(=$test_filter)"` (keeping
       `--workspace --exclude farhelm-desktop` on line 509).
     - Inspect `.agents/validation.md`, `.agents/run-all-tests.md`, and `.agents/narrow-tests.md` and update any
       reference to the moved tests.
   - Spec/manifest updates:
     - `crates/farhelm-helm/src/provisioning/CONTRACT.md`: add `[[owns]]` entry (`tag = "permanent"`) claiming
       `crates/farhelm/tests/provisioning_real.rs`; update `enforced_by` on `R-K532M` and `R-VN3V4` to
       `test:/crates/farhelm/tests/provisioning_real.rs::...`.
     - `crates/farhelm-helm/src/provisioning/INTERNALS.md`: update `enforced_by` on `R-W9YGA` to
       `test:/crates/farhelm/tests/provisioning_real.rs::uninstall_stop_ends_a_live_terminal_host`.
     - `CONTRACT/hosts-provisioning.md`: update `enforced_by` on `R-1GV0H` and `R-B0KKN` to
       `test:crates/farhelm/tests/provisioning_real.rs::provisioning_and_update_over_ssh_preserve_an_operable_session`.
   - Remove the covered entry from `TODO.md`.

## Done criterion

The PR exists and passes:

- `python3 scripts/record-test-run.py -- cargo nextest run --locked -p farhelm --test provisioning_real` (inspecting
  retained output to confirm `uninstall_stop_ends_a_live_terminal_host` and the local/SSH tests actually exercised their
  substrates where available, never silently skipping on a missing binary)
- `python3 scripts/record-test-run.py -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(/provisioning::/)'`
- `cargo clippy --locked -p farhelm-helm -p farhelm --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`
- `python3 -B scripts/check-crate-layering.py`, `python3 -B scripts/spec-for check`,
  `bash -n scripts/test-provision-centos.sh`, `shellcheck scripts/test-provision-centos.sh` (if installed),
  `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py` (if `.agents/` touched), and
  `scripts/test-provision-centos.sh` if Docker is available on the executing host (otherwise note in the report why
  skipped).
- Opus high review gate and step-8/step-11 spec-compliance review, plus any latest `## Decisions` entry. (No user-facing
  text changes, so the user-facing text review does not apply.)

## Spec compliance

Planning routing commands:

- `python3 -B scripts/spec-for crates/farhelm-helm/src/provisioning.rs crates/farhelm-helm/src/lib.rs crates/farhelm-helm/Cargo.toml crates/farhelm/Cargo.toml scripts/test-provision-centos.sh`
- `python3 -B scripts/spec-for --part hosts-provisioning`

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change` below, if
it meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-8F135` (`crates/INTERNALS.md`): `farhelm-helm` gains no normal or build dependency on `farhelm-supervisor`
  (including under `--all-features`).
- `R-F84Q2`, `R-20YJ5` (`crates/CONTRACT.md`): Shipped `farhelm` and `farhelm-desktop` binaries carry no test fixtures
  or `test-seams`.
- `R-NK9MM`, `R-V1DGV`, `R-SVF5R` (`crates/farhelm-helm/src/provisioning/INTERNALS.md`):
  `scripts/test-provision-centos.sh` runs `provisioning_and_update_over_ssh_preserve_an_operable_session` against the
  musl-static `farhelm` via `FARHELM_TEST_BINARY` checked before `CARGO_BIN_EXE_farhelm`, failing on `SKIPPED` or zero
  tests.
- `R-1GV0H`, `R-B0KKN` (`CONTRACT/hosts-provisioning.md`), `R-K532M`, `R-VN3V4`
  (`crates/farhelm-helm/src/provisioning/CONTRACT.md`), and `R-W9YGA`
  (`crates/farhelm-helm/src/provisioning/INTERNALS.md`): All test assertions, teardown guards, and `enforced_by` targets
  stay intact and valid.
- `R-WKWRY` (`crates/INTERNALS.md`): Clippy passes with and without `test-seams`.
- `R-7NVTN` (`INTERNALS.md`): No start-up sweep, inter-process lock, or ownership marker added to user-facing product
  code.

### Must change

No rule wording or obligation changes. Manifest and `enforced_by` updates (routine, no maintainer spec gate):

- `crates/farhelm-helm/src/provisioning/CONTRACT.md`: add `[[owns]]` (`tag = "permanent"`) for
  `crates/farhelm/tests/provisioning_real.rs`; update `enforced_by` on `R-K532M` and `R-VN3V4`.
- `crates/farhelm-helm/src/provisioning/INTERNALS.md`: update `enforced_by` on `R-W9YGA`.
- `CONTRACT/hosts-provisioning.md`: update `enforced_by` on `R-1GV0H` and `R-B0KKN`.

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All No (test infrastructure only).
- Path-independent concerns: All No (no wire, persistence, restart, installer/updater, CLI, outbound, trust, or
  per-harness/provider changes).

## Release note

No release note needed.
