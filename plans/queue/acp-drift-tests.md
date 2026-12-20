# Goal: Drift tests for directly integrated (ACP) agents (`acp-drift-tests`)

Add runnable-at-any-time drift tests for directly integrated (ACP) agents inside Farhelm's existing harness drift suite,
starting with `Antigravity (ACP)` (`agy acp`) covering `acp_base` (handshake, turn, and Restart resume/load) and
`acp_mid_turn_prompt` (`R-7SXR6`: real wire `stopReason: "end_turn"` on Turn 1 while a background command keeps running
into Turn 2, plus verifying `session/cancel` on a carried background command), with exhaustive coverage guards for
future ACP harnesses and live verification against installed `agy acp`.

## Source TODO entry (verbatim)

- **Drift tests for directly integrated (ACP) agents.** A drift-test-style system, runnable at any time, that checks
  each supported ACP harness against the real agent: whether the per-harness protocol capabilities Farhelm relies on
  still work. Different ACP harnesses support different things, and this keeps coming up. The first such capability is
  Antigravity accepting a `session/prompt` while one is still open (R-7SXR6); a check would hold a turn open with a
  background command, send a second prompt, and expect the first to end `end_turn` while the command keeps running.
  Today the drift categories under `crates/farhelm/tests/e2e/real_agent_capture/drift/` skip `AntigravityAcp` and
  nothing exercises ACP.

## Decisions already made

1. **Runner integration (settled 2026-12-19):** Integrate ACP drift tests into `scripts/run-harness-drift.py` as
   dedicated `acp_*` categories (`acp_base`, `acp_mid_turn_prompt`). Default `--category base` remains TUI-only;
   `--category all` includes the `acp_*` categories. Share `AGY_RECIPE` in `scripts/harness_upgrades.py` under both
   `"antigravity"` and `"antigravity_acp"`, deduplicating upgrades by `recipe.binary` so selecting both only upgrades
   `agy` once.
2. **v1 capability coverage scope (settled 2026-12-19, Focused v1):**
   - `acp_base`: ACP handshake (`initialize` `protocolVersion: 1`, `session/new` valid `sessionId`, `modes`,
     `configOptions`), one real turn (`TurnFinished`), and Restart conversation continuation (`session/resume` or
     `session/load`).
   - `acp_mid_turn_prompt`: `R-7SXR6` mid-turn prompt verification — hold Turn 1 open with a non-daemon background
     command (`HoldFlags`), send a second prompt mid-turn, verify on the real JSON-RPC wire log that `agy acp` answered
     Turn 1's `session/prompt` with `stopReason: "end_turn"` while the background command stayed alive into Turn 2,
     release the command and confirm Turn 2 observes it finishing, **and** verify `session/cancel` stops a carried
     background command (closing the previously unverified half of `R-7SXR6`).
3. **Wire observation mechanism:** Run full-stack through Farhelm's real `Supervisor` + `agent-host` + `AcpDriver` +
   `AntigravityAcp` adapter (exercising the real shipped stack) with a small `#[cfg(any(test, feature = "test-seams"))]`
   protocol-neutral raw wire-line tap on `SupervisorSeams` / `DirectAgentRuntime` (emitting raw inbound/outbound lines
   in `runtime.rs` per `R-CR9TC`, with JSON-RPC parsing kept inside the ACP drift test) so Turn 1's actual wire
   `stopReason: "end_turn"` is observed directly (since `AcpDriver::send_prompt` synthesizes `TurnFinished` locally and
   drops Turn 1's request ID). Do **not** depend on `farhelm-fixtures` (which `scripts/run-harness-drift.py` does not
   build) and keep all wire-tap code out of shipped release builds (`R-20YJ5`).
4. **Live verification during execution (settled 2026-12-19):** Run the new ACP drift categories live against installed
   `agy acp` via
   `python3 -B scripts/run-harness-drift.py --no-upgrade --category acp_base --category acp_mid_turn_prompt` before
   delivering, confirming both pass live.
5. **Per-PR review gate:** Single fresh-context **Opus 5.5** agent at **high** effort with the general review charter
   below.
6. **Delegation mode:** Explicit no-workhorse mode.

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled decisions:** Runnable-at-any-time ACP drift checks inside `scripts/run-harness-drift.py`
  covering `acp_base` and `acp_mid_turn_prompt` (`R-7SXR6` including wire `end_turn` and carried-command
  `session/cancel`), verified live against `agy acp`, with `TODO.md` entry removed.
