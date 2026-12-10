# Plan: Drift tests for running-agent prompt delivery via bracketed paste

## Goal

Add live opt-in drift coverage verifying that real **Claude Code** and **Codex** TUIs enable terminal bracketed paste
mode (DEC mode 2004), and that Farhelm's production bracketed-paste plus submit-key delivery (`\r` for Claude, `\t` for
Codex via `SupervisorClient::prompt_session`) submits cleanly at idle, preserves multiline prompts (including literal
tabs) without premature submission, and queues cleanly while busy without preempting an active turn.

The work is complete when a linear stack of draft PRs on `plan/drift-bracketed-paste-delivery/<nn>-<short-name>`:

- Adds a 4-line `#[cfg(feature = "test-seams")]` predicate `supports_prompt_delivery_for_test` in
  `crates/farhelm-supervisor/src/agent_kind/mod.rs` delegating to `prompt_delivery(kind).is_some()`.
- Adds a new `prompt_delivery` drift category (`crates/farhelm/tests/e2e/real_agent_capture/drift/prompt_delivery.rs`)
  discovered automatically by `scripts/run-harness-drift.py --list --category prompt_delivery` with two ignored entry
  points (`drift_claude` and `drift_codex`) and a non-ignored unit guard test pinning `HARNESSES` to every built-in
  harness supported by `prompt_delivery`.
- Applies the module-spec and manifest cleanups listed under `## Spec compliance`, documents `prompt_delivery` in
  `docs/harness-drift-tests.md`, removes the TODO entry from `TODO.md` in the last code PR, and passes all applicable
  validation checks including live execution of both cases via
  `python3 -B scripts/run-harness-drift.py --no-upgrade --category prompt_delivery`.

## Requirement sources

Keep these three sources distinct so reviewers can challenge planner proposals without eroding user decisions or binding
specs:

1. **User request (verbatim TODO entry) and settled maintainer decisions:**
   - Verbatim TODO entry:
     > **Drift tests: running-agent prompt delivery via bracketed paste.** Verify live Claude and Codex TUIs enable
     > terminal bracketed paste mode, and that Farhelm's bracketed-paste plus Enter (Claude) or Tab (Codex) submits
     > cleanly at idle, preserves multiline prompts without premature submission, and queues cleanly while busy.
   - **Idle and multiline turn shape (settled):** Combine idle submission and multiline preservation into **one 2-line
     idle prompt with a literal `\t`** delivered at strict `SessionStatus::Idle` (with no `"esc to interrupt"`), where
     the required reply depends on both lines (`MULTI-<word>`, or `SINGLELINE` if Line 1 is missing) and the literal
     `\t` precedes a load-bearing token so Codex's `\t` submit key is proven not to fire mid-paste.
   - **Busy-queuing synchronization (settled):** Use a deterministic **`hold.sh` flag-file handshake** (`started.flag`
     -> wait up to 30s for `release.flag`) so Turn 2 is delivered strictly while Turn 1 is actively running and
     `SessionStatus::Running`, proving Turn 2 queues cleanly instead of preempting Turn 1.
   - **Per-PR review gate (settled):** Single fresh-context agent on **Opus 5.5 at high effort** with the general review
     charter below.
   - **Release note (settled):** `No release note needed.`

