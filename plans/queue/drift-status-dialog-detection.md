# Plan: Drift tests for terminal screen status and dialog detection

## Goal

Add live opt-in drift coverage verifying Farhelm's dedicated screen readers and workspace-trust prompt recognizers
against real installed agent CLIs:

- Live **anchored** `Running` and `Idle` readings on **Claude, Codex, and Muse** (catching silent fallback to generic
  change-counting when vendor TUI layout drifts).
- Live **workspace-trust prompt** detection on an untrusted directory for **Claude, Codex, Muse, and Antigravity**
  (anchored `Waiting`, wire `SessionStatus::Waiting`, `workspace_trust_prompt == true`, and Claude-only
  `claude_trust_prompt`).
- Live in-conversation **`Waiting` dialogs** (approval prompts on Claude and Codex; `AskUserQuestion` on Claude) and
  **`Unknown` overlays** (`/model` on Claude and Codex; `Ctrl+O` transcript view on Claude) preserving prior wire `Idle`
  status.

The work is complete when a linear stack of draft PRs on `plan/drift-status-dialog-detection/<nn>-<short-name>`:

- Exposes minimal `#[cfg(feature = "test-seams")]` screen-reader inspection helpers in
  `crates/farhelm-supervisor/src/agent_kind/` (reusing `ScreenState` and `Reading`) that apply `SAMPLE_TAIL_BYTES`
  trimming and `wants_title()` gating identically to the supervisor's ticker.
- Adds a new `screen_status` drift category (`crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs`)
  discovered automatically by `scripts/run-harness-drift.py --list --category screen_status` with four ignored entry
  points: `drift_claude`, `drift_codex`, `drift_muse`, and `drift_antigravity`, plus a non-ignored unit guard test
  pinning `HARNESSES` to every built-in harness with screen or trust-prompt rules.
- Applies the manifest routing fix listed under `## Spec compliance`, documents `screen_status` in
  `docs/harness-drift-tests.md`, removes the TODO entry from `TODO.md` in the last code PR, and passes all applicable
  validation checks including live execution of all four cases via
  `python3 -B scripts/run-harness-drift.py --no-upgrade --category screen_status`.

## Requirement sources

Keep these three sources distinct so reviewers can challenge planner proposals without eroding user decisions or binding
specs:

1. **User request (verbatim TODO entry) and settled maintainer decisions:**
   - Verbatim TODO entry:
     > **Drift tests: terminal screen status and dialog detection.** Verify live anchored `Running` and `Idle` readings
     > on Claude, Codex, and Muse (catching silent fallback to generic change-counting when vendor TUI layout drifts),
     > live workspace-trust prompt detection on an untrusted directory for Claude, Codex, Muse, and Antigravity, and
     > live in-conversation `Waiting` approval/question dialogs and `Unknown` overlays (such as model pickers) on Claude
     > and Codex.
   - **Category layout (settled):** One `screen_status` category covering `{Claude, Codex, Muse, Antigravity}` (keeping
     `workspace_trust` focused on Farhelm's explicit launch-trust choices, which includes Pi).
   - **Codex question dialog (settled):** Codex tests its approval dialog and `/model` overlay (not
     `request_user_input`, which earlier Codex releases disabled in default mode); Claude tests both its approval dialog
     and `AskUserQuestion`, plus `/model` and `Ctrl+O` overlays.
   - **Claude model and session layout (settled):** Start with `haiku` (profile default) for Claude's activity/dialog
     session and fall back to `sonnet` only if live `haiku` fails to invoke the Bash tool or `AskUserQuestion` reliably;
     keep a separate non-answering untrusted session for Claude (uniform across all four harnesses).
   - **Per-PR review gate (settled):** Single fresh-context agent on **Opus 5.5 at high effort** with the general review
     charter below.
   - **Release note (settled):** `No release note needed.`

2. **Binding repository constraints:**
   - `CONTRACT/agent-integration.md`: `R-HSP22`, `R-H041Z`, `R-9PXZ6` (dedicated readers for Claude, Codex, Muse;
     Antigravity trust-only; `Unknown` preserves prior status; unrecognized falls back to generic), `R-FN3KM`,
     `R-GK71Z`, `R-4MQ7F`.
   - `CONTRACT/session-status-row.md`: `R-NDD3T`.
   - `CONTRACT/launch-agent-options.md`: `R-3WWNF`, `R-84Y3C`, `R-QTED7`, `R-6CA7Y`, `R-ND4KD`, `R-AB9VF`, `R-T9ZDC`.
   - `CONTRACT/harness-muse.md`: `R-JP4QM` (Muse YOLO auto-trusts, so untrusted Muse launches Guarded), `R-WY0MX`,
     `R-SHZAK`.
   - `CONTRACT/harness-antigravity.md`: `R-4HZX0`, `R-BEGHB`, `R-QVD9Y` (`--settings` replaces saved trust list for that
     process only), `R-QSBGB`.
   - `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`: `R-R1C0V`, `R-PQ813`, `R-K29Q0`, `R-SGKRV`, `R-H5DBS`,
     `R-B2YZD`, `R-H5FRR`, `R-554ZY`, `R-A47QM` (leave frozen `tests/fixtures/screens/` untouched).
   - `crates/farhelm-supervisor/src/service/status/CONTRACT.md` & `INTERNALS.md`: `R-E37RX`, `R-Q4M6Z`, `R-BDDCN`,
     `R-XBHY2`, `R-VJZ1J` (`claude_trust_prompt` Claude-only), `R-A8HRH` (`workspace_trust_prompt` harness-neutral),
     `R-523YG`.
   - `crates/farhelm-terminal-emulator/CONTRACT.md`: `R-DRWQE`, `R-N9F0B`.
   - `crates/farhelm/INTERNALS.md`: `R-J8PDG`, `R-TX2BM`, `R-7241Y` and `CONTRACT/sessions-restart.md`: `R-AHMF8` (never
     touch real vendor config or hook files).
   - `INTERNALS.md`: `R-48XTJ` (exhaustive per-harness dispatch; never write `harness == Claude` or any `kind == X` /
     `matches!` / `_` arm over harnesses in shared code), `R-JZ3D1`, `R-6HKFY`, `R-NVVVC`, `R-7NVTN`.
   - `crates/CONTRACT.md`: `R-20YJ5` (test seams compiled only under `test`/`test-seams`, never shipped binaries);
     `crates/INTERNALS.md`: `R-8F135`, `R-B7SE2`, `R-WKWRY`; `CONTRACT/global.md`: `R-039HR`;
     `crates/farhelm-proto/src/launch/CONTRACT.md`: `R-2NW45`, `R-NQHRB`.
   - `AGENTS.md`, "Tests and validation" (`.agents/test-authoring.md`, `docs/test-sleep-check.md`,
     `.agents/validation.md`, `.agents/test-evidence.md`), `docs/harness-drift-tests.md`, `.agents/real-agent-tui.md`,
     and `AGENTS.md`, "The live install is off-limits".

3. **Planner-proposed implementation choices:**
   - **Minimal test-seams surface (no `service/core.rs` or `service/ticker.rs` edits, no
     `workspace_trust_prompt_for_test`):**
     - In `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`: make `ScreenState` and `Reading` (with its
       `state` and `anchored` fields) `pub` inside the crate-private module; add
       `fn has_trust_prompt_rules(&self) -> bool { false }` on `ScreenReader` (overridden to `true` on `ClaudeReader`,
       `CodexReader`, `MuseReader`, `AntigravityReader`); add
       `read_screen_for_test(kind: AgentKind, raw_screen: &str, title: &str) -> Reading` (trimming `raw_screen` with
       `trim_screen_tail(..., SAMPLE_TAIL_BYTES)` and zeroing `title` when `!reader.wants_title()`, matching
       `ticker.rs`), `has_screen_rules_for_test(kind: AgentKind) -> bool`, and
       `recognizes_trust_prompt_for_test(harness: LaunchHarness) -> bool` (delegating to
       `reader_for(harness.agent_kind()).has_trust_prompt_rules()`).
     - Re-export those items under `#[cfg(feature = "test-seams")]` in `crates/farhelm-supervisor/src/agent_kind/mod.rs`
       (matching `status_line_yolo_for_test` and `StatusLineYoloSupport`) and note them in the module-doc map at the top
       of `agent_kind/mod.rs`.
     - Verify wire `SessionStatus`, `workspace_trust_prompt`, and `claude_trust_prompt` through `client.list_sessions()`
       using a shortened `SupervisorSeams::ticker_interval` (e.g., 250 ms) via `with_drift_supervisor_using`. Because
       trust flags are unlatched on the wire, `client.list_sessions()` proves them end to end without a second
       `workspace_trust_prompt_for_test` seam, and `read_screen_for_test` proves both `anchored == true` and
       `ScreenState::Unknown` (which `ActivitySample` discards by design).
   - **Untrusted workspace-trust isolation (zero new `PrivateConfig` mirror machinery):**
     - Every untrusted trust-prompt check runs in its own fresh session with `workspace_trust: None`, waits for anchored
       `ScreenState::Waiting` from `read_screen_for_test` AND wire `SessionStatus::Waiting` +
       `workspace_trust_prompt == true` + expected `claude_trust_prompt` (determined by an exhaustive
       `#[warn(clippy::wildcard_enum_match_arm)]` match on `LaunchHarness`, never `harness == Claude`), and deletes the
       session without answering the prompt.
     - **Claude:** reuse `PrivateConfig::prepare_claude_trust` (clears trust on `work` and all ancestors including
       `/tmp`).
     - **Codex:** promote `prepare_private_codex_home`, `codex_home_entry`, `codex_home_prefix`, and `git_init` from
       `drift/base.rs` into `drift/mod.rs` and launch with empty `config.toml` + dummy `auth.json` (zero turns, never
       touches `~/.codex`).
     - **Antigravity:** launch with `LaunchPermission::Custom`
       `["--mode", "auto", "--settings", "{\"trustedWorkspaces\":[]}"]` (per `R-QVD9Y`, replaces saved trust for that
       process only without modifying `PrivateConfig` mirrors or risking symlink copy-back).
     - **Muse:** launch Guarded (`--permission-profile :auto-review`, not `--yolo`) in a fresh directory; add config
       isolation only if live verification shows Muse reads a real user trust entry for `/tmp`.
   - **In-conversation activity, `Waiting` dialogs, and `Unknown` overlays:**
     - **Claude:** Launch with `LaunchPermission::Custom` `["--permission-mode", "default"]` (because `Guarded` uses
       `--permission-mode auto`, which auto-approves routine Bash calls). Verify: (1) anchored `Idle` + wire `Idle`, (2)
       `/model` overlay -> `read_screen_for_test` returns anchored `Unknown` while wire status stays `Idle`, dismiss
       with `Escape` -> anchored `Idle` (and same for `Ctrl+O` transcript toggle), (3) prompt to run a slow Bash command
       (e.g. `sleep 10 && echo capture-done > marker.txt`) -> anchored `Waiting` + wire `Waiting`
       (`workspace_trust_prompt == false`, `claude_trust_prompt == false`) -> press `Enter` to approve -> anchored
       `Working` + wire `Running` while running -> anchored `Idle` + wire `Idle` after completion, (4) `AskUserQuestion`
       turn -> anchored `Waiting` + wire `Waiting` (`workspace_trust_prompt == false`, `claude_trust_prompt == false`)
       -> `Escape` to cancel.
     - **Codex:** Launch with `workspace_trust: Some(true)` and `LaunchPermission::Custom`
       `["-a", "on-request", "-s", "read-only"]` (because `Guarded` `workspace-write` allows in-workspace writes without
       prompting). Verify: (1) anchored `Idle` + wire `Idle`, (2) `/model` overlay -> anchored `Unknown` while wire
       status stays `Idle` -> `Escape` -> anchored `Idle`, (3) prompt to run
       `sleep 12 && echo capture-done > marker.txt` -> anchored `Waiting` + wire `Waiting`
       (`workspace_trust_prompt == false`) -> `Enter` to approve -> anchored `Working` + wire `Running` (checking live
       screen + title) -> anchored `Idle` + wire `Idle` after completion.
     - **Muse:** Launch with `workspace_trust: Some(true)` (separate session from untrusted check). Verify anchored
       `Idle` + wire `Idle`, run a turn that holds `Working`/`Thinking` long enough to observe anchored `Working` + wire
       `Running` (verify live with `scripts/agent-tui.py` if needed, e.g., a multi-step prompt or YOLO shell `sleep`
       tool call), then anchored `Idle` + wire `Idle` after reply.

## Implementation outline

### Existing mechanisms to reuse or generalize

- **`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs` & `mod.rs`:** Reuse `ScreenState`, `Reading`,
  `ScreenReader::has_screen_rules`, `trim_screen_tail(..., SAMPLE_TAIL_BYTES)`, `wants_title()`, and the
  `status_line_yolo_for_test` pattern for `#[cfg(feature = "test-seams")]` exports.
- **`crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs` & `base.rs`:** Promote `prepare_private_codex_home`,
  `codex_home_entry`, `codex_home_prefix`, and `git_init` from `base.rs` to `drift/mod.rs`. Reuse `drift_cases!`,
  `run_case`, `profile`, `with_drift_supervisor_using` (passing shortened `SupervisorSeams::ticker_interval`),
  `DriftEnv::with_session`, `Terminal::attach`, `Terminal::ready`, `Terminal::check`, `send_prompt`, `wait_for_reply`,
  `pace()`, and `PrivateConfig::prepare_claude_trust` / `PrivateConfig::prepare`.
- **`scripts/run-harness-drift.py`:** Auto-discovers `drift::screen_status::drift_<harness>`; no runner edits needed.
  Keep `scripts/capture-agent-screens.py` and `Terminal::ready` separate (different contracts).

### Proposed PR stack

1. **`plan/drift-status-dialog-detection/01-screen-reader-test-seams`:** Add `has_trust_prompt_rules`,
   `read_screen_for_test`, `has_screen_rules_for_test`, `recognizes_trust_prompt_for_test`, and
   `#[cfg(feature = "test-seams")]` re-exports of `ScreenState`/`Reading` in
   `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs` and `mod.rs` (with unit tests proving `SAMPLE_TAIL_BYTES`
   trimming, `wants_title()` gating, and `has_trust_prompt_rules` behavior).
2. **`plan/drift-status-dialog-detection/02-screen-status-drift-category`:** Promote Codex's private-home helpers from
   `drift/base.rs` into `drift/mod.rs`, apply the `crates/farhelm/CONTRACT.md` manifest `depends` fix
   (`crates/farhelm-supervisor/src/service`), add `crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs`
   (wired in `drift/mod.rs`) with exhaustive `#[warn(clippy::wildcard_enum_match_arm)]` per-harness dispatch, the
   non-ignored exhaustive coverage guard unit test, live verification of all four cases via
   `python3 -B scripts/run-harness-drift.py --no-upgrade --category screen_status`, docs update in
   `docs/harness-drift-tests.md`, and `TODO.md` entry removal.

## Scope reassessment

Before implementing a substantial departure from the outline — for example, adding a new `PrivateConfig` mirror variant,
adding `Supervisor::*` seams in `service/core.rs` or `service/ticker.rs`, modifying production screen-reader rules, or
touching frozen `tests/fixtures/screens/` — or after repeated corrective reviews of the same component, run a
fresh-context review at the executing agent's own model and effort with this charter verbatim:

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
  working log path by running `cargo xtask records path plan/drift-status-dialog-detection` and using `log.md` inside
  that directory (`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill
  on that `log.md`. If the log already exists or open `plan/drift-status-dialog-detection/*` PRs exist, cross-check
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
  Base the stack on `main@origin` (or the plan's own open `plan/drift-status-dialog-detection/*` PRs when resuming),
  never on another plan's PRs. Use bookmarks `plan/drift-status-dialog-detection/<nn>-<short-name>`. Keep every PR a
  draft; never mark ready and never merge. Restructure a PR in the stack rather than stacking a fixup PR on top
  (including open PRs from an earlier run). Never edit `plans/`.
- **Repo conventions:** Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (`releasing/changelog.d/`,
  `kind: none` if test/docs-only with nothing user-facing), "Tests and validation" (`.agents/validation.md`,
  `.agents/test-evidence.md`, `.agents/test-authoring.md`, `docs/test-sleep-check.md`), `docs/harness-drift-tests.md`,
  and `.agents/real-agent-tui.md`. Run `python3 -B scripts/spec-for check` for every PR that edits a spec manifest.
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
- **Live drift run discipline:** Run `python3 -B scripts/run-harness-drift.py --no-upgrade --category screen_status`
  against the installed vendor CLIs to prove all four cases pass live. If a case fails because a vendor's live TUI
  screen drifted away from Farhelm's production screen reader, do **not** silently alter production screen readers or
  weaken assertions — block per step 10 with the retained run ID and quoted screen. If a required vendor login or
  prerequisite is missing (`COULD NOT RUN`), block per step 10 rather than claiming live verification passed.

## Resource watchdog

Start the `scode-build-goal` resource watchdog right after the resume protocol and before any heavy work or sub-agent
launch (`plans/.agents/outside-files.md`, "Files outside the repository"):

- **Paths (resolved at run time):** Resolve the watchdog script `scripts/watchdog` next to the `scode-build-goal`
  skill's `SKILL.md` with `realpath`. Place its status file at
  `farhelm-plan-drift-status-dialog-detection-watchdog.json` in the parent directory of the executing checkout (derived
  per `scode-build-goal`, "Placing the files"), never inside the `plan/drift-status-dialog-detection` record directory.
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

- Log every consequential implementation decision in `plan/drift-status-dialog-detection`'s `log.md` with a scannable
  `DECISION` label and alternatives considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no harness
  question tool, no approval or plan-mode prompt, no "want me to ...?" offer. Resolve routine implementation forks
  within agreed scope, log them as `DECISION`, and carry on. Any fork only the maintainer can decide (a material scope
  expansion, weakened guarantee, omitted required behavior, unapproved product-rule change, genuine vendor drift in
  production screen readers, or missing vendor credentials preventing live verification) is a **block** per
  `plans/.agents/executing.md`, "Executing one plan", step 10. Things the maintainer should know and optional follow-ups
  go into the final report as statements.

## Done criterion

Every PR in the linear stack exists as a draft PR on `plan/drift-status-dialog-detection/<nn>-<short-name>`, has passed
its Opus 5.5 high review gate, has passed validation (including all four live `screen_status` cases) and the mandatory
execution-time spec-compliance review, and satisfies the latest `## Decisions` entry (if any). Delivering the report is
the executor's closing step (`plans/.agents/executing.md`, step 11), not part of this goal.

## Spec compliance

Planning-stage spec-compliance review found **no product-rule changes** and **no maintainer approvals needed**. Every
execution-time spec-compliance review (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) is mandatory:
run it on every PR that edits a spec file (PR 2's manifest edit) before the push carrying that edit, and on the whole
stack before delivery. Any rule change not listed under **Must change** below that requires the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a **block** (step 10).

### Must honor

- `R-48XTJ` (`INTERNALS.md`): Keep all per-harness dispatch in `agent_kind/screen_reader.rs` and
  `drift/screen_status.rs` exhaustive with `#[warn(clippy::wildcard_enum_match_arm)]`; never write `harness == Claude`,
  `kind == X`, `matches!` over specific harnesses, or `_` arms over harnesses in shared code.
- `R-9PXZ6`, `R-H041Z`, `R-FN3KM`, `R-GK71Z`, `R-4MQ7F`, `R-HSP22` (`CONTRACT/agent-integration.md`): Match each
  harness's specified screen-reader scope (Claude/Codex/Muse dedicated readers; Antigravity trust-only; `Unknown`
  preserves prior status; wrong status remains cosmetic and never gates input).
- `R-NDD3T` (`CONTRACT/session-status-row.md`): Assert wire status transitions against `Running`/`Waiting`/`Idle`.
- `R-3WWNF`, `R-84Y3C`, `R-QTED7`, `R-6CA7Y`, `R-ND4KD`, `R-AB9VF`, `R-T9ZDC` (`CONTRACT/launch-agent-options.md`): Keep
  untrusted workspace-trust checks non-answering and keep `workspace_trust_prompt` distinct from Claude-only
  `claude_trust_prompt`.
- `R-JP4QM`, `R-WY0MX`, `R-SHZAK` (`CONTRACT/harness-muse.md`): Launch untrusted Muse non-YOLO (Guarded) and verify only
  Working/Thinking, Idle, and workspace trust.
- `R-4HZX0`, `R-BEGHB`, `R-QVD9Y`, `R-QSBGB` (`CONTRACT/harness-antigravity.md`): Verify Antigravity's workspace-trust
  `Waiting` detection via `--settings {"trustedWorkspaces":[]}` without modifying real saved Antigravity settings.
- `R-R1C0V`, `R-PQ813`, `R-K29Q0`, `R-SGKRV`, `R-H5DBS`, `R-B2YZD`, `R-H5FRR`, `R-554ZY`, `R-A47QM`
  (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): Mirror the ticker's `SAMPLE_TAIL_BYTES` trim and
  `wants_title()` gating in `read_screen_for_test`, assert `workspace_trust_prompt == false` on non-trust dialogs, and
  leave frozen `tests/fixtures/screens/` untouched.
- `R-E37RX`, `R-Q4M6Z`, `R-BDDCN`, `R-XBHY2`, `R-VJZ1J`, `R-A8HRH`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`) and `R-523YG` (`service/status/INTERNALS.md`): Keep
  status sampling off the input/reply paths and verify live wire status and trust flags through `ListSessions`.
- `R-J8PDG`, `R-TX2BM`, `R-7241Y` (`crates/farhelm/INTERNALS.md`) and `R-AHMF8` (`CONTRACT/sessions-restart.md`): Never
  write hook files or trust edits into real vendor configuration; isolate Claude via
  `PrivateConfig::prepare_claude_trust`, Codex via promoted private `CODEX_HOME`, Antigravity via
  `--settings {"trustedWorkspaces":[]}` (never editing symlinked real config inside `PrivateConfig::prepare`), and Muse
  without mutating real user config.
- `R-DRWQE`, `R-N9F0B` (`crates/farhelm-terminal-emulator/CONTRACT.md`): Read screen text and title from the
  supervisor's `HostTerminal` emulator in Farhelm's screen-text format.
- `R-20YJ5` (`crates/CONTRACT.md`), `R-8F135`, `R-B7SE2`, `R-WKWRY` (`crates/INTERNALS.md`): Gate all new inspection
  seams behind `cfg(feature = "test-seams")` (never compiled into shipped binaries), keep terminal hosts inside
  `farhelm-teststate::tempdir()`, and keep `cargo clippy --all-targets -- -D warnings` green.
- `R-039HR` (`CONTRACT/global.md`), `R-2NW45`, `R-NQHRB` (`crates/farhelm-proto/src/launch/CONTRACT.md`), `R-JZ3D1`,
  `R-6HKFY`, `R-NVVVC`, `R-7NVTN` (`INTERNALS.md`): Refuse non-UTF-8 paths, quote wrapper env words, clean up sessions
  on exit/panic, and add no startup sweeps or inter-process locks.

### Must change

No rule text changes. Explicit manifest routing step (validated with `python3 -B scripts/spec-for check`):

- **`crates/farhelm/CONTRACT.md` (PR 2; manifest `depends` only; no maintainer approval needed):**
  - Add `"crates/farhelm-supervisor/src/service"` to `depends` (exported by `crates/farhelm-supervisor`;
    `crates/farhelm/tests/e2e/real_agent_capture/drift/` directly uses
    `farhelm_supervisor::service::{Supervisor, SupervisorSeams}`).

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): No — no wire message, framing, hello, grid stream, or stored launch change.
- `R-6D400` (terminal host wire): No — no terminal-host protocol, client tag, adoption/replay, or snapshot change.
- `R-RDJKN` (release site and web): No — no network endpoint or website fetch change.
- `R-ZM4W8` (persisted state): No — no schema, file format, state-dir layout, or default change.
- `R-QMPWJ` (running sessions): No — no change to what running sessions or resumed conversations read or accept.
- `R-C5698` (installer and updater layout): No — no installer, updater, uninstall, or release change.
- Wire/persisted/snapshot compatibility: No (`crates/farhelm-supervisor/tests/fixtures/screens/` stays frozen).
- Survives restart / running session after update: No.
- Installer/updater/Mac bundle/release site: No.
- CLI surface agents are taught / what an agent sees: No.
- Outbound connection / credential flow / trust decision / destructive action: No production change (opt-in local drift
  tests only; untrusted sessions delete without answering trust prompts and isolate vendor config per
  `R-J8PDG`/`R-TX2BM`/`R-AHMF8`).
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": Yes — adds `#[cfg(feature = "test-seams")]`
  screen-reader helpers in `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs` and `mod.rs` (designated by the
  harness map in `agent_kind/mod.rs`; opened `INTERNALS.md` `R-48XTJ`, `agent_kind/CONTRACT.md`, and
  `agent_kind/INTERNALS.md`) and exhaustive `#[warn(clippy::wildcard_enum_match_arm)]` dispatch in
  `drift/screen_status.rs` (no `harness == Claude`).

## Release note

No release note needed.

## Decisions

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim b9b3f3).
>
> ### What this plan is about
>
> The session list shows each agent session as working, waiting or idle, and flags a session whose agent is asking
> whether to trust its workspace. Farhelm works this out by reading the agent's terminal screen, using rules written
> against screens captured from older agent versions. When a vendor redraws its interface, those rules quietly stop
> matching. The status then falls back to guessing from screen changes, and a question the agent asks no longer shows as
> waiting.
>
> This plan adds a live check for that: a new `screen_status` category of the real-agent drift tests. It launches
> Claude, Codex, Muse and Antigravity untrusted and requires each trust question to be recognized. Then it drives
> Claude, Codex and Muse through their idle prompt, a turn, an approval dialog and a question, and finally the model
> picker and transcript view. At each step it checks both what the screen reader concludes and what the session list
> shows. Both PRs are built and open as drafts: #5241 lets the tests call the screen readers, and #5242 adds the
> category. The plan said not to change the product's screen readers when the live run finds vendor drift, and to stop
> and ask instead.
>
> ### What the live run found
>
> The run used the installed agents: Claude Code 2.1.341, Codex 0.175.0, Muse 1.4.28 and Antigravity 1.5.27. The screens
> the rules were written against come from Claude Code 2.1.319, Codex 0.166.0, Muse 1.4.14 and Antigravity 1.5.13. Three
> checks fail, and each failure is a real misreading in Farhelm today, not a fault in the test:
>
> 1. **Claude Code: the model picker shows as "waiting".** The picker's last line changed from "Enter to set as default
>    · s to use this session only · Esc to cancel" to "↑/↓ to navigate · s to use this session only · enter to save ·
>    esc to cancel". Farhelm recognizes the picker only by "Enter to set as default". It now takes the picker for an
>    approval dialog, so opening `/model` lists the session as waiting for the user.
> 2. **Codex: the workspace-trust question is no longer flagged as one.** The trust dialog's key hints gained a third
>    entry: "enter continue · esc back · ^c quit". Farhelm's rule requires the line to end at "esc back". The session is
>    still listed as waiting, but not as a trust question.
> 3. **Antigravity: the workspace-trust question can stop being recognized.** Antigravity sometimes draws its model and
>    effort ("Gemini 4 Hydrogen · low") on a row of its own below the menu's "↑/↓ Navigate · enter Confirm". The rule
>    only accepts that status on the same row as the key hints. One run saw this after Antigravity's sign-in step, and
>    the session was listed as idle and not flagged for the whole 90 seconds the test waited. In a later run the menu
>    was recognized within a second, before any such row appeared. The check therefore fails only some of the time.
>
> Everything else passed against the live agents:
>
> - Claude: the trust question, idle prompt, Bash approval dialog, the turn's working state and its end, the question
>   from its AskUserQuestion tool, and the transcript view.
> - Codex: the idle prompt, the approval dialog, the turn, and the model picker (which correctly keeps the session
>   idle).
> - Muse: its whole check.
> - Antigravity: its whole check, in the later run.
>
> One smaller observation, which needs no decision now: in Codex's first few seconds the composer is already drawn but
> Codex is still starting. In that window Codex ignores Enter, and its busy spinner makes the session briefly list as
> working. A `/model` opened in that window kept the session listed as working until the picker closed. The test now
> works around the ignored Enter by resending it.
>
> The retained runs for the failures are `b208f29a` (Claude), `f09fbfcb` (Codex) and `4179c725` (Antigravity). The
> passing runs are `fa1b8048` (Antigravity) and `58cf5f61` (Muse).
>
> ### The question
>
> The plan's done criterion is that all four cases pass live, which cannot happen until the product's rules follow the
> vendors. How should this plan finish?
>
> - **A. Fix the three rules in this plan (recommended).** Add a PR, ahead of the one that adds the category, that
>   widens the Claude picker, Codex trust and Antigravity trust rules to accept both the old and the new screens, with
>   unit tests on hand-written screens built from the lines quoted above (the captured agent screens stay untouched).
>   All four live cases would then pass, which meets the plan's done criterion as written. The cost is a small step into
>   product code that the plan ruled out, made before the captured agent screens are refreshed; refreshing them is its
>   own flow and spends vendor turns.
> - **B. Deliver the tests as they are and file the three as Immediate TODO entries.** This keeps the plan out of
>   product code. Until those fixes land, the category fails whenever a drift run includes it: the Claude and Codex
>   failures every time, and the Antigravity one sometimes.
> - **C. Re-capture the agent screens first, fix the rules against the new captures in a separate change, then land this
>   plan.** This is the most thorough path, but the plan waits on two other pieces of work.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

Take option A: fix the three rules in this plan.

- Add a PR below the one that adds the `screen_status` category. In it, widen three rules so they accept both the old
  screens and the ones the live run saw:
  - Claude's model picker: recognize the new last line ("↑/↓ to navigate · s to use this session only · enter to save ·
    esc to cancel") as well as "Enter to set as default". Opening `/model` should then keep the session listed as idle,
    not waiting.
  - Codex's workspace-trust question: recognize its key-hint line with or without the trailing "^c quit". The session
    should be flagged as a trust question again.
  - Antigravity's workspace-trust question: recognize the menu when the model and effort are on their own row below "↑/↓
    Navigate · enter Confirm", as well as on the same row. Being recognized only some of the time is the failure, so a
    case that passes once is not enough. The unit tests must cover the separate-row layout.
- Cover each widened rule with unit tests on hand-written screens built from the lines the live run saw (the retained
  runs `b208f29a`, `f09fbfcb` and `4179c725`). Keep at least one old-layout case per rule, so a later edit cannot
  quietly drop the old screens. Leave the captured agent screens untouched; refreshing them is its own flow.
- The fix changes what users see (a session's status and its trust flag), so that PR is a `fix:` with a changelog
  fragment, even though the plan said no release note was needed. If a spec file describes any of these screens in a way
  that names only the old wording, update it in the same PR. Run the spec-compliance review on that PR.
- After the fix, all four live `screen_status` cases must pass, as the done criterion says. Run the Antigravity case
  more than once, since its failure showed up only some of the time.

Leave the Codex startup observation (Enter ignored, and the session briefly listed as working before Codex is ready) as
it is. Keep the test's resend workaround, and mention it in the report.

Why A: the plan ruled out product changes so that a test plan would not quietly rewrite product behavior. These three
fixes are the narrow product changes that the tests show are needed, and the test results are the evidence for them.
Each fix widens a rule, so the screens Farhelm already recognizes are still recognized. Option B would ship a drift
category that fails on every run until someone fixes the same three rules. Option C makes this plan wait on two other
pieces of work, when the fix needs no new captures.