- **Binding repository constraints:** `R-48XTJ` & `R-CR9TC` (exhaustive per-harness dispatch via
  `StreamKind::DirectAgent` / `DirectDriver`, updating harness map in
  `crates/farhelm-supervisor/src/agent_kind/mod.rs`), `R-7SXR6` & `R-S4ME6` (mid-turn prompt behavior), `R-J8PDG` /
  `R-TX2BM` / `R-7241Y` / `R-B7SE2` / `R-BYFGV` (drift safety: isolated `farhelm_teststate::tempdir()`, no user vendor
  config mutation, unwind-Delete cleanup), `R-20YJ5` (no test-only code in shipped release binary), `AGENTS.md` (update
  `.agents/validation.md` and `.agents/run-all-tests.md` in the same PR that changes `scripts/run-harness-drift.py` /
  `scripts/harness_upgrades.py`).
- **Planner-proposed implementation choices:**
  - Expose `takes_prompt_mid_turn_for_test(AgentKind)` (routed exhaustively through `agent_kind::direct_driver`) and the
    `SupervisorSeams` raw wire-line tap behind `#[cfg(any(test, feature = "test-seams"))]` re-exported at
    `crates/farhelm-supervisor/src/lib.rs` (keeping `pub(crate) mod direct_agent;`, keeping `direct_agent/runtime.rs`
    protocol-neutral per `R-CR9TC`, and avoiding module cycles and unnecessary manifest `exports`/`depends` churn).
  - Factor a shared `(binary, update_override)` core out of `with_drift_supervisor_using` in
    `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs` and reuse existing `refusal()` / `auth_block()` /
    `usage_block()` classifiers rather than duplicating supervisor setup or `CouldNotRun` matching.
  - Extract `DirectViewer` from `crates/farhelm/tests/e2e/direct_agents.rs` into a shared e2e test helper module (under
    `crates/farhelm/tests/e2e/`, outside any `mixed` directory) preserving all existing `enforced_by` test paths, and
    add fallible `try_*` methods with explicit timeouts (`TURN_LIMIT`, etc.) so drift tests return
    `DriftError::CouldNotRun` / `Failed` cleanly instead of panicking on hardcoded 60s waits.
  - Move `HoldFlags` / `HOLD_SCRIPT` from `drift/prompt_delivery.rs` into `drift/mod.rs` and parameterize its hardcoded
    30-second self-timeout (`i -gt 150`) so real `agy acp` mid-turn waits do not spuriously time out.
  - Keep `scripts/test-run-harness-drift.py` green on every PR: do not add `"antigravity_acp"` to `RECIPES` before a
    `drift_antigravity_acp` case exists; update `test_every_drift_case_has_a_recipe_for_the_binary_it_launches` to union
    all drift categories rather than requiring every harness in TUI `base.rs`.

### Planned PR stack (2 PRs)

1. **PR 1 (`plan/acp-drift-tests/01-acp-drift-plumbing-and-base`):**
   - `crates/farhelm-supervisor`: add `#[cfg(any(test, feature = "test-seams"))]`
     `takes_prompt_mid_turn_for_test(AgentKind)` (exhaustive via `DirectDriver`) and a protocol-neutral raw wire-line
     tap on `SupervisorSeams` / `DirectAgentRuntime` (`direct_agent/runtime.rs`, leaving JSON-RPC parsing to the ACP
     drift test per `R-CR9TC`), re-exported cleanly from `crates/farhelm-supervisor/src/lib.rs`; update the harness map
     in `crates/farhelm-supervisor/src/agent_kind/mod.rs` to list `takes_prompt_mid_turn_for_test` (`R-48XTJ`).
   - `crates/farhelm/tests/e2e/`: extract `DirectViewer` from `direct_agents.rs` with fallible `try_*` timeout helpers
     while keeping all existing `direct_agents.rs` test names intact; factor shared `(binary, update_override)` core in
     `drift/mod.rs`; move and parameterize `HoldFlags`/`HOLD_SCRIPT` in `drift/mod.rs`; clean up stale direct-agent skip
     comments in `drift/mod.rs:271` and `drift/base.rs:955`.
   - Add `crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs` with `drift_antigravity_acp` verifying
     `initialize` (`protocolVersion: 1`), `session/new`, one real turn, and Restart resume/load (`session/resume` or
     `session/load`), plus a non-ignored guard test asserting every `StreamKind::DirectAgent` harness has an `acp_base`
     drift case.
   - Update `scripts/harness_upgrades.py` (share `AGY_RECIPE` under `"antigravity"` and `"antigravity_acp"`, deduplicate
     `prepare()` by `recipe.binary`), `scripts/run-harness-drift.py` (category budget / discovery support for `acp_*`),
     `scripts/test-run-harness-drift.py` (update recipe coverage test + add deduplication test),
     `.agents/validation.md`, and `.agents/run-all-tests.md` (same PR per `AGENTS.md`).

