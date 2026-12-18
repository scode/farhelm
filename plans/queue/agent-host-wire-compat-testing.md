# Set agent-host wire compatibility testing bar

## Goal

Bring `crates/agent-host/` to full testing-bar parity with `crates/terminal-host/` (since running agent hosts outlive
Farhelm upgrades the same way terminal hosts do): add a frozen-contract spec-bounds test, run `agent-host` and
`farhelm --test agent_host_entry` in the focused macOS CI job, execute the one-time coverage and mutation baselines
(with systemd-scope containment and `libc::kill` line checks), add tests to reach at least 95% line coverage and kill
actionable mutants, document the baseline and acceptable survivors in `crates/agent-host/TESTING.md`, and resolve the
`open-question:` on `R-1JM4B`.

### Acceptance criteria

- `crates/agent-host/tests/spec_bounds.rs` parses `crates/agent-host/CONTRACT.md`'s 8 frozen byte-only bounds in
  `### R-44FSA: Resource bounds` plus `MAX_ERROR_MESSAGE` (`1024`) and asserts they match `agent_host::protocol::*`
  constants. (`src/tunables.rs` is left to its existing compile-time assertions and `R-WK4CM`.)
- `.github/workflows/ci.yml`'s `uninstall-macos` job runs `cargo nextest run -p agent-host` and
  `cargo nextest run -p farhelm --test agent_host_entry`, wrapped in `scripts/record-test-run.py` inside the existing
  `macOS terminal host tests` step (so failure evidence is retained), and `.agents/validation.md` and
  `.agents/run-all-tests.md` are updated in the same PR.
- One-time coverage baseline via `cargo +nightly llvm-cov -p agent-host --branch --summary-only -- --test-threads=1`
  reaches **at least 95% line coverage** (branch coverage reported only; no fault-injection layer added for syscall
  failure paths).
- One-time mutation testing baseline via `cargo-mutants 27.1.0` on Linux (under the containment and `libc::kill`
  guardrails below) is completed; every actionable/non-equivalent surviving mutant is killed by a test (verified with
  `--file` and `--re`), and every accepted survivor is recorded by function and mutation text (not line number) with
  rationale in `crates/agent-host/TESTING.md`.
- `crates/agent-host/TESTING.md` records `agent-host`-specific suites, `coverage(off)` exclusions, baseline line/branch
  coverage numbers, mutation baseline summary, and accepted survivors — cross-referencing `R-1JM4B`,
  `.agents/validation.md`, and `crates/terminal-host/TESTING.md` rather than duplicating shared instructions.
- `.agents/validation.md` and `.agents/run-all-tests.md` widen their existing manual `terminal-host` coverage and
  mutation bullets to cover both `terminal-host` and `agent-host` (added in PR 3 once `TESTING.md` exists, so PR 1
  carries no dangling link).
- `crates/agent-host/INTERNALS.md` (`R-1JM4B`) is updated to remove the `open-question:` and state the full testing bar
  (including `tests/spec_bounds.rs`, `TESTING.md`, >= 95% line coverage with branches reported only, mutation testing
  when the crate changes, and the focused macOS CI job), and `spec-lore/crates/agent-host/HISTORY.md` records the
  maintainer's confirmation (`R-SMCM7`).
- Every PR touching `crates/agent-host/` carries a written `R-D5JYH` justification in its PR description.
- No `crates/agent-host/src/` edits are made solely for coverage or fault injection, and no `tests/golden/v1/` files are
  modified.
- The source `TODO.md` entry is removed in PR 3.

## Original request and decisions already made

### Source TODO entry (verbatim)

- **Decide the testing bar for `agent-host` wire compatibility.** Running `agent-host` processes outlive Farhelm
  upgrades just like `terminal-host` (`R-1JM4B` in `crates/agent-host/INTERNALS.md`). Decide whether `agent-host` should
  adopt `terminal-host`'s full bar (at least 95% line coverage, mutation testing, and running in the focused macOS CI
  job), a protocol-only bar (recommended in the `directly-integrated-harnesses-acp` report), or stay at its current
  unit, binary, property, and golden wire-fixture tests.