2. **Binding repository constraints:**
   - `CONTRACT/agent-cli-core.md`: `R-JWP00` (`farhelm agent prompt` stays turned off at the helm,
     `AGENT_PROMPTS_ENABLED = false`), `R-5T1E8` (hidden from CLI help and agent manual), `R-CR8M2`, `R-FYSVC`.
   - `crates/farhelm-supervisor/src/service/core/CONTRACT.md`: `R-BWH48`, `R-5AZYG`, `R-ZD519` (bracketed paste then
     submit bytes as two confirmed sends, gated on `caught_up` and `bracketed_paste`), `R-E4NJS`, `R-76E2N`.
   - `crates/farhelm-supervisor/src/service/core/INTERNALS.md` (moving to
     `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` in this work): `R-D8ZF7` (Claude submit `\r`, Codex submit
     `\t` behind `agent_kind::prompt_delivery`).
   - `crates/farhelm-supervisor/src/hosts/CONTRACT.md` & `INTERNALS.md`: `R-21907` (read `bracketed_paste` only after
     `caught_up`), `R-Z2KD2`, `R-9FAC1`, `R-NNGTQ`, `R-T7E3N`, `R-NY0A3`.
   - `crates/farhelm-terminal-emulator/CONTRACT.md`: `R-N9F0B`, `R-C4TV8`, `R-9066H`.
   - `CONTRACT/agent-integration.md`: `R-6Z7RJ`, `R-4MQ7F`, `R-X67KB`, `R-J5SR4`.
   - `CONTRACT/terminal-core.md`: `R-G77EW`, `R-E29QB`, `R-6GBV1`, `R-EQ4P1`, `R-CAP7W`, `R-D454N`.
   - `CONTRACT/session-creation.md`: `R-C4JRZ` (`\n` and `\t` are valid prompt data in `check_agent_prompt`).
   - `crates/farhelm/INTERNALS.md`: `R-J8PDG`, `R-TX2BM`, `R-7241Y`;
     `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`: `R-32V9K`; `CONTRACT/sessions-restart.md`: `R-AHMF8`;
     `CONTRACT/harness-codex.md`: `R-ZED3J`.
   - `INTERNALS.md`: `R-48XTJ` (exhaustive per-harness dispatch), `R-JZ3D1`, `R-6HKFY`, `R-NVVVC`, `R-7NVTN`;
     `crates/CONTRACT.md`: `R-20YJ5`; `crates/INTERNALS.md`: `R-B7SE2`, `R-TPVZ8`, `R-WKWRY`.
   - `AGENTS.md`, "Tests and validation" (`.agents/test-authoring.md`, `docs/test-sleep-check.md`,
     `.agents/validation.md`, `.agents/test-evidence.md`), `docs/harness-drift-tests.md`, `.agents/real-agent-tui.md`,
     and `AGENTS.md`, "The live install is off-limits".

3. **Planner-proposed implementation choices:**
   - **One uniform YOLO session per harness (`LaunchPermission::Yolo`):** Do not split into separate Guarded + YOLO
     sessions, and do not add live `Waiting` refusal checks (already covered by supervisor unit tests in
     `service/core.rs`). Keep one uniform `execute(harness: LaunchHarness)` function with no per-harness `match` inside
     `prompt_delivery.rs`: `agent_kind::prompt_delivery` already owns the `\r` vs `\t` difference and the non-ignored
     `supports_prompt_delivery_for_test` guard test enforces coverage when a new harness gains prompt delivery (matching
     `drift/instructions_delivery.rs`).
   - **Direct supervisor RPC:** Drive `env.client.prompt_session(id, prompt)` directly against the drift supervisor
     (exercising `ControlMsg::PromptSession` -> `handle_prompt_session` -> `Supervisor::prompt_session` ->
     `agent_kind::prompt_delivery` -> emulator `caught_up`/`bracketed_paste` check -> `deliver_prompt_to_host`), never
     touching `AGENT_PROMPTS_ENABLED = false` in the helm.
   - **Local parameterized status waiter:** Add one small local `wait_for_session_state` helper inside
     `prompt_delivery.rs` taking a `(SessionStatus, &str) -> bool` predicate (used for both strict
     `SessionStatus::Idle` + no `"esc to interrupt"`, and `SessionStatus::Running` + `started.flag`), leaving
     `base.rs::wait_until_settled` and `conversation_rotation.rs::wait_until_at_rest` (which accept `Waiting`)
     untouched.
   - **Sequential dual-reply observation (no `StreamText` offset ordering):** `StreamText` (`real_agent_capture.rs`)
     explicitly disclaims ordering. After confirming neither `FIRST-<w1>` nor `SECOND-<w2>` appears while `hold.sh` is
     holding and writing `release.flag`: (1) poll until `FIRST-<w1>` matches `reply_on_screen` on `screen` or
     `terminal.output.tail(SCREEN_BYTES)`, failing if `SECOND-<w2>` appears before `FIRST-<w1>` (if both arrive in one
     sample, compare top-to-bottom line order on `screen`); (2) then wait for `SECOND-<w2>` via `wait_for_reply` (or the
     same screen + stream-tail check) and return to strict `Idle`.

## Implementation outline

### Existing mechanisms to reuse or generalize

- **`farhelm_helm::SupervisorClient::prompt_session`** and
  **`farhelm_supervisor::hosts::HostTerminal::{status, modes}`:** Already `pub`; use directly rather than sending raw
  escape sequences over `send_keys`.