2. **PR 2 (`plan/acp-drift-tests/02-acp-mid-turn-prompt-drift`):**
   - Add `crates/farhelm/tests/e2e/real_agent_capture/drift/acp_mid_turn_prompt.rs` with `drift_antigravity_acp`:
     - Part 1: Launch YOLO `AntigravityAcp` session with parameterized `HoldFlags` script holding a non-daemon
       background command open; wait for `started.flag` while Turn 1 remains open; send Turn 2 mid-turn; assert on the
       wire-line tap log that `agy acp` answered Turn 1's `session/prompt` request ID with `stopReason: "end_turn"`
       while `alive.flag` confirms the background command is still running; release `release.flag` and verify Turn 2
       completes cleanly and observes the command finishing.
     - Part 2: Verify `session/cancel` cancels a carried background command (starting a second held background command,
       sending a mid-turn prompt so it carries into the new turn, then sending cancel and confirming the background
       process stops / ends cleanly).
     - Non-ignored exhaustive guard test asserting every `StreamKind::DirectAgent` harness whose
       `takes_prompt_mid_turn_for_test` is `true` has an `acp_mid_turn_prompt` drift case.
   - Update `docs/harness-drift-tests.md` with the new `acp_base` and `acp_mid_turn_prompt` categories, commands, and
     `CouldNotRun` behavior; update `.agents/validation.md` / `.agents/run-all-tests.md` if category names changed.
   - Remove the covered `TODO.md` entry in `## Near term` → `### Drift test feature coverage`. (Test-only change: no
     changelog fragment needed unless a required commit type is used, in which case `kind: none`.)
   - Run live verification via
     `python3 -B scripts/run-harness-drift.py --no-upgrade --category acp_base --category acp_mid_turn_prompt` and
     record the recorder run IDs and verdicts in the report, plus non-ignored `real_agent_capture::drift::` and
     `direct_agents` e2e tests, `scripts/test-run-harness-drift.py`, `cargo clippy`, `cargo fmt`,
     `python -B scripts/check-test-sleeps.py`, `dprint check`, `python3 scripts/check-agents-md.py`, and
     `python3 -B scripts/spec-for check`.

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
`cargo xtask records path plan/acp-drift-tests` (`plans/.agents/outside-files.md`, "Files outside the repository") and
invoke `agent-resumeable` with that record's `log.md`. Cross-check any existing `log.md` against open
`plan/acp-drift-tests/*` PRs on GitHub and any `## Decisions` in this file. Follow `plans/.agents/executing.md`,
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
bookmarks `plan/acp-drift-tests/<nn>-<short-name>`. Never mark a PR ready, never merge, never edit `plans/`, and never
edit `website/src/content/docs/`. Restructure PRs in place rather than stacking fixups. Follow `AGENTS.md`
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
(resolved with `realpath`). Place its status file at `farhelm-plan-acp-drift-tests-watchdog.json` in the parent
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

Every PR in the 2-PR stack exists as a draft, passes its Opus 5.5 high review gate and step-8/step-11 spec-compliance
reviews, passes all non-ignored unit/e2e/script tests and the live `acp_base` + `acp_mid_turn_prompt` drift run against
installed `agy acp`, removes the covered `TODO.md` entry, and satisfies the latest `## Decisions` entry if any.
Delivering the report is the executor's closing step.

## Spec compliance

Governs execution-time spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) and
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change needing the maintainer is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

### Must honor