### Maintainer instruction (verbatim)

> My general opinion is we probably should hold the same bar. It was something that I forgot about when the new agent
> host was introduced. We probably want some rough equivalent of parity with what we have for terminal host, but I'm
> open to your assessment here.

### Settled decisions (from planning questions page)

1. **Testing bar (`R-1JM4B`):** Full parity with `terminal-host` — >= 95% line coverage (branch coverage reported only;
   no fault-injection layer for syscall failure paths), mutation testing when the crate changes (every surviving mutant
   killed or recorded in `TESTING.md`), `tests/spec_bounds.rs`, and the focused macOS CI job (`uninstall-macos`).
2. **Mutation-testing safety guardrails:** Run on Linux inside a `systemd-run --user --scope` with `CPUQuota=400%`,
   `TasksMax=512`, `MemoryMax=8G`, `nice -n 19`, `RUST_TEST_THREADS=1`, `--timeout 120`, `--jobs 2`, and `TMPDIR` in
   scratch, stopping the scope on completion or interruption. Before executing `cargo mutants`, run
   `cargo mutants --list` and inspect/exclude any mutant on the two `libc::kill` lines
   (`crates/agent-host/src/spawn.rs:218` in `kill_child_group`, and `crates/agent-host/src/host.rs:376`).
3. **Baseline execution:** Run the full ~4–5 hour baseline and close gaps in this plan.
4. **`tests/spec_bounds.rs` scope:** Frozen `CONTRACT.md` bounds only (the 8 byte bounds in `R-44FSA` +
   `MAX_ERROR_MESSAGE = 1024`).
5. **Review gate:** Single fresh-context `gpt-6.3-astra` agent at `medium` effort with the general review charter.
6. **Release note:** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled decisions:** Full parity with `terminal-host`, running the baseline in this plan,
  systemd-scope + `TasksMax=512` + `MemoryMax=8G` + `libc::kill` inspection/exclusion guardrails, frozen `CONTRACT.md`
  bounds only in `spec_bounds.rs`, `gpt-6.3-astra` `medium` review gate.
- **Binding repository constraints:** `crates/agent-host/CONTRACT.md` (`R-D5JYH`, `R-6Z86Z`, `R-44FSA`, `R-BEYC2`),
  `crates/agent-host/INTERNALS.md` (`R-TTX9Q`, `R-1JM4B`, `R-TWWZA`, `R-WK4CM`), `crates/terminal-host/SPEC.md` (shared
  lifecycle frames), `SHARED/running-sessions.md`, `INTERNALS.md` (`R-SMCM7`, `R-6HKFY`, `R-WT484`), `AGENTS.md`
  (editing `.github/workflows/ci.yml` updates `.agents/validation.md` and `.agents/run-all-tests.md` in the same change;
  `.agents/test-authoring.md` and `scripts/check-test-sleeps.py`).
- **Planner-proposed implementation choices:** Keep `tests/spec_bounds.rs` as a separate standalone test file in
  `crates/agent-host/` (do not share across standalone crates, honoring `R-TTX9Q`); widen the existing
  `.agents/validation.md` and `.agents/run-all-tests.md` bullets instead of duplicating them; keep
  `crates/agent-host/TESTING.md` concise by cross-referencing shared instructions; place `TODO.md` removal in PR 3
  (after `TESTING.md` and `R-1JM4B` land); wrap both new `ci.yml` `nextest` calls in `scripts/record-test-run.py`.

### Existing mechanisms reused

- `crates/agent-host/Cargo.toml`, `src/lib.rs`, and `src/spawn.rs` already contain `coverage_nightly` and
  `coverage(off)` wiring mirroring `terminal-host`.
- `crates/agent-host/src/host.rs` already provides `Stepped` in-process unit test scaffolding for testing internal
  bounds without spawning two-stage forks (`R-TWWZA`).
- `crates/terminal-host/tests/spec_bounds.rs` and `crates/terminal-host/TESTING.md` serve as the exact conventions to
  mirror.