- **`crates/farhelm-supervisor/src/agent_kind/mod.rs`:** Add
  `#[cfg(feature = "test-seams")] pub fn supports_prompt_delivery_for_test(kind: AgentKind) -> bool { prompt_delivery(kind).is_some() }`
  (4 lines, documented beside `delivers_instructions` in the harness map at the top of `agent_kind/mod.rs`). Also
  strengthen `prompt_strategies_pin_the_verified_submit_keys_and_supported_kinds` to iterate `AgentKind::ALL` if trivial
  and clean.
- **`crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`:** Reuse `drift_cases!`, `run_case`, `profile`,
  `ordinary_selection`, `with_drift_supervisor`, `DriftEnv::with_session`, `Terminal::attach`, `Terminal::ready`,
  `Terminal::check`, `Terminal::diagnostics`, `reply_on_screen`, `wait_for_reply`, and `pace()`.
- **`scripts/run-harness-drift.py`:** Auto-discovers `drift::prompt_delivery::drift_<harness>`; no runner edits needed.

### Proposed PR stack

1. **`plan/drift-bracketed-paste-delivery/01-prompt-delivery-seam-and-specs`:** Add `supports_prompt_delivery_for_test`
   in `crates/farhelm-supervisor/src/agent_kind/mod.rs` (noted in its module-doc map), and apply the module-spec &
   manifest cleanups listed under `## Spec compliance` (relocating `R-D8ZF7` to `agent_kind/CONTRACT.md`, aligning
   `R-ZD519`'s summary in `service/core/CONTRACT.md`, and adding the manifest `depends`/`exports` edges, validated with
   `python3 -B scripts/spec-for check`).