- `R-48XTJ`, `R-CR9TC` (`INTERNALS.md`, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Exhaustive dispatch
  over `StreamKind::DirectAgent`, `DirectDriver`, and `LaunchHarness`; never hardcode `kind == AntigravityAcp` in shared
  code; update the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs` for
  `takes_prompt_mid_turn_for_test`; keep `DirectAgentRuntime`'s wire-line tap protocol-neutral (raw lines/bytes in
  `runtime.rs`, JSON-RPC parsing in the ACP drift test).
- `R-ATSYP`, `R-RRTQ6` (`CONTRACT/direct-agents.md`): Product-level mid-turn prompt, cancel, and `agent-host` durability
  semantics stay unchanged (exercised by `acp_base` and `acp_mid_turn_prompt`).
- `R-7SXR6`, `R-GXK7M`, `R-X38P6`, `R-JE2Q9`, `R-CGZ9J`, `R-C30Z4` (`CONTRACT/harness-antigravity.md`): Antigravity
  (ACP) launch, permissions, resume/load, instructions/no-hooks, and mid-turn prompt semantics stay unchanged (test-only
  additions).
- `R-S4ME6`, `R-A6JEC`, `R-HCKBW`, `R-BQ832`, `R-BYFGV` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`,
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Supervisor direct-agent mid-turn prompts, launch/Restart
  continuation, `session/cancel` on carried commands, and Stop/Delete teardown (pinning/sweeping child trees and ending
  verified agent hosts) stay unchanged; preserve all existing `enforced_by` test paths in
  `crates/farhelm/tests/e2e/direct_agents.rs`.
- `R-CWSC0` (`crates/farhelm-proto/src/launch/CONTRACT.md`): Direct-agent launches carry no `{farhelm_args}` /
  `{conversation}` and resume over their protocol.
- `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`): Drift tests never mutate user vendor config,
  unwind-Delete every session, and preserve the `offers_persistent_hooks()` private-mirror guard.
- `R-B7SE2`, `R-WKWRY` (`crates/INTERNALS.md`): Drift tests use private `farhelm_teststate::tempdir()` state so
  `TestDir` drop ends owned agent hosts; `cargo clippy --all-targets -- -D warnings` stays green.
- `R-20YJ5`, `R-AC1JV`, `R-F5S2N` (`crates/CONTRACT.md`, `INTERNALS.md`,
  `crates/farhelm-supervisor/src/hosts/INTERNALS.md`): Do not depend on `farhelm-fixtures` in drift tests; keep
  test-only wire-tap and capability-query seams behind `#[cfg(any(test, feature = "test-seams"))]` so they never ship in
  release binaries; never write diagnostic output to protocol stdout; preserve `SupervisorSeams::host_program` /
  launch-shim host startup behavior.
- `R-JZ3D1`, `R-6HKFY` (`INTERNALS.md`): Development tooling rules for drift runner scripts (single-user machine, one
  tooling run per checkout).

### Must change

None. (This plan adds opt-in drift test coverage and `#[cfg(any(test, feature = "test-seams"))]` test-only seams without
changing any product or module contract.)

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All No (opt-in test suite, `test-seams` read-only
  capability getter and raw wire-line tap, and drift runner scripts; no shipped protocol, host-protocol/checkpoint,
  release-site, persistence, compatibility, or installer changes).
- Older/newer component wire/format/default, restart survival, installer/updater/Mac bundle/release site: No (same
  reasons as above).
- CLI surface agents are taught, or what an agent sees in its terminal: No (no `farhelm` CLI or agent-instruction
  changes).
- Outbound connection / credential / trust / destructive action: Yes, opt-in test-only — the opt-in drift suite
  (`docs/harness-drift-tests.md`, ignored in all default suites) runs `agy update` and real `agy acp` turns (YOLO
  `--dangerously-skip-permissions` in `acp_mid_turn_prompt`) inside isolated temporary workspaces using existing local
  vendor login, and unwind-Deletes its own test sessions (`CONTRACT/global.md` `R-X654M`,
  `CONTRACT/harness-antigravity.md` `R-X38P6`, `crates/farhelm/INTERNALS.md` `R-J8PDG`). No product outbound connection,
  credential flow, trust decision, or destructive action is added.
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No — exhaustive over `StreamKind::DirectAgent`,
  `DirectDriver`, and `LaunchHarness`, with the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs` updated
  for `takes_prompt_mid_turn_for_test`.

## Release note

No release note needed.