- `.github/workflows/ci.yml`'s `uninstall-macos` job and `scripts/record-test-run.py`.
- Pinned tool versions documented in `.agents/validation.md`: `cargo-llvm-cov 0.9.1` and `cargo-mutants 27.1.0`,
  installed into `<scratch>/tools`.

### Guardrail across all PRs (`R-D5JYH`)

Every PR touching `crates/agent-host/` (PRs 1–3) carries a one-line `R-D5JYH` justification in its PR description: PR 1,
test-only PR 2, and PR 3 change only tests, docs, or specs (distinguishing `#[cfg(test)]` edits inside `src/` from
production edits) and leave the host binary unchanged. Any `crates/agent-host/src/` edit must be a contract-bug fix
stating the client need and why it cannot be met without changing the host — no `src/` edits solely for coverage or
fault injection, no edits to `tests/golden/v1/`, and **block** rather than silently editing `CONTRACT.md` if a mutant
exposes a pre-existing code-vs-contract disagreement or requires a wire-contract change.

### Out of scope

- Running `cargo-llvm-cov` or `cargo-mutants` in CI or release gates (mirrors `terminal-host`).
- Adding `agent-host` to `.github/dist-build-setup.yml`'s macOS release gate (mirrors `terminal-host`).
- Adding a `mutants.toml` file (mirrors `terminal-host`).
- Changing `agent-host`'s wire protocol, journal contract, or tunables.
- Fixing `review_feedback_queue/trailing-host-process-test-pre-exec-alloc.md` (unrelated).
- Editing `website/src/content/docs/` or `scripts/docs-shots/`.

### PR stack

1. **`plan/agent-host-wire-compat-testing/01-spec-bounds-and-macos-ci`**
   - Add `crates/agent-host/tests/spec_bounds.rs` parsing `crates/agent-host/CONTRACT.md`'s
     `### R-44FSA: Resource bounds` 8 byte-only rows (`KiB`/`MiB`/`GiB`) plus `MAX_ERROR_MESSAGE` (`1024`) and asserting
     equality with `agent_host::protocol::*` constants. (Optionally append the new test names to `enforced_by` on
     `R-44FSA` and `R-BEYC2`.)
   - Extend the existing `macOS terminal host tests` step in `.github/workflows/ci.yml` (`uninstall-macos` job) to run
     `cargo nextest run -p agent-host` and `cargo nextest run -p farhelm --test agent_host_entry`, wrapped in
     `scripts/record-test-run.py`.
   - Update only the `uninstall-macos` job descriptions in `.agents/validation.md` and `.agents/run-all-tests.md` (leave
     coverage/mutation doc updates for PR 3 so there is no dangling link to `TESTING.md`), and run
     `python3 -B scripts/check-agents-md.py` and `python3 -B scripts/spec-for check`.

2. **`plan/agent-host-wire-compat-testing/02-coverage-and-mutant-tests`**
   - Install pinned `cargo-llvm-cov 0.9.1` and `cargo-mutants 27.1.0` into `<scratch>/tools` (do not pollute `$HOME` or
     the checkout).
   - Run `cargo +nightly llvm-cov -p agent-host --branch --summary-only -- --test-threads=1` and record the baseline in
     scratch.
   - Run `cargo mutants -p agent-host --list` and inspect every mutant touching the two `libc::kill` lines
     (`crates/agent-host/src/spawn.rs:218`, `crates/agent-host/src/host.rs:376`); exclude them with `--exclude-re`
     before running (and document the exclusion and why in `TESTING.md` — unprivileged `unshare --user --pid` is
     unavailable on this host).
   - Run the baseline mutation test inside a fresh transient scope on Linux with `TMPDIR` pointing to the executor's
     scratch directory:
     ```sh
     systemd-run --user --scope --unit=fh-mutants-<uuid>.scope \
       -p CPUQuota=400% -p TasksMax=512 -p MemoryMax=8G \
       nice -n 19 env RUST_TEST_THREADS=1 cargo mutants -p agent-host --timeout 120 --jobs 2 --exclude-re '<kill-lines-regex>'
     systemctl --user stop fh-mutants-<uuid>.scope
     ```
     (Always stop the scope on completion or failure so no daemonized host survives. Save `mutants.out` in scratch and
     note in the working log if you split/resume by `--file`.)
   - Add targeted unit tests (in-process via `Stepped` on pre-created descriptors, never running two-stage start
     in-process per `R-TWWZA`) and integration tests until line coverage is **>= 95%** and every actionable surviving
     mutant is killed (confirming each fix with `--file` and `--re`). Note that `src/tunables.rs` mutations (such as
     `OUTGOING_HIGH_WATER` / `EXIT_DRAIN_BYTES`) should be classified carefully against `R-WK4CM` and `R-1V0H3`.
   - Apply `.agents/test-authoring.md` and run `scripts/check-test-sleeps.py`.