2. **`plan/drift-bracketed-paste-delivery/02-prompt-delivery-drift-category`:** Add
   `crates/farhelm/tests/e2e/real_agent_capture/drift/prompt_delivery.rs` (wired in `drift/mod.rs`) implementing the
   mode-2004 check, combined idle 2-line+`\t` turn, deterministic `hold.sh` busy-queuing check with sequential
   dual-reply verification, and the non-ignored unit guard test pinned to `supports_prompt_delivery_for_test`; run both
   live cases via `python3 -B scripts/run-harness-drift.py --no-upgrade --category prompt_delivery`; update
   `docs/harness-drift-tests.md`; and remove the TODO entry from `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline — for example, re-enabling `AGENT_PROMPTS_ENABLED` in the
helm, splitting into multiple sessions or adding live refusal checks, adding a cross-category status waiter refactor
across unrelated drift modules, or changing production prompt-delivery code — or after repeated corrective reviews of
the same component, run a fresh-context review at the executing agent's own model and effort with this charter verbatim:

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
  working log path by running `cargo xtask records path plan/drift-bracketed-paste-delivery` and using `log.md` inside
  that directory (`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill
  on that `log.md`. If the log already exists or open `plan/drift-bracketed-paste-delivery/*` PRs exist, cross-check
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
  Base the stack on `main@origin` (or the plan's own open `plan/drift-bracketed-paste-delivery/*` PRs when resuming),
  never on another plan's PRs. Use bookmarks `plan/drift-bracketed-paste-delivery/<nn>-<short-name>`. Keep every PR a
  draft; never mark ready and never merge. Restructure a PR in the stack rather than stacking a fixup PR on top
  (including open PRs from an earlier run). Never edit `plans/`.
- **Repo conventions:** Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (`releasing/changelog.d/`,
  `kind: none` if test/docs-only with nothing user-facing), "Tests and validation" (`.agents/validation.md`,
  `.agents/test-evidence.md`, `.agents/test-authoring.md`, `docs/test-sleep-check.md`), `docs/harness-drift-tests.md`,
  and `.agents/real-agent-tui.md`. Run `python3 -B scripts/spec-for check` for every PR that edits a spec file or
  manifest.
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
- **Live drift run discipline:** Run `python3 -B scripts/run-harness-drift.py --no-upgrade --category prompt_delivery`
  against live Claude Code and Codex to prove both cases pass. If either fails because the vendor CLI changed its
  bracketed-paste or submit/queue key behavior (genuine drift, not a test bug), do **not** silently alter production
  code or weaken assertions — block per step 10 with the retained run ID and evidence. If a required login or
  prerequisite is missing (`COULD NOT RUN`), block per step 10 rather than claiming live verification passed.

## Resource watchdog

Start the `scode-build-goal` resource watchdog right after the resume protocol and before any heavy work or sub-agent
launch (`plans/.agents/outside-files.md`, "Files outside the repository"):

- **Paths (resolved at run time):** Resolve the watchdog script `scripts/watchdog` next to the `scode-build-goal`
  skill's `SKILL.md` with `realpath`. Place its status file at
  `farhelm-plan-drift-bracketed-paste-delivery-watchdog.json` in the parent directory of the executing checkout (derived
  per `scode-build-goal`, "Placing the files"), never inside the `plan/drift-bracketed-paste-delivery` record directory.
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

- Log every consequential implementation decision in `plan/drift-bracketed-paste-delivery`'s `log.md` with a scannable
  `DECISION` label and alternatives considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no harness
  question tool, no approval or plan-mode prompt, no "want me to ...?" offer. Resolve routine implementation forks
  within agreed scope, log them as `DECISION`, and carry on. Any fork only the maintainer can decide (a material scope
  expansion, weakened guarantee, omitted required behavior, unapproved product-rule change, genuine vendor drift in
  bracketed-paste/submit behavior, or missing vendor credentials preventing live verification) is a **block** per
  `plans/.agents/executing.md`, "Executing one plan", step 10. Things the maintainer should know and optional follow-ups
  go into the final report as statements.

## Done criterion

Every PR in the linear stack exists as a draft PR on `plan/drift-bracketed-paste-delivery/<nn>-<short-name>`, has passed
its Opus 5.5 high review gate, has passed validation (including both live `prompt_delivery` cases) and the mandatory
execution-time spec-compliance review, and satisfies the latest `## Decisions` entry (if any). Delivering the report is
the executor's closing step (`plans/.agents/executing.md`, step 11), not part of this goal.

## Spec compliance

Planning-stage spec-compliance review found **no product-rule changes** and **no maintainer approvals needed**. Every
execution-time spec-compliance review (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) is mandatory:
run it on PR 1 (which edits module spec files and manifests) before the push carrying those edits, and on the whole
stack before delivery. Any rule change not listed under **Must change** below that requires the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a **block** (step 10).

### Must honor

- `R-JWP00`, `R-5T1E8`, `R-CR8M2`, `R-FYSVC` (`CONTRACT/agent-cli-core.md`): Keep `farhelm agent prompt` turned off at
  the helm (`AGENT_PROMPTS_ENABLED = false`) and hidden from CLI help and the agent manual.
- `R-6Z7RJ`, `R-4MQ7F`, `R-X67KB`, `R-J5SR4` (`CONTRACT/agent-integration.md`): Keep supervisor status gating for prompt
  delivery without gating user typing; test current live Claude Code and Codex CLIs without older-version shims.
- `R-48XTJ` (`INTERNALS.md`): Keep per-harness prompt-delivery support behind the exhaustive seam in
  `crates/farhelm-supervisor/src/agent_kind/mod.rs` and guard the drift harness list against it.
- `R-JZ3D1`, `R-6HKFY`, `R-NVVVC`, `R-7NVTN` (`INTERNALS.md`): Keep test state isolated per run, bound `hold.sh` to a
  30s self-timeout, clean up on exit/unwind, and add no startup sweeps or inter-process locks.
- `R-20YJ5` (`crates/CONTRACT.md`), `R-B7SE2`, `R-TPVZ8`, `R-WKWRY` (`crates/INTERNALS.md`): Gate
  `supports_prompt_delivery_for_test` behind `cfg(feature = "test-seams")`, run on real terminal hosts inside
  `farhelm-teststate`, and keep `cargo clippy --all-targets -- -D warnings` green.
- `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`), `R-32V9K` (`service/capture/CONTRACT.md`), `R-AHMF8`
  (`CONTRACT/sessions-restart.md`), `R-ZED3J` (`CONTRACT/harness-codex.md`): Never write Farhelm files into `~/.claude`
  or `$CODEX_HOME`.
- `R-G77EW`, `R-E29QB`, `R-6GBV1`, `R-EQ4P1`, `R-CAP7W`, `R-D454N` (`CONTRACT/terminal-core.md`): Add no UI
  composer/send button; do not talk directly to terminal-host sockets; run in Farhelm's real terminal environment.