3. **`plan/agent-host-wire-compat-testing/03-testing-doc-and-spec-bar`**
   - Add `crates/agent-host/TESTING.md` recording the suites, `coverage(off)` exclusions, final baseline line/branch
     coverage table, mutation run summary (including the `kill`-line exclusion note), and every accepted surviving
     mutant by function + mutation text (not line number) with rationale. Cross-reference `R-1JM4B`,
     `.agents/validation.md`, and `crates/terminal-host/TESTING.md` instead of repeating shared prose.
   - Update `crates/agent-host/INTERNALS.md` (`R-1JM4B`) per `## Spec compliance` below, removing `open-question:`.
   - Record the maintainer's confirmation (explicitly citing `R-1JM4B`: full parity, branch coverage reported only, no
     fault-injection layer) in `spec-lore/crates/agent-host/HISTORY.md` (`R-SMCM7`), with no intra-PR review narration.
   - Widen the existing manual coverage and mutation bullets in `.agents/validation.md` and `.agents/run-all-tests.md`
     to cover both `terminal-host` and `agent-host` (including `TasksMax=512`, `MemoryMax=8G`, and the `--list` /
     `kill`-line check for `agent-host`).
   - Run `python3 -B scripts/check-agents-md.py` and `python3 -B scripts/spec-for check`.
   - Remove the source ``TODO.md`` entry (``Decide the testing bar for \``agent-host\` wire compatibility.`).

## Scope reassessment

Before implementing a substantial departure from the outline, use a fresh-context review at the executing agent's own
model and effort with the charter below. Supply the request, decisions, outline, current diff, and proposed departure:
what changed, why it is necessary, and which simpler alternative was ruled out. A close reuse-versus-duplication call
that planning did not foresee is a routine fork when every option stays within the agreed scope: decide it after the
reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its
necessity before another repair round.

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

## The checkout

This goal runs inside a checkout of `scode/farhelm` — the nearest Git worktree or jj workspace containing the executing
session's working directory (never an enclosing checkout). Before writing anything (including the working log), confirm
that the nearest checkout has a remote pointing at `scode/farhelm` (comparing host, owner, and name). If not, stop
immediately and tell the caller. Every repository path in this goal file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log directory using
`cargo xtask records path plan/agent-host-wire-compat-testing` (per `plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill with that directory's `log.md`. If `log.md` already exists, read it
in full and cross-check it against GitHub PRs and jj state before resuming rather than starting over; if it does not
exist, this is a fresh start.

## Execution mode

**Explicit no-workhorse mode.** Do not send any unit of the executing agent's own decomposition to a weaker model or
lower effort than the executing session's own. Do not invoke, load, or follow `scode-galaxy-brain` or
`scode-model-routing` at any point (if either is already active, stop it as the user's express instruction). Same-model,
same-effort sub-agents are allowed when likely to finish sooner without costing quality; concurrent writers may use
separate worktrees or jj workspaces, with the executing agent owning the `jjstack` stack and every PR.

The mandatory sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of
Blocked questions and reports, the spec-compliance review, and the final holistic user-facing text review if any
user-visible wording changes) are exempt from any delegation restriction and run as specified there. The per-PR review
gate keeps the exact model and effort demanded under `## Review gate`.

## PR discipline

- Follow `jjstack` and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, and 9): build a linear stack of
  draft PRs on `main@origin` (or the plan's own open PRs when resuming), never another plan's PRs. Do not rebase onto
  `main@origin` mid-stack or before delivery; the landing monitor owns the serialized careful rebase at landing.
- Keep all PRs as drafts; never mark a PR ready and never merge. Restructure an existing PR rather than stacking a
  correction on top.
- Never edit anything under `plans/`.
- Follow `AGENTS.md` for Conventional Commits, changelog fragments, code rules, test authoring
  (`.agents/test-authoring.md` and `scripts/check-test-sleeps.py`), and validation (`.agents/test-evidence.md` and
  `.agents/validation.md`).

## Review gate

Before finishing any PR in this stack, run a fresh-context review of its changes as an **explicit demand** for:

- **Model:** `gpt-6.3-astra`
- **Effort:** `medium`
- **Launch:** native sub-agent if available in the executing harness, otherwise via `scode-harness-shellout` (do not
  hard-code a CLI command here).

Supply the reviewer with only: the repo root of the executing checkout, the commit range or bookmark to review, the path
to the scratch findings file, and the full charter below (plus `.agents/test-authoring.md` verbatim when the PR changes
tests or fixtures):

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all findings before moving on (and finish the ordinary code-review gate before launching the step-8
spec-compliance review on qualifying PRs).

## Resource watchdog

Follow `scode-build-goal`, "Resource watchdog", resolving the `scripts/watchdog` path inside the `scode-build-goal`
skill directory with `realpath`. Place the status file at `farhelm-plan-agent-host-wire-compat-testing-watchdog.json` in
the parent directory of the executing checkout — **never** inside the `plan/agent-host-wire-compat-testing` record
directory. Watch the executing checkout root, the user's home directory, `/tmp`, the status file's parent directory, and
the executing session's scratch directory at the 60-second default interval. (Delete the `<scratch>/tools` and
`mutants.out` build leftovers when done, keeping any evidence still cited.)

## Decision logging

Log major design decisions in the working log as they happen with a scannable `DECISION` label and the alternatives
considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — not even an optional question, a harness
question-tool prompt, or a menu of next steps (`plans/AGENTS.md`, "Unattended means no questions"). Resolve routine
implementation forks within the agreed scope and log them as `DECISION`. If a decision requires the maintainer (a real
code-vs-contract disagreement in `agent-host`, a wire-contract change, a material scope change, or an unlisted
maintainer-gated rule change), block per `plans/.agents/executing.md`, "Executing one plan" (step 10), writing a
cold-read-verified Blocked question. Put things the maintainer should know and optional follow-ups into the final report
as statements.

## Done criterion

Every PR in the stack exists as a draft on GitHub, has passed its `gpt-6.3-astra` `medium` review gate (and required
spec-compliance reviews per `plans/.agents/executing.md` steps 8 and 11), passes applicable validation (with >= 95% line
coverage and all mutation survivors resolved or documented in `TESTING.md`), and satisfies the latest `## Decisions`
entry, if any. Delivering the report is the executor's closing step, not part of this goal.

## Spec compliance