- `R-N9F0B`, `R-C4TV8`, `R-9066H` (`crates/farhelm-terminal-emulator/CONTRACT.md`): Rely on the supervisor's single
  per-terminal emulator for mode-2004 tracking.
- `R-C4JRZ` (`CONTRACT/session-creation.md`): Keep prompt payloads valid under `check_agent_prompt` (printable text plus
  `\n` and literal `\t`).
- `R-21907`, `R-Z2KD2`, `R-9FAC1`, `R-NNGTQ`, `R-T7E3N` (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`) and
  `R-NY0A3` (`hosts/INTERNALS.md`): Read `bracketed_paste` only after `caught_up`, and deliver through the host
  runtime's paste-then-submit input sequence.
- `R-BWH48`, `R-5AZYG`, `R-ZD519`, `R-E4NJS`, `R-76E2N` (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`) and
  `R-D8ZF7` (moving to `agent_kind/CONTRACT.md`): Exercise `Supervisor::prompt_session` unchanged with `\r` for Claude
  and `\t` for Codex at both `Idle` and `Running`.

### Must change

All changes below are module-spec and manifest cleanups (no root product-part rule changes; no maintainer approval
needed), carried as explicit steps in PR 1 and validated with `python3 -B scripts/spec-for check`:

- **`R-D8ZF7` (move unchanged from `crates/farhelm-supervisor/src/service/core/INTERNALS.md` to
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`):**
  - Current text (in `crates/farhelm-supervisor/src/service/core/INTERNALS.md`):
    `(Dormant) Claude's submit is CR and Codex's is Tab, at both Running and Idle; another delivery route goes behind the same per-kind strategy seam.`
  - New text (in `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`, preserving ID `R-D8ZF7` without retiring it in
    `spec-lore/`, leaving frozen `spec-lore/ledger/` untouched, and checking `agent_kind/CONTRACT.md`'s summary
    allowance; PR 2 may also add the new non-ignored drift guard test to its `enforced_by`):
    `(Dormant) Claude's submit is CR and Codex's is Tab, at both Running and Idle; another delivery route goes behind the same per-kind strategy seam.`
- **`R-ZD519` (summary wording alignment in `crates/farhelm-supervisor/src/service/core/CONTRACT.md`):**
  - Current summary:
    `(Dormant) Delivery is one bracketed paste then the submit bytes, as two confirmed sends without taking over a viewer, and is refused unless the emulator records bracketed paste on.`
  - New summary (matching its existing detail):
    `(Dormant) Delivery is one bracketed paste then the submit bytes, as two confirmed sends without taking over a viewer, and is refused unless the emulator has caught up with its host and records bracketed paste on.`
- **Manifest visibility and dependency edges (in PR 1):**
  - `crates/farhelm-supervisor/CONTRACT.md`: add `"crates/farhelm-supervisor/src/hosts"` to `exports` (so
    `crates/farhelm`, which directly uses `farhelm_supervisor::hosts`, may depend on it under `scripts/spec-for`
    visibility).
  - `crates/farhelm-supervisor/src/service/CONTRACT.md`: add `"crates/farhelm-supervisor/src/service/core"` to `exports`
    (so `crates/farhelm`, which exercises `Supervisor` verbs directly, may depend on it under `scripts/spec-for`
    visibility).
  - `crates/farhelm/CONTRACT.md`: add `"crates/farhelm-supervisor/src/hosts"` and
    `"crates/farhelm-supervisor/src/service/core"` to `depends`.

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): No — reuses existing `ControlMsg::PromptSession` unchanged.
- `R-6D400` (terminal host wire): No — reads existing `HostTerminal::{status, modes}` in-process; no protocol, tag,
  adoption/replay, or snapshot change.
- `R-RDJKN` (release site and web): No — no network endpoint or website fetch change.
- `R-ZM4W8` (persisted state): No — no schema, file format, state-dir layout, or default change.
- `R-QMPWJ` (running sessions): No — no change to what running sessions or resumed conversations read or accept.
- `R-C5698` (installer and updater layout): No — no installer, updater, uninstall, or release change.
- Wire/persisted/snapshot compatibility: No.
- Survives restart / running session after update: No.
- Installer/updater/Mac bundle/release site: No.
- CLI surface agents are taught / what an agent sees: No (`R-JWP00` and `R-5T1E8` stay intact).
- Outbound connection / credential flow / trust decision / destructive action: No production change (opt-in local drift
  tests only, leaving `~/.claude` and `$CODEX_HOME` untouched per `R-J8PDG`/`R-32V9K`).
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": Yes — adds
  `#[cfg(feature = "test-seams")] pub fn supports_prompt_delivery_for_test` in
  `crates/farhelm-supervisor/src/agent_kind/mod.rs` (designated by the harness map in `agent_kind/mod.rs`; opened
  `INTERNALS.md` `R-48XTJ`, `agent_kind/CONTRACT.md`, and `service/core/INTERNALS.md` `R-D8ZF7`), with no per-harness
  `match` in `drift/prompt_delivery.rs`. Relocating `R-D8ZF7` into `agent_kind/CONTRACT.md` fixes the unrouted-rule gap.

## Release note

No release note needed.

## Decisions

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim 888ec6).
>
> ### What this plan is for
>
> Farhelm has a dormant feature, switched off at the helm, that lets one agent send a follow-up prompt into another
> running Claude or Codex session. Farhelm types the prompt as one bracketed paste and then a submit key: Enter for
> Claude, Tab for Codex. Tab was chosen for Codex because Codex's Enter steers the turn that is already running, while
> Tab waits behind it. The settled rule behind this is R-D8ZF7: Claude submits with Enter and Codex with Tab, whether
> the agent is idle or working. This plan adds a live drift-test category (`prompt_delivery`) checking, against the real
> agents, that the paste mode is on, that a two-line prompt with a tab in it arrives whole and is submitted at idle, and
> that a prompt sent while a turn is running "queues cleanly while busy without preempting an active turn" (the plan's
> wording). The plan's settled rule for the live run: if an agent's paste, submit or queue behavior turns out different,
> the plan blocks instead of loosening the test.
>
> ### What execution found
>
> Codex 0.175.0 passes every check (runs 1edefe77-0cf1-4985-917e-6deef2248205 and, on the final code,
> 42c094a8-873d-4987-9f83-12cf5bab1c8b). It shows the second prompt as queued, finishes the first turn with its reply,
> and then answers the second prompt as a turn of its own.
>
> Claude Code 2.1.341 passes the idle checks (paste mode on, the two-line prompt arrives whole, Enter submits) but fails
> the busy check, the same way in all four runs that reached it (8c1c23ad-7f3b-4399-bb72-0e3f053ecac4,
> 18233749-9f17-4b9a-8ad7-2b3bb2606fdd, 732ad3cd-91d5-4f61-876e-8e1673775b89 and, on the final code,
> 6e121565-cdf0-45a2-8fe3-a648ff3205e1). The test gives Claude a first prompt that runs a small script, holds that
> script open, and sends the second prompt while the session reads Running. Claude does show the second prompt as
> "Queued", and it does not interrupt the running script. But as soon as the script finishes, Claude hands the queued
> prompt to the model inside the same turn: it draws the second prompt right after the script's result, under one turn
> timer, before any reply to the first, and the model then answers only the second prompt. The reply the first prompt
> asked for never appears. The test judges this from where Claude drew the second prompt, not from what the model chose
> to answer, so it would fail the same way if the model had answered both.
>
> So on Claude, a prompt delivered while it is working does not wait for the running turn to finish: it joins that turn
> at its next step and can replace what the turn was about to say. That is close to the steering that Tab avoids on
> Codex. I cannot tell whether Claude changed this recently or has always done it. Nothing in Farhelm's product behavior
> changes today, because the feature is switched off.
>
> What is pushed: the test seam and spec cleanups (draft #5253) and the new category with both cases, the Claude busy
> check left strict (draft #5255). Both passed their review gate. The last PR removes the plan's TODO entry, as planned.
>
> ### The question
>
> How should the category treat Claude's handling of a prompt sent while it is working?
>
> - **A. Keep the strict check, record the gap, and deliver with one red case (recommended).** Claude's case keeps
>   failing live, which is accurate: on Claude, a prompt sent while it works does not queue behind the turn the way the
>   plan expects. Add an entry to TODO.md's "Plan follow-ups" saying so, to settle before the feature is ever switched
>   on (find a Claude submit route that waits for the turn to end, or accept and document Claude's behavior). That entry
>   carries the open part of the plan's TODO entry, which is removed as planned. The plan delivers short of its done
>   test, knowingly. The cost comes later: until this is settled, every drift run that includes this category reports
>   Claude's case as FAILED and exits nonzero, and the drift-run procedure has whoever runs it triage every failure and
>   file each drift in TODO.md's "Immediate" bucket. That agent has to recognize this one as the known gap rather than
>   file it again, and a further change in Claude's behavior in this case would hide behind the same red line.
> - **A2. Make Claude's observed behavior its expected outcome, so drift runs stay green.** The test as it stands cannot
>   do this precisely: the outcome Claude produces (no reply to the first prompt before the second is drawn) is the same
>   outcome a properly queued turn would produce if the model's first reply merely came without the label the test looks
>   for. So A2 needs new matching for Claude's exact pattern (the second prompt drawn right after the script's result,
>   inside the same turn), and a per-agent expectation, which reverses the plan's choice of one test for both agents;
>   per-agent differences would go in the place the codebase keeps per-agent facts, not in the test body. It also means
>   running the review gate again and fresh live runs of both cases, since the four Claude runs were made against a test
>   that expected a clean queue. The plan's done test would then pass only in letter: "queues cleanly while busy" stays
>   unmet on Claude, and the open question lives only in the follow-up entry and the per-agent note, where a green case
>   makes it easy to forget. What it buys is quiet drift runs that still fail if Claude's behavior changes in either
>   direction.
> - **B. Accept Claude's behavior as "queues cleanly" and loosen the check for both agents.** The busy check would then
>   require only that nothing is answered while the script holds, that the script is not interrupted, that the second
>   prompt shows while held, and that it is answered after the script ends, dropping the check that the second prompt is
>   drawn only after the first prompt's reply. Both cases would pass and the plan would deliver green. The cost is that
>   the test would no longer notice an agent that folds a queued prompt into the running turn, which is the behavior
>   Farhelm picked Codex's Tab to avoid, and the plan's own guarantee would be weakened.
> - **C. Treat it as a product problem to fix in this plan.** Look for a different way to deliver to a busy Claude that
>   waits for the turn to end, change R-D8ZF7's Claude route, and re-verify live. This turns a test plan into a change
>   to a dormant product feature's delivery contract, with unknown effort, since no other Claude submit route has been
>   tried.
>
> I recommend A. The feature is off, so nothing reaches users today, and this is exactly the kind of fact the drift test
> exists to surface before the feature is switched on. A red case is the honest state until someone decides whether a
> prompt to a working Claude may join its running turn, and the follow-up entry lets later drift runs recognize the
> failure as known. A2 is the choice if noisy drift runs matter more than that, at the cost of new matching code and
> another round of live runs. B would quietly settle the product question in the test.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

Take option A, with one addition so drift runs can tell this known failure from new drift.

- Keep Claude's busy check strict, and deliver with Claude's busy case failing live. The plan's done test changes for
  this plan only: every check passes on Codex, and on Claude every check passes except the busy one, which fails only
  because Claude folds the queued prompt into the running turn. The report says so plainly, naming the four failing
  Claude runs and the passing Codex runs.
- Add a TODO.md entry in "Plan follow-ups", as you proposed. It says that on Claude Code 2.1.341, a prompt delivered
  while Claude is working joins the running turn at its next step and can replace that turn's reply. It names the
  failing case and runs, and says this must be settled before the follow-up prompt feature is switched on, either by
  finding a Claude submit route that waits for the turn to end, or by accepting and documenting Claude's behavior. It
  carries the open part of the plan's TODO entry, which is removed as planned.
- The addition: in `docs/harness-drift-tests.md`, where the `prompt_delivery` category is described, say that Claude's
  busy case is expected to fail until that entry is settled, and point to the entry by its bold handle. A drift run then
  recognizes the failure as the known gap and does not file it again in "Immediate". It still triages any other failure
  in this category, and any change in how Claude's busy case fails.
- No change to how Farhelm delivers prompts, and no change to R-D8ZF7.

Why A: the feature is switched off, so nothing reaches users. A red case is the accurate state until the maintainer
decides whether a prompt to a working Claude may join its running turn. A2 would need new per-agent matching, another
review and more live runs, and its green case makes the open question easy to forget. B would weaken the check that
keeps an agent from folding a queued prompt into the running turn, the behavior that Codex's Tab was chosen to avoid. C
would turn a test plan into a change to a dormant feature's delivery contract, with unknown effort.