Execution-time spec-compliance reviews run per `plans/.agents/executing.md`, "Executing one plan" (steps 8 and 11), and
follow-up passes follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-D5JYH` (`crates/agent-host/CONTRACT.md`): Never alter a shipped version's wire contract or regenerate
  `tests/golden/v1/`; include a written `R-D5JYH` justification in every PR touching `crates/agent-host/`; never modify
  `src/` solely for coverage/testability or silently rewrite `CONTRACT.md` on a disagreement.
- `R-6Z86Z` (`crates/agent-host/CONTRACT.md`): Keep version-1 lifecycle frames byte-equal to `terminal-host` and keep
  agent-host kinds in reserved ranges.
- `R-44FSA` & `R-BEYC2` (`crates/agent-host/CONTRACT.md`): Keep all 8 frozen `R-44FSA` constants and
  `MAX_ERROR_MESSAGE = 1024` unchanged and matching `src/protocol.rs`.
- `R-WK4CM` (`crates/agent-host/INTERNALS.md`): Keep `src/tunables.rs` treated as tunable internals (not frozen wire
  contract).
- `R-TWWZA` (`crates/agent-host/INTERNALS.md`): Never run the two-stage start inside a test process; spawn hosts from
  the built binary or drive the event loop in-process on pre-created descriptors.
- `R-1JM4B` (`crates/agent-host/INTERNALS.md`): Keep one test thread (`-- --test-threads=1` / `RUST_TEST_THREADS=1`)
  under libtest (`cargo test`, `cargo llvm-cov`, `cargo mutants`).
- `R-TTX9Q` (`crates/agent-host/INTERNALS.md`) & `R-M6VSZ` (`crates/INTERNALS.md`): Add no Farhelm-crate normal/build
  dependency, no runtime dependency beyond `libc`, and no Farhelm concepts to `crates/agent-host/src/`.
- `R-SMCM7` (`INTERNALS.md`): Record the maintainer's confirmation of `R-1JM4B` (including branch-coverage-reported-only
  / no-fault-injection) in `spec-lore/crates/agent-host/HISTORY.md`, without intra-PR review-round narration.
- `R-WKWRY`, `R-WT484`, `R-M19G2`, `R-JXKJC` (`crates/INTERNALS.md`, `INTERNALS.md`, `crates/farhelm/INTERNALS.md`):
  Keep clippy green and add no git/GPL or unrecorded runtime dependencies.
- `R-6HKFY` (`INTERNALS.md`): Run one tooling/harness command at a time in the checkout.

### Must change

1. **`R-1JM4B` (`crates/agent-host/INTERNALS.md`)** — _Confirmed with maintainer_ (resolves `open-question:`; PR 3).
   - **Current (summary):**
     `The agent host crate is tested against the built binary on real pipes, with golden frames of every protocol version, property tests of codec and journal, and one test thread under libtest.`
     _(Detail ends with `open-question:` on 95% line coverage, mutation testing, and the focused macOS CI job.)_
   - **Planned (summary):**
     `The agent host crate has a higher test bar than the rest of the workspace: built binary on real pipes, golden frames of every protocol version, spec-bounds check, property tests of codec and journal, at least 95% line coverage (branches reported only), mutation testing recorded in TESTING.md, the focused macOS CI job, and one test thread under libtest.`
     _(Detail: add a bullet for `tests/spec_bounds.rs`, add a paragraph stating `crates/agent-host/TESTING.md` holds the
     bar, baseline, `coverage(off)` exclusions, and accepted surviving mutants — requiring at least 95% line coverage
     with branches reported only and no fault-injection layer for syscall failure paths, mutation testing when the crate
     changes with every surviving mutant killed or recorded with rationale, and running in the focused macOS CI job
     `uninstall-macos` together with `farhelm --test agent_host_entry`; append `tests/spec_bounds.rs` test names to
     `enforced_by`; remove the `open-question:` line.)_

### Concern answers

- `R-3BX7G` (supervisor wire): No.
- `R-6D400` (terminal/agent host wire): Yes (triggered by `agent-host-wire`) — opened `crates/agent-host/CONTRACT.md`,
  `crates/agent-host/INTERNALS.md`, `crates/terminal-host/CONTRACT.md`, `crates/terminal-host/SPEC.md`,
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `SHARED/running-sessions.md`,
  `CONTRACT/durability-and-upgrades.md`. No wire or behavioral change is planned; tests pin existing contracts.
- `R-RDJKN` (release site/web): No.
- `R-ZM4W8` (persisted state): No.
- `R-QMPWJ` (running sessions): Yes (same contracts opened) — no breaking change to running agent hosts or checkpoints.
- `R-C5698` (installer/updater layout): No.
- Older/newer wire/persisted format or snapshot fixtures: No.
- Restart survival: No.
- Installer/updater/Mac bundle/release site: No.
- CLI surface / agent terminal: No.
- Outbound connection, credential flow, trust decision, or destructive action: No.
- Per-harness or per-provider branch outside `AGENTS.md` maps: No.

## Release note

No release note needed.
