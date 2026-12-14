# Move Codex launches off the deprecated `-c` flag

## Checkout and resume protocol

This goal runs inside the checkout the executing session runs in, verified as a checkout of `scode/farhelm` on GitHub
(nearest Git worktree or jj workspace containing the working directory; a `.git` file counts; compare remotes by host,
owner, and repo ignoring a trailing `.git`; root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Never try an
enclosing checkout. If the nearest checkout is not `scode/farhelm`, stop before creating or writing anything (including
the working log) and report that the goal must be started from a Farhelm checkout. Every repository file path below is
relative to the checkout root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md` steps 1–12. Right after winning the claim, resolve the plan's
working log path as `log.md` in the directory printed by `cargo xtask records path plan/codex-profile-launches`
(`plans/.agents/outside-files.md`), and invoke the `agent-resumeable` skill with that absolute path. If `log.md` already
exists or open `plan/codex-profile-launches/*` PRs exist, read the entire log, `notes/`, open PRs, and any
`## Decisions` entries, reconcile against GitHub and VCS state, and run the step 7 resume check before continuing;
otherwise start fresh. Any `## Decisions` entry in this file wins over anything in the body it contradicts.

## Execution mode and sub-agents

This goal runs in explicit **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or
lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point;
if galaxy-brain is already active, stop it immediately.

Same-model sub-agents at your own model and effort are allowed at your judgment when they finish work sooner without
costing quality (using separate worktrees or jj workspaces if concurrent writers would collide, with you owning the
`jjstack` stack and every PR). The mandatory sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires"
(resume check, cold reads of Blocked questions and reports, and spec-compliance reviews) are exempt from any
no-delegation constraint and run as fresh-context, read-only native sub-agents on your own model.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's Deno
watchdog (`scripts/watchdog` resolved via `realpath` from the `scode-build-goal` skill directory). Put its status file
at `farhelm-plan-codex-profile-launches-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/codex-profile-launches` record directory. Watch the
executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, your scratch directory, and any
other filesystem used for worktrees or build outputs, at a 60-second interval with default alert thresholds. Verify the
delivery mechanism on throwaway status files in scratch space (`--interval 5`, `--synthetic-alert`, killed `pid`,
`--stall-after 2`) before arming the real observer and sampler (Claude Code Monitor, Codex
`skillette-codex-wake-on-exit`, or plain background fallback per `scode-build-goal`). Run `watchdog check` before new
workload launches and at natural boundaries, act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles in the
working log, and stop your owned monitors when closing.

## Goal and acceptance criteria

Move new Codex starts and resumes completely off Codex's deprecated `-c` flag:

- Guarded mode uses `--approve-for-me` on both start and resume (preceding `resume {conversation}` per `R-EQTSB`).
- Enabling hooks uses `--enable hooks` (keeping `--dangerously-bypass-hook-trust` when hooks are enabled, verified
  required on Codex 0.177.1).
- All remaining Farhelm overrides — reasoning effort, workspace trust, conversation hooks (`hooks.SessionStart`,
  `hooks.Stop`), and custom API endpoint (`model_provider = "farhelm"`, `[model_providers.farhelm]` with
  `env_key = "FARHELM_CODEX_ENDPOINT_TOKEN"` and never the bearer token) — are written to a temporary Farhelm-named
  per-session profile file `$CODEX_HOME/<name>.config.toml` passed via `--profile <name>`. User
  `$CODEX_HOME/config.toml` and all unrelated user settings stay completely untouched.
- When a Codex launch has no profile overrides (no effort, no workspace trust, hooks disabled, no custom endpoint), no
  profile file is written and `--profile` is omitted.
- Passing `-p` or `--profile` (separated or joined, before `--`) in Codex Custom permission flags is refused with a
  clear error message explaining Farhelm uses `--profile` (matching Grok's `--leader` refusal). Command launches stay
  unscanned (`R-V7NRR`, `R-T37C2`); `SessionLaunch::Legacy` stays frozen (`R-K84W7`).
- The launch shim writes the profile atomically (`0600`, symlink-safe, refusing non-UTF-8 `$CODEX_HOME`/`$HOME` via the
  launch failure sentinel per `R-039HR`/`R-HWJTJ`) into login-shell `$CODEX_HOME`, records the written path in a
  per-generation `<session>.<generation>.codex-profile` launch artifact, and the supervisor unlinks recorded profile
  paths best-effort on failed launch unwind, Restart (superseded generation), and session Delete. `sweep_launch_dir`
  leaves `.codex-profile` files untouched (like `.host`), and no startup sweep of `$CODEX_HOME` is added (`R-7NVTN`).
- Pre-change stored Codex launches (`SessionLaunch::Agent` with legacy `-c {codex:trusted-cwd}` /
  `-c {codex:untrusted-cwd}` / `-c model_reasoning_effort=...` / old Guarded flags, `SessionLaunch::Command` with
  `{codex:trusted-cwd}` / `{codex:untrusted-cwd}`, and `SessionLaunch::Legacy`) continue working on plain Restart and
  Replace, and `launches::with_workspace_trust` strips legacy `-c {codex:*-cwd}` markers when updating trust on
  pre-change stored launches.
- Protocol version bumps in the same PR that moves effort and workspace trust off compiled argv into the supervisor
  profile (so no PR in the stack leaves an older supervisor silently dropping effort/trust), with a protocol-floor rule
  in `crates/farhelm-proto/CONTRACT.md`.
- All listed product specs, module specs, manifests, GUI wording/goldens, tests, drift tests, docs, changelog fragment,
  and `TODO.md` removal are complete.

## Decisions already made

- **Zero `-c` now (maintainer Round 2):** Put all non-CLI overrides (reasoning effort, workspace trust, hooks, and
  custom API endpoint) into the per-session profile `--profile <name>`. Do not keep `-c` for reasoning effort; allow and
  document that in Codex 0.177.1 a trusted project's own `.codex/config.toml` can override settings carried in
  `--profile`.
- **Custom permission flags (maintainer Round 2):** Refuse `-p` / `--profile` in Codex Custom permission flags with a
  clear message.
- **Profile lifecycle (maintainer Round 2):** Per-generation Farhelm-named profile file in login-shell `$CODEX_HOME`
  (omitted when empty), `0600` atomic symlink-safe write, best-effort symlink-safe unlink on failed launch unwind,
  superseded Restart, and Delete, with no startup sweep of `$CODEX_HOME`.
- **Verified offline on Codex 0.177.1 during planning:** `--approve-for-me` works on `codex` and before
  `codex resume <id>`, `--enable hooks` and `--profile <name>` parse cleanly after `codex resume <id>` (so
  `{farhelm_args}` placement stays unchanged per `R-DHX8N`/`R-KXBBT`), and `--dangerously-bypass-hook-trust` remains
  present and required for non-persisted hook execution (so `R-V4SDY`, `R-40RP3`, and `R-T520N` stay intact).
- **Approved product rules (maintainer Rounds 2–3):** `R-ANTM3`, `R-AHMF8`, `R-TMZS8`, `R-ZED3J`, `R-VPWKV`, `R-3WWNF`,
  `R-6CA7Y`, `R-QTED7`, `R-V0VJX`, `R-EM332`, plus the new Codex profile rule in `CONTRACT/harness-codex.md`.
- **Review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter.
- **Release note:** Highlighted Breaking entry (see `## Release note` below, settled on 2026-12-13).

## Implementation outline and requirement sources

### Requirement sources

- **User request and Q&A decisions:** Move Codex off deprecated `-c` onto `--approve-for-me` and per-session `--profile`
  files in `$CODEX_HOME` without touching user settings; drop `-c` completely and document trusted-project precedence
  (`TODO.md`, "Move Codex launches off the deprecated `-c` flag"; Round 2–3 Q&A).
- **Binding repository constraints:** `R-48XTJ` (no `kind == Codex` branches in shared code — keep `LaunchSpec`, shim,
  `launch_artifacts`, and `teardown` generic over an optional per-launch profile payload), `R-7NVTN` (no startup sweep
  of `$CODEX_HOME` and no startup sweep of `.codex-profile` in `sweep_launch_dir`), `R-039HR`, `R-HWJTJ`, `R-V7NRR`,
  `R-T37C2`, `R-K84W7`, `R-AFG7P`, `R-QRTWV`, `R-0CBN3`, `R-4Z3DG`, `R-RCF9H`, `R-BHMV9`, `R-62WE3`, `R-4DGJ9`.
- **Planner-proposed implementation choices:** Reuse `LaunchArtifacts` / `parse_launch_file_name`,
  `farhelm_common::files` (`overwrite_private_file_sync` / `write_private_file_sync`), `toml_basic_string`, and
  `launches::validate_custom_options`. Order supervisor profile support **before** (or together with) removing effort
  and trust from helm compilation so every PR in the stack stays valid (`R-BHMV9`, `R-GGZXH`, `R-3WWNF`).

### Stack outline (3 PRs)

**PR 01 (`plan/codex-profile-launches/01-supervisor-codex-profiles`) — Supervisor per-session Codex profile delivery and
cleanup**

1. In `crates/farhelm-supervisor/src/launch.rs`, `service/core.rs`, `service/launch_artifacts.rs`, and
   `service/teardown.rs`:
   - Add an optional `#[serde(default)]` non-secret per-launch profile payload to `LaunchSpec` (generic, no
     `kind == Codex` branch in shared code per `R-48XTJ`).
   - In the launch shim (`exec_launch_spec_with_seam`), resolve `$CODEX_HOME` (falling back to `$HOME/.codex`), refuse
     non-UTF-8 paths via the failure sentinel (`R-039HR`, `R-HWJTJ`), create the directory if needed, write
     `<name>.config.toml` atomically (`0600`, symlink-safe, never touching `config.toml`), and record the written path
     in `<state_dir>/launch/<session>.<generation>.codex-profile`.
   - Extend `LaunchArtifacts` / `parse_launch_file_name` for `.codex-profile` records: keep `.codex-profile` untouched
     by `sweep_launch_dir` for all sessions/generations (like `.host`, `R-7NVTN`/`R-CKFZJ`), and unlink the recorded
     profile target best-effort (symlink-safe regular-file unlink) on failed launch unwind, superseded Restart, and
     session Delete.
2. In `crates/farhelm-supervisor/src/agent_kind/mod.rs` and `codex.rs`:
   - Update `CodexIntegration::farhelm_args` (and profile builder) so Codex Start and Resume emit `--no-daemon`,
     `--dangerously-bypass-hook-trust` + `--enable hooks` (when hooks enabled), and `--profile <farhelm-name>` (omitted
     when the profile would be empty).
   - Populate the profile TOML from `selection.effort` (unless argv already has a legacy
     `-c model_reasoning_effort=...`), `selection.workspace_trust` (unless argv already has a legacy
     `{codex:trusted-cwd}`/`{codex:untrusted-cwd}` placeholder), hooks (`hooks.SessionStart`, `hooks.Stop`), and custom
     API endpoint (`model_provider = "farhelm"`, `[model_providers.farhelm]` with `env_key` only).
   - Keep `SessionLaunch::Legacy` (`inject_hooks` / `codex::hook_refusal`) frozen (`R-K84W7`), keep
     `{codex:trusted-cwd}` / `{codex:untrusted-cwd}` filling intact (`R-AFG7P`, `R-B4ZCE`), and keep Command launches
     unscanned (`R-V7NRR`, `R-T37C2`).
   - Check on local Codex 0.177.1 (offline/unit test or inspect) whether a trusted project's `[hooks]` merges or
     replaces profile `[hooks]`; if it replaces, block per `R-Q6EV7` unless already covered by the approved Codex
     profile rule's trusted-project precedence caveat.
3. Update supervisor specs & manifests in the same PR:
   - `CONTRACT/sessions-restart.md` (`R-AHMF8`, `R-TMZS8` + `spec-lore/HISTORY.md`),
   - `CONTRACT/agent-integration.md` (`R-VPWKV`, `R-EM332`),
   - `CONTRACT/harness-codex.md` (`R-ZED3J`, `R-V0VJX`, `R-AFG7P`, plus the new Codex profile rule),
   - `crates/farhelm-supervisor/src/agent_kind/{CONTRACT,INTERNALS}.md` (new `{farhelm_args}`/profile rule, `R-B4ZCE`,
     `R-Z5CJW`, `R-89EZQ`),
   - `crates/farhelm-supervisor/src/launch/{CONTRACT,INTERNALS}.md` (new shim profile write/cleanup/artifact rules),
   - `crates/farhelm-supervisor/src/service/capture/{CONTRACT,INTERNALS}.md` (`R-32V9K`, `R-P6AC4`, `R-YD5T9`, add
     `"harness-codex"` to `implements`),
   - `crates/farhelm-supervisor/INTERNALS.md` (`R-A9FF3`).

**PR 02 (`plan/codex-profile-launches/02-helm-guarded-and-profile-cutover`) — Switch Codex Guarded to
`--approve-for-me`, stop compiling `-c` effort/trust, and bump protocol**

1. In `crates/farhelm-proto/src/launch.rs` and `crates/farhelm-proto/src/lib.rs`:
   - Update `LaunchHarness::Codex.guarded_flags()` to `&["--approve-for-me"]`.
   - Bump `PROTOCOL_VERSION` (`+1`) and add a protocol-floor rule in `crates/farhelm-proto/CONTRACT.md` beside
     `R-V2WEV`.
2. In `crates/farhelm-helm/src/launches.rs`:
   - Stop compiling `-c model_reasoning_effort=...` and `-c {codex:trusted-cwd}`/`{codex:untrusted-cwd}` into new Codex
     `SessionLaunch::Agent` argv (keep `effort` and `workspace_trust` on `LaunchSelection` for PR 01's supervisor
     profile).
   - Update `with_workspace_trust` to strip legacy `-c {codex:trusted-cwd}`/`{codex:untrusted-cwd}` tokens when updating
     trust on pre-change stored Codex launches (`R-B6R2W`, `R-Q3STY`).
   - Refuse `-p` and `--profile` (separated and joined spellings before `--`) in Codex `validate_custom_options`.
3. Update `crates/farhelm-helm/src/yolo_guard.rs`, `crates/farhelm/src/agent_instructions.rs`,
   `crates/gui/farhelm-gui/src/permission/words.rs`, `crates/gui/farhelm-gui/src/settings/agent_trust.rs`
   (`TrustAgent::Codex` `band_words`), GUI goldens/help (`row_marks_tests.rs`, `goldens/approvals.rs`,
   `goldens/session_pane.rs`), and `crates/farhelm-helm/http-contract/session-list.json`.
4. Update specs & manifests in the same PR:
   - `CONTRACT/launch-agent-options.md` (`R-ANTM3` + `spec-lore/HISTORY.md`, `R-QTED7` summary + detail, `R-3WWNF`,
     `R-6CA7Y`),
   - `crates/farhelm-proto/src/launch/CONTRACT.md` (`R-EC7RJ`),
   - `crates/farhelm-helm/src/launches/INTERNALS.md` (`R-HZQNR`, `R-Q3STY`, `R-416A7`, `R-XAPXM`),
   - `crates/farhelm/src/agent/CONTRACT.md` (add `"launch-agent-options"` and `"harness-codex"` to `implements`).

**PR 03 (`plan/codex-profile-launches/03-tests-docs-and-cleanup`) — Update E2E/drift tests, docs, changelog, and TODO**

1. Update E2E tests (`crates/farhelm/tests/e2e/structured_launches.rs`, `agent_listing_real_stack.rs`,
   `github_checkouts.rs`, `host_creates.rs`) and drift tests (`subagent_rejection.rs`, `drift/base.rs`,
   `drift/screen_status.rs` — passing `CODEX_HOME` via env rather than an `env CODEX_HOME=...` wrapper where profiles
   are expected), adding end-to-end coverage of Codex profile creation, untouched `config.toml`, and cleanup on Restart
   and Delete.
2. Update docs (`website/src/content/docs/docs/agents/codex.md`, `index.mdx`, `agent-wrappers.md`, `custom-commands.md`,
   `how-it-works/agent-hook-injection.md`, `using/start-a-session.mdx`, `using/tensorlake-sandboxes.md`) and add
   `"harness-codex"` to `website/CONTRACT.md` `[[docs]]` for `custom-commands.md`, `agent-wrappers.md`,
   `tensorlake-sandboxes.md`, and `start-a-session.mdx`.
3. Add a changelog fragment under `releasing/changelog.d/` and remove the `TODO.md` entry.

## Scope reassessment

Before implementing a substantial departure from the outline — or after repeated corrective reviews of the same
component — run a fresh-context sub-agent at your own model and effort with the original request, decisions, outline,
current diff, and proposed departure, using this charter verbatim:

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

## Stack, PR discipline, and validation

- Base the stack on `main@origin` (or the plan's own open PRs on resume, never another plan's PRs) using the `jjstack`
  skill. Bookmark format: `plan/codex-profile-launches/<nn>-<short-name>`.
- Keep PRs as drafts; never mark ready and never merge. Restructure commits instead of stacking fixups on top. Never
  edit files under `plans/`.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"), `.agents/validation.md`,
  `.agents/test-evidence.md`, `.agents/test-authoring.md`, and `website/AGENTS.md` (unattended docs edit: start no
  preview server, name changed pages in the report; run `python3 -B scripts/spec-for check` on every PR that edits
  specs).

## Review gate

Before finishing each PR, launch a single fresh-context **Opus 5.5** agent at **high** effort (natively or via
`scode-harness-shellout`, honoring Opus 5.5 high as an explicit demand). Supply the checkout root, the commit range or
bookmark, the acceptance criteria, and a findings file path in your scratch directory, with this charter: review the
PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against acceptance
criteria), design (whether the change fits the codebase and goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to the named file, most severe first, with file, quoted code, what is wrong,
and the smallest fix; edit nothing and touch no VCS state. Address every valid finding before moving on.

## Decision logging and unattended fallback

Log every major design choice in the working log with a scannable `DECISION` label and the alternatives considered.

Never ask the maintainer anything in conversation — no harness question tools, no approval prompts, no optional
follow-up questions, and no turn ending waiting for confirmation (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope and log them as `DECISION`. Any decision only the
maintainer can make (including a material scope expansion, weakened guarantee, or an unlisted rule change that needs the
maintainer) is a block per `plans/.agents/executing.md` step 10. Things the maintainer should know and possible
follow-ups go into the closing report.

## Done criterion

The goal is achieved when every PR in the stack exists as a draft PR on GitHub, has passed its Opus 5.5 high review gate
and required spec-compliance reviews, covers all acceptance criteria and TODO removal, and satisfies the latest
`## Decisions` entry (if any). Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step
11), not part of this goal.

## Spec compliance

Reviewed at planning across 2 shards (`crates/farhelm-proto/src/launch.rs`, `crates/farhelm-helm/src/launches.rs`,
`crates/farhelm-supervisor/src/agent_kind/mod.rs`, `crates/farhelm-supervisor/src/agent_kind/codex.rs`,
`crates/farhelm-supervisor/src/launch.rs`, `crates/farhelm-supervisor/src/service/core.rs`,
`crates/farhelm-supervisor/src/service/launch_artifacts.rs`) plus `--part harness-codex`, `--part launch-agent-options`,
and `--part environments-credentials` (re-reviewed after the Round 2 Zero-`-c` decision).

### Must honor

- `R-RA9ED`, `R-07Q6M`, `R-SDCTZ`, `R-TYPC1`, `R-0VWHZ`, `R-V4SDY`, `R-40RP3`, `R-QRTWV`, `R-0CBN3`, `R-XM628`,
  `R-0ZXXC`, `R-83YSA`, `R-C8CGS`, `R-33R2M`, `R-MDMWV` (`CONTRACT/harness-codex.md`): Keep `--no-daemon`,
  `--dangerously-bypass-hook-trust`, private bearer token (`env_key` only), untouched `$CODEX_HOME/config.toml`, and
  read-only transcript verification.
- `R-GGZXH`, `R-65SFS`, `R-KRCHY`, `R-RRFDG`, `R-P2C21`, `R-ZTZX0`, `R-VP1QF`, `R-WCNA4`, `R-DAWVX`, `R-JRBR8`,
  `R-JW1F1`, `R-84Y3C`, `R-85Y2P`, `R-ERPMS`, `R-A2100` (`CONTRACT/launch-agent-options.md`).
- `R-MQEMM`, `R-4Z3DG`, `R-52Y2H`, `R-T0N58`, `R-WTKZZ` (`CONTRACT/environments-credentials.md`), `R-Q5FB2`, `R-ZCNA5`
  (`crates/SHARED/agent-credentials.md`), `R-RCF9H`, `R-039HR`, `R-0GZCQ`, `R-569FE`, `R-EF0DR` (`CONTRACT/global.md`).
- `R-48XTJ`, `R-7NVTN`, `R-CH45P`, `R-NVVVC`, `R-4DGJ9`, `R-JF35D` (`INTERNALS.md`): No `kind == Codex` branches in
  shared code, no `$CODEX_HOME` startup sweep, no `sweep_launch_dir` deletion of `.codex-profile`, history entries for
  confirmed rules.
- `R-50PZM`, `R-EQTSB`, `R-Q543M`, `R-CDEEH`, `R-0HJQN`, `R-NQHRB`, `R-2NW45`, `R-KXF2K`, `R-63DTB`
  (`crates/farhelm-proto/src/launch/CONTRACT.md`), `R-BHMV9`, `R-GHG95`, `R-62WE3`, `R-AF6SM`, `R-KMQPJ`
  (`crates/farhelm-proto/CONTRACT.md`), `R-NZB2S`, `R-JB7V7`, `R-DHX8N`, `R-KXBBT`, `R-MDN9D`, `R-B6R2W`, `R-X4VC4`,
  `R-7D4TV` (`crates/farhelm-helm/src/launches/{CONTRACT,INTERNALS}.md`).
- `R-V7NRR`, `R-ZW5KV`, `R-FMHBT`, `R-K84W7`, `R-7PZ55`, `R-T37C2`, `R-HWJTJ`, `R-MV2N4`, `R-EMBB6`, `R-3SVDF`,
  `R-ZVWEX`, `R-SQYV8`, `R-CKFZJ`, `R-SEM24`, `R-X68AF`, `R-6HYAQ`, `R-P9FQE`, `R-2CQ24`, `R-8HR8Y`, `R-Q6EV7`,
  `R-T520N`.

### Must change

1. **`R-ANTM3`** (`CONTRACT/launch-agent-options.md`, PR 02 — **approved by maintainer**):
   - Current (detail): `Codex -a on-request -s workspace-write -c approvals_reviewer="auto_review"`.
   - Approved new text (detail, summary unchanged): `Codex --approve-for-me` (with `spec-lore/HISTORY.md` entry).
2. **`R-AHMF8`** (`CONTRACT/sessions-restart.md`, PR 01 — **approved by maintainer**):
   - Current: allowlists opt-in Claude trust edit, opt-in Grok/Antigravity hook files, and four automatic edits.
   - Approved new text: add temporary Farhelm-named per-session Codex profile files in `$CODEX_HOME` (leaving
     `$CODEX_HOME/config.toml` untouched, unlinked best-effort on unwind/Restart/Delete, crash leftovers accepted) to
     the allowed automatic writes, with `spec-lore/HISTORY.md` entry.
3. **`R-TMZS8`** (`CONTRACT/sessions-restart.md`, PR 01 — **approved by maintainer**):
   - Current: "A hook passed on the command line for one launch is allowed because it writes nothing the vendor owns and
     cannot outlive its launch; vendor-owned state is the boundary."
   - Approved new text: add that Codex's temporary Farhelm-named per-session profile file in `$CODEX_HOME` is an allowed
     exception that leaves the user's own `config.toml` untouched and is unlinked best-effort on unwind, Restart, and
     Delete (crash leftovers accepted per `R-7NVTN`).
4. **`R-ZED3J`** (`CONTRACT/harness-codex.md`, PR 01 — **approved by maintainer**):
   - Current: "Granting trust to Codex, Muse or Pi leaves the agent's saved configuration unchanged."
   - Approved new text: "Granting trust to Muse or Pi leaves the agent's saved configuration unchanged; granting trust
     to Codex writes only to Farhelm's temporary per-session profile file in `$CODEX_HOME` and leaves the user's own
     `$CODEX_HOME/config.toml` unchanged."
5. **`R-VPWKV`** (`CONTRACT/agent-integration.md`, PR 01 — **approved by maintainer**):
   - Current: forbids making vendor configuration a condition of launching except OpenCode's `OPENCODE_CONFIG_CONTENT`.
   - Approved new text: add that Codex launches carrying non-empty Farhelm profile overrides (effort, workspace trust,
     hooks, or custom API endpoint) require a writable UTF-8 login-shell `$CODEX_HOME` (plain Codex launches without
     those overrides impose no such condition).
6. **`R-EM332`** (`CONTRACT/agent-integration.md`, PR 01 — **approved by maintainer**):
   - Current (detail): lists visible launch-failure exceptions (vendor flag output, Codex `--no-daemon`, OpenCode
     `--standalone`/`OPENCODE_CONFIG_CONTENT`).
   - Approved new text (detail): add Codex's per-session profile launch failures (unwritable/non-UTF-8 `$CODEX_HOME`,
     wrapper overriding `CODEX_HOME`, duplicate `-p`/`--profile` on a Command launch carrying `{farhelm_args}`, or an
     out-of-window Codex rejecting `--profile`/`--enable hooks`/`--approve-for-me`).
7. **`R-V0VJX`** (`CONTRACT/harness-codex.md`, PR 01 — **approved by maintainer**):
   - Current: "Codex API endpoint supplies Farhelm's provider (ID `farhelm`) whenever Farhelm starts or resumes a Codex
     session, including Restart and opening a saved conversation by ID."
   - Approved new text (detail): add that Farhelm supplies the provider through its per-session Codex `--profile`, so a
     trusted project's `.codex/config.toml` or a wrapper prefix overriding `CODEX_HOME` can take precedence over it.
8. **New rule** (`CONTRACT/harness-codex.md`, PR 01 — **approved by maintainer**):
   - Current: no current rule.
   - Approved new text: record Codex's temporary per-session profile lifecycle (plain Farhelm-named
     `$CODEX_HOME/<name>.config.toml`, `0600` atomic symlink-safe write, omitted when empty, never editing user
     `config.toml` or writing bearer tokens, best-effort unlink on unwind/Restart/Delete with no startup sweep,
     login-shell `$CODEX_HOME` only, no version probe, and documenting that Codex 0.177.1 lets a trusted project's
     `.codex/config.toml` override profile-carried settings including reasoning effort, hooks, and custom endpoint).
9. **`R-QTED7`** (`CONTRACT/launch-agent-options.md`, PR 02 — **approved by maintainer**):
   - Current: refuses empty lists and incomplete quotes.
   - Approved new text (summary + detail): also state that harness-reserved flags (`--leader`/`--no-leader` on Grok,
     `-p`/`--profile` and value forms before `--` on Codex) are refused with a clear message.
10. **`R-3WWNF` & `R-6CA7Y`** (`CONTRACT/launch-agent-options.md`, PR 02 — **approved by maintainer**):
    - Current: say "trust arguments" / "trust argument".
    - Approved new text: reword to "per-launch trust overrides (CLI flags for Muse/Pi, per-session profile for Codex)".
11. **Module contracts & plainly stale mechanism (PR 01 / PR 02):** `R-AFG7P` detail (`CONTRACT/harness-codex.md`), new
    protocol-floor rule (`crates/farhelm-proto/CONTRACT.md`), `R-EC7RJ` (`crates/farhelm-proto/src/launch/CONTRACT.md`),
    `R-HZQNR`, `R-Q3STY`, `R-416A7`, `R-XAPXM` (`crates/farhelm-helm/src/launches/INTERNALS.md`), new rule + `R-B4ZCE`
    (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`), `R-Z5CJW`, `R-89EZQ`
    (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`), new rules in
    `crates/farhelm-supervisor/src/launch/{CONTRACT,INTERNALS}.md`, `R-32V9K`, `R-P6AC4`, `R-YD5T9`
    (`crates/farhelm-supervisor/src/service/capture/{CONTRACT,INTERNALS}.md`), `R-A9FF3`
    (`crates/farhelm-supervisor/INTERNALS.md`).

### Planning checklist of concerns

- **R-3BX7G (supervisor wire):** Yes — `PROTOCOL_VERSION += 1` + protocol-floor rule in
  `crates/farhelm-proto/CONTRACT.md` because Codex effort and trust move off compiled argv into the supervisor profile.
  Opened `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-proto/src/launch/CONTRACT.md`,
  `crates/SHARED/agent-relay.md`, `crates/farhelm-helm/src/launches/{CONTRACT,INTERNALS}.md`.
- **R-6D400 (terminal/agent host wire):** No.
- **R-RDJKN (release site/web):** No.
- **R-ZM4W8 (persisted state):** Yes — newly stored Codex `SessionLaunch::Agent` argv shape, `#[serde(default)]`
  `LaunchSpec` profile payload, `.codex-profile` launch artifacts, and temporary `$CODEX_HOME/<name>.config.toml`.
  Opened `crates/farhelm-helm/src/store/CONTRACT.md`, `CONTRACT/settings-and-preferences.md`,
  `crates/farhelm-supervisor/src/launch/INTERNALS.md`.
- **R-QMPWJ (running sessions):** Yes — pre-change stored Codex launches, `SessionLaunch::Legacy`, and in-flight
  `LaunchSpec` files stay readable and runnable. Opened `crates/agent-host/CONTRACT.md` and
  `crates/farhelm-supervisor/src/launch/INTERNALS.md`.
- **R-C5698 (installer/updater layout):** No.
- **Path-independent concerns:** Wire/persisted/fixtures = yes (`http-contract/session-list.json`, GUI goldens); restart
  survival = yes (`.codex-profile` untouched by `sweep_launch_dir`); installer/updater/release site = no; agent
  CLI/terminal = yes (`agent_instructions.rs` Codex Guarded prose; Codex receives
  `--approve-for-me`/`--enable hooks`/`--profile`); outbound/credentials/trust/destructive = yes (endpoint `base_url` +
  `env_key` only, workspace trust in profile, best-effort profile unlink; opened `environments-credentials`,
  `launch-agent-options`, `security`); per-harness branch outside map = no (`R-48XTJ`).

Execution MUST run the spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) on every PR that edits a
spec file (PR 01, PR 02, and PR 03 if `website/CONTRACT.md` changes) and on the full stack before delivery. Any rule
change not listed above, if it needs the maintainer, is a block.

## Release note

**Codex sessions now use temporary per-session profiles instead of deprecated command-line overrides.** To pass session
settings to Codex without modifying your `config.toml`, Farhelm previously used `-c` overrides; because Codex has
deprecated `-c`, Farhelm now uses temporary per-session `--profile` files instead. New launches refuse `-p` or
`--profile` in Custom permission flags, and any existing Codex session with those flags saved will fail on Restart or
Replace until you remove the flag with "Replace with…".

## Decisions

### 2026-12-13: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-13 (claim d01f52).
>
> ### What this plan is
>
> Codex has deprecated its `-c` command-line overrides, and Farhelm used `-c` for every Codex session it started or
> resumed: for Guarded sessions' approval settings, for the reasoning effort and workspace trust chosen in the launcher,
> for the conversation hooks that let Farhelm track and resume conversations, and for a recipe's or host's custom API
> endpoint. During planning you decided Farhelm should stop using `-c` entirely: Guarded sessions get Codex's own
> `--approve-for-me`, and everything else goes into a temporary profile file Farhelm writes for each session into
> Codex's configuration folder (`$CODEX_HOME`, normally `~/.codex`) and names with `--profile`. Your own `config.toml`
> stays untouched, and Farhelm removes the profile file on Restart, Delete and failed launches.
>
> All three PRs are built and pushed as drafts (#5402 for the supervisor's profile, #5406 for the launcher's switch, and
> #5411 for the tests and docs). Three things came up while building them that change a promise you approved, so they
> need your call before this lands. The spec-compliance review of the whole stack raised these three and nothing else
> that needs you; the wording fixes it asked for are already in the stack.
>
> ### Question 1: a wrapper that sets `CODEX_HOME` silently loses Farhelm's settings
>
> An agent wrapper is a command prefix the user configures to run in front of the agent (for example
> `env CODEX_HOME=~/work-codex`). Farhelm writes the profile into the Codex folder the login shell sees, before the
> wrapper runs. If the wrapper then points Codex at a different folder, Codex does not find the profile, and Codex
> ignores a profile name it finds no file for instead of failing (seen on 0.177.1 and again on 0.177.4). The session
> starts normally but without Farhelm's settings: no conversation hooks (so Farhelm cannot follow the conversation or
> resume it on Restart), no workspace trust, not the reasoning effort the user chose, and not the recipe's or host's
> custom API endpoint (Codex then talks to its default provider with whatever login that folder holds). Today, with
> `-c`, such a wrapper gets all of these settings, so this change silently breaks setups that work now.
>
> The rule text you approved at planning listed "a wrapper overriding `CODEX_HOME`" as one of the ways a Codex launch
> fails visibly. It does not fail; it runs quietly without the settings. (Another rule you approved in the same round
> said a wrapper's `CODEX_HOME` "can take precedence over" the profile, so the two approved texts already pulled in
> different directions.) The specs in the stack currently say what actually happens (a silent run without the profile)
> and the docs tell users to set `CODEX_HOME` in their login shell rather than in a wrapper.
>
> Making it fail visibly in general is not available: Farhelm writes the profile before the wrapper runs and never sees
> the folder Codex ends up reading, and Codex itself does not complain. There is no data on how many users set
> `CODEX_HOME` in a wrapper rather than in their login shell.
>
> Options:
>
> - **Accept it and document it (recommended).** Keep the stack as built. Users who need a different Codex folder set
>   `CODEX_HOME` in the login shell, which Farhelm follows. Recommended because every alternative below handles only
>   some ways of setting the variable and still leaves the rest silent, while the login shell already gives users a
>   supported way to choose the folder. No further work. Cost: a wrapper that sets `CODEX_HOME` keeps working but loses
>   tracking, trust, effort and the endpoint without any sign, which is worst for the endpoint case.
> - **Warn when a Codex wrapper mentions `CODEX_HOME`.** Farhelm would show a warning where such a wrapper is
>   configured, pointing at the login shell instead. Cost: a small change, but a text match that misses wrappers setting
>   it inside a script or shell function, and it warns rather than fixes.
> - **Recognize `CODEX_HOME=` in the wrapper.** Farhelm would read a leading `CODEX_HOME=…` (or `env CODEX_HOME=…`) from
>   the wrapper prefix and write the profile there. Cost: Farhelm starts parsing wrapper prefixes, which it does not do
>   today, and it still misses wrappers that set the variable some other way (a script, a shell function).
> - **Keep hooks on `-c` when a wrapper is present.** Conversation tracking would survive a wrapper. Cost: brings back
>   the deprecated flag you decided to drop, and effort, trust and the endpoint are still lost.
>
> ### Question 2: `--approve-for-me` may cover only the first conversation of a Guarded session
>
> Guarded is the permission mode in which Codex keeps its workspace sandbox and asks Codex's own automatic reviewer to
> approve eligible actions, rather than asking the user for each one or skipping approvals (YOLO). You approved
> switching Guarded Codex launches from the old flags
> (`-a on-request -s workspace-write -c approvals_reviewer="auto_review"`) to `--approve-for-me`. Codex's help (0.177.1,
> and still 0.177.4) says `--approve-for-me` "applies to the initial conversation only". Its source shows it sets
> automatic review, on-request approvals and the workspace sandbox for the conversation the launch opens or resumes. The
> old flags applied to the whole Codex process.
>
> So if a user starts a new conversation inside a running Guarded Codex session (`/new` or `/clear`), that conversation
> may fall back to the user's own Codex approval and sandbox settings, while Farhelm still shows the session as Guarded.
> This was not tested against a live Codex; confirming it takes one Guarded Codex session with a real `/new` turn, which
> spends vendor turns. In the other direction, a test recorded on the TODO entry this plan came from showed
> `--approve-for-me` kept automatic review on even when a trusted project's settings tried to turn it off, which the old
> flags did not guarantee. Because Guarded is an approval and sandbox promise, a weaker guarantee here is a security
> rule change that only you can accept.
>
> Options:
>
> - **Also put Guarded's settings in the profile (recommended).** For Guarded launches, the per-session profile would
>   also carry automatic review, on-request approvals and the workspace sandbox, so they apply to every conversation in
>   the Codex process, while `--approve-for-me` still pins the first one. This keeps the Guarded promise for `/new` and
>   `/clear` conversations, except where a trusted project's own Codex settings override the profile, which is the same
>   exception the conversation hooks already have and that you accepted at planning. Cost: three more settings in a file
>   you approved for effort, trust, hooks and the endpoint only, one more PR of work, and the profile's effect on later
>   conversations is no better tested than the gap itself.
> - **Ship as built and record the gap.** Add a known-gap rule: "`--approve-for-me` applies to the conversation a launch
>   opens or resumes; a later `/new` or `/clear` conversation may follow the user's own Codex approval and sandbox
>   settings, and the session still counts as Guarded." Docs say the same. Cost: after `/new` or `/clear`, a session
>   shown as Guarded may run with whatever approval settings the user's own Codex configuration has, possibly none.
> - **Drop `--approve-for-me` and go back to `-a on-request -s workspace-write`.** These are ordinary flags, not the
>   deprecated `-c`, but Codex refuses either of them together with `--approve-for-me` (checked on 0.177.4), so this
>   replaces it rather than adding to it. Cost: without the dropped `-c approvals_reviewer`, nothing turns on Codex's
>   automatic reviewer, so every Guarded Codex session would ask the user for each approval instead, which is not what
>   Guarded means for the other agents.
>
> The recommendation does not depend on that live test: if a `/new` conversation turns out to keep Guarded's settings
> anyway, the extra profile settings are redundant but harmless. The stack currently describes Guarded Codex sessions as
> using `--approve-for-me` and does not mention this gap yet; whichever option you choose, its specs, docs and the
> launcher's wording about Guarded Codex sessions are updated to match.
>
> ### Question 3: saved Codex sessions whose Custom flags name their own profile now fail at Restart
>
> A Custom permission lets the user type extra Codex flags into the launcher. New launches now refuse `-p` and
> `--profile` there, as you approved, because Farhelm passes its own `--profile` and Codex refuses a second one.
> Sessions saved before this change keep their old flags, so a saved Codex session whose Custom flags include `-p` or
> `--profile` now fails to start at its next Restart or plain Replace: Codex prints its error in the terminal and exits.
> The user has to use "Replace with…" and take the flag out. The rule text you approved named this visible failure only
> for command launches (where the user writes the whole command); the stack applies the same rule to these saved
> launcher sessions. Such sessions should be rare, since it takes a Custom permission with a Codex profile flag typed in
> by hand.
>
> Options:
>
> - **Accept the visible failure (recommended).** The user sees why it failed and fixes it once. Cost: a session that
>   worked before the update fails until the user edits it.
> - **Leave Farhelm's profile off for those sessions.** The supervisor would notice the stored flag and not pass its own
>   `--profile`, so the session starts with the user's profile. Cost: it then runs without Farhelm's settings (no
>   conversation tracking or resume, not the chosen effort or trust, no custom endpoint), with no sign of it, the same
>   silent loss as Question 1.
> - **Refuse it with Farhelm's own message.** The supervisor would notice the stored flag and fail the Restart with a
>   message naming the flag and "Replace with…", instead of leaving Codex's error in the terminal. Cost: more code for a
>   rare case whose outcome is the same as the first option.

The maintainer's answer:

Maintainer answers (2026-12-13):

- Question 1 (wrapper / custom `codex` binary overriding `CODEX_HOME`): "Let's move ahead and unblock with the app
  server probing strategy, with a requirement that it must be clear in code comments why we are doing this."
- Question 2 (`--approve-for-me` and Guarded settings in later conversations): "I'm fine with number 2. I think it's
  cleaner to put this in the profile anyway." (Confirmed: keep both `--approve-for-me` and Guarded settings in the
  per-session profile: "Yes, that looks good, and yes, we're keeping both of it in the same profile. Now that we have
  the actual mechanism, let's just use it.")
- Question 3 (saved Codex sessions with `-p` / `--profile` in Custom flags failing at Restart): "For number 3, let's
  just document it in release notes and accept it." "This should already also be a highlighted release note item."

Agreed implementation details for the executor:

1. **Probe effective `CODEX_HOME` via `codex app-server --listen stdio://`:**
   - Whenever a Codex launch needs a non-empty per-session profile (never when no profile is being written), probe the
     effective `CODEX_HOME` by invoking the launch's actual command prefix and executable (so both Farhelm wrapper
     prefixes and `codex` wrapper scripts/binaries on `PATH` are covered) with `app-server --listen stdio://`, sending
     one JSON-RPC `initialize` request on stdin, reading the first response line's `result.codexHome`, and closing stdin
     so the ephemeral probe exits cleanly (with a bounded timeout and bounded read).
   - Write the per-session profile file into the probed `codexHome` (keeping the existing UTF-8, `0600`, atomic,
     symlink-safe write and `.codex-profile` cleanup recording). If the probe fails, times out, or returns no usable
     `codexHome` (for example, a wrapper that does not forward subcommands), fall back to the login shell's
     `$CODEX_HOME` (`$HOME/.codex` when unset or empty) and log a warning.
   - Add clear, didactic code comments explaining _why_ this probe exists: Codex rejects absolute paths in `--profile`
     and silently ignores missing profiles; either a Farhelm wrapper prefix or a `codex` wrapper binary on `PATH` may
     override `CODEX_HOME` after the login shell; `codex app-server --listen stdio://` runs an ephemeral, offline,
     zero-inference instance that does not conflict with a running background app-server daemon and returns the exact
     resolved `codexHome` in its `initialize` reply (at the cost of initializing Codex's state files in that folder and
     running any wrapper twice); and a future direct Codex integration over `app-server` will eliminate per-session
     profile files altogether.
   - Keep `LaunchSpec` / launch-shim plumbing generic over the optional profile/probe capability per the exhaustive
     per-harness rule (`R-48XTJ`). Update specs, docs, and unit/E2E tests to cover the probe (including a wrapper
     overriding `CODEX_HOME` and fallback on probe failure).

2. **Put Guarded's settings in the per-session profile as well:**
   - Keep `--approve-for-me` on Guarded Codex launches (so the initial conversation is pinned even against
     trusted-project overrides) and also write Guarded's settings (automatic review, on-request approvals,
     workspace-write sandbox — verify the exact Codex TOML keys against installed Codex 0.177.x) into the per-session
     profile so `/new` and `/clear` conversations stay Guarded too (with the same trusted-project precedence caveat
     already accepted for profile settings). Update specs, docs, launcher/settings wording, and tests to match.

3. **Accept and highlight old Custom `-p` / `--profile` failures in release notes:**
   - Accept the visible failure on Restart / plain Replace for pre-existing saved Codex sessions whose Custom permission
     flags contain `-p` or `--profile`.
   - The plan's `## Release note` section has been updated to the maintainer's approved highlighted Breaking entry; keep
     the PR's changelog fragment (`releasing/changelog.d/`) consistent with it.

### 2026-12-13: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-13 (claim 99608e).
>
> ### Landing review: two kinds of Codex launch still run silently without Farhelm's profile
>
> **What this plan is.** Codex deprecated the `-c` command-line overrides Farhelm used for every Codex session, so this
> plan moves Farhelm's per-launch settings into a temporary per-session profile file that Farhelm writes into Codex's
> configuration folder (`$CODEX_HOME`, by default `.codex` in the home directory) and names with `--profile`. The
> profile carries the conversation hooks that let Farhelm follow and resume a conversation, the reasoning effort and
> workspace trust chosen in the launcher, a recipe's or host's custom API endpoint, and, for Guarded sessions, Guarded's
> approval and sandbox settings for conversations started later in the session (`/new`, `/clear`). Codex quietly ignores
> a profile name it finds no file for, so a profile written into the wrong folder means the session runs without any of
> these settings, with no sign of it.
>
> **What you decided.** When the executor blocked on this earlier (2026-12-13), you chose to have Farhelm ask Codex
> itself where its folder is, by running the session's own wrapper and `codex` once with `app-server` before the launch
> (the probe), so that a wrapper or `codex` script that points `CODEX_HOME` elsewhere still gets the profile; and, when
> Codex cannot be asked, to fall back to the login shell's folder and log a warning. You also chose to carry Guarded's
> settings in the profile.
>
> **What the landing review found.** Nothing is merged yet; main holds none of this plan. The stack is built, rebased
> onto current main and passes its checks. The spec-compliance review at landing found two cases the probe cannot fix,
> which the plan's specs and docs now describe as accepted gaps, but which no decision of yours covers:
>
> 1. **A wrapper that runs Codex in a container or sandbox with its own Codex folder.** The probe runs inside the
>    container and answers correctly, but with a folder on the container's filesystem, while Farhelm writes the profile
>    on the host. If the host cannot write that path, the launch fails visibly. If it can (the same path often exists on
>    the host, such as `.codex` in the home directory), the profile lands in a host folder Codex never reads, and the
>    session runs without hooks, effort, trust or the custom endpoint, and, for a Guarded session, without Guarded's
>    settings in later conversations. The conversation the launch opens is still Guarded, because `--approve-for-me`
>    (the Guarded launch flag Farhelm passes to Codex) is on the command line. No warning is written. This is a
>    regression: before this plan such a wrapper received all these settings on the command line, so they worked inside
>    the container. Such a user has no supported way to get them back short of making the same folder visible at the
>    same path on the host and inside the container (for example by mounting it), which Farhelm does not set up.
> 2. **A custom command launch that sets `CODEX_HOME` inline, or runs a program not named `codex` that uses a different
>    Codex folder.** Farhelm never reads a custom command's text, so the probe runs plain `codex` and answers the host's
>    folder. The session's own Codex then looks in another folder, and the session runs without the profile's settings,
>    again with no warning. Setting `CODEX_HOME` in the login shell instead (for a program that honours it) keeps them.
>
> The Codex, wrapper and custom-command docs pages already tell users to set `CODEX_HOME` in the login shell and say
> that these setups lose Farhelm's settings. Neither case can be detected in general: Farhelm cannot tell that a probed
> folder belongs to a container, and reading a custom command's text is something Farhelm deliberately never does.
>
> **The question.** Do you accept these two silent gaps as the plan's specs describe them?
>
> 1. **Accept and document them (recommended).** Note your acceptance in the design record beside your earlier decision,
>    and name the container case in the release note's caveats next to the inline `CODEX_HOME` one (the docs pages
>    already cover both). No code change. Cost: container-wrapper users regress, silently losing conversation tracking,
>    the chosen effort and trust and any custom endpoint, and a Guarded session's later conversations follow the
>    container's own Codex settings; a custom command that sets `CODEX_HOME` inline loses the same settings.
> 2. **Warn when a Codex session's conversation hooks never report.** Farhelm would note in the session (for example in
>    the details bar) when a Codex session that should report its conversation has not done so after its first prompt,
>    pointing at the login shell's `CODEX_HOME`. Cost: new detection and wording across the supervisor and the desktop,
>    more than this plan set out to build; it warns after the fact rather than fixing anything, it cannot tell these
>    cases apart from a hook that fails for other reasons, and its advice to set `CODEX_HOME` in the login shell does
>    not help a container-wrapper user.
> 3. **Keep the old `-c` overrides for every wrapped launch and every custom command launch.** Farhelm cannot tell which
>    of these are affected, so it would have to be all of them. This fixes both gaps for as long as Codex still accepts
>    `-c`; the review found no announced removal date. Cost: those launches keep the deprecated flag you decided to
>    drop, two ways of carrying the same settings stay in the code, and these launches break outright when Codex removes
>    `-c`.
>
> **Recommendation: option 1.** Option 3 is the only one that fixes the gaps, and only until Codex removes `-c`, at the
> price of keeping the mechanism you decided to retire for every wrapped and custom launch. Option 2 only warns, late
> and without telling the cause. Accepting the gaps does knowingly regress container-wrapper users; the Guarded part of
> that is limited to conversations started after the first one, the same kind of exception you already accepted when you
> agreed that a trusted project's own Codex settings may override what Farhelm's profile carries.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under the standing delegation for blocks that are
not huge (`plans/.agents/landing.md`, "Answering blocks"). A later change of mind is a follow-up, not a reason to stop
this plan.

**Decision: option 1, accept and document both gaps.** Codex launches whose wrapper runs Codex in a container or sandbox
with its own Codex folder, and custom command launches that set `CODEX_HOME` inline or run a program not named `codex`
that uses a different Codex folder, may run without Farhelm's per-session profile, with no warning. No code change is
needed for them.

What the executor does before delivering again:

- Record this acceptance in the design record beside the earlier probe decision, saying it was the landing monitor's
  answer on the maintainer's behalf, so the specs' accepted-gap wording rests on a decision.
- Add the container and sandbox wrapper case to the changelog fragment's caveats, next to the inline `CODEX_HOME` one:
  such a wrapper used to receive Farhelm's settings on the command line and no longer does, unless the same Codex folder
  is visible at the same path on the host and inside the container.
- Optional, at the executor's judgment: say in the fragment that the refusal of a custom command carrying its own
  `-p`/`--profile` also applies when such a command is reused through Replace with, Clone, an inherited spawn or a
  template.

The landing had already rebased the stack onto main and resolved one conflict in the Codex docs page (main's wording
about which hosts the folder-trust switch covers, kept together with this plan's sentence about the profile); that
rebase was not pushed, so the next landing repeats it. All checks passed on the rebased stack.

### 2026-12-14: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-13 (claim ffaf9e).
>
> ### What this plan is
>
> Codex has deprecated its `-c` command-line overrides. They still work today, but at planning you chose to stop using
> them. Farhelm used `-c` for every Codex session. This plan moves Farhelm's per-launch settings into a temporary
> profile file instead. Farhelm writes the file into Codex's configuration folder (`$CODEX_HOME`, by default `.codex` in
> the home directory) and names it with `--profile`. The profile carries several settings:
>
> - the conversation hooks that let Farhelm follow and resume a conversation;
> - the reasoning effort and project trust chosen in the launcher;
> - a recipe's or host's custom model endpoint;
> - for Guarded sessions, Guarded's approval and sandbox settings.
>
> Guarded is the permission mode in which Codex keeps its workspace sandbox and lets Codex's automatic reviewer approve
> eligible actions. Guarded sessions now start with Codex's own `--approve-for-me`, which covers only the conversation
> the launch opens. The profile's copy of Guarded's settings is what keeps later conversations in the session (`/new`,
> `/clear`) Guarded too. Before this plan, Guarded's flags were on the command line and applied to the whole Codex
> process.
>
> ### What was decided, and what the review found
>
> An agent wrapper is a command prefix you can configure in Farhelm to run in front of the agent. The plan blocked at
> landing on two kinds of launch that silently run without Farhelm's profile:
>
> - an agent wrapper that runs Codex in a container or sandbox with its own Codex folder (Farhelm writes the profile on
>   the host, and Codex inside the container never reads it);
> - a custom command (a session started from a command line the user writes in full, rather than one the launcher
>   composes) that sets `CODEX_HOME` inline.
>
> The landing monitor answered that block on your behalf: accept and document both gaps, with no code change. This
> plan's stack now applies that answer. The stack is rebased onto current main. The spec's design notes for these Codex
> launches record the acceptance. The Codex, agent-wrapper and custom-command docs pages and the release note's caveats
> name both cases. All three PRs (#5402, #5406, #5411) are pushed as drafts, and nothing is merged.
>
> The final spec-compliance review of the stack found that one part of that answer falls outside what the landing
> monitor may decide for you. Take a Guarded session behind such a container wrapper. The conversation the launch opens
> stays Guarded, because `--approve-for-me` is on the command line. But every later conversation in that session
> (`/new`, `/clear`) follows the container's own Codex approval and sandbox settings, which may have no automatic review
> or sandbox at all. Farhelm still shows the session as Guarded, and nothing warns about it. Before this plan, such a
> session was Guarded in every conversation. That weakens an approval and sandbox guarantee. The planning system leaves
> any answer that weakens security to you, so the monitor's acceptance of this part does not stand until you confirm it.
>
> The inline `CODEX_HOME` case has no Guarded part. Farhelm never composes a custom command's permissions, so such a
> session is never Guarded and its profile carries no Guarded settings.
>
> The rest of the monitor's answer stands either way. Both kinds of launch also lose the profile's other settings
> (conversation tracking, reasoning effort, project trust and the custom endpoint). For tracking there is one warning:
> Farhelm's existing notice fires when a Codex session reports no conversation about a minute after its first prompt.
> Nothing warns about the lost Guarded, effort, trust or endpoint settings.
>
> No design inside the plan avoids this. Only two things carry Guarded's automatic review to every conversation in the
> Codex process: `-c`, which you chose to stop using, and the profile, which the container's Codex does not read.
> Farhelm cannot tell that an agent wrapper runs a container. For the same reason, refusing Guarded for wrapped Codex
> launches, or not showing them as Guarded, is not offered: it would hit every agent wrapper, and most are not
> containers.
>
> ### The question
>
> Do you accept that a Guarded Codex session behind an agent wrapper that runs Codex in a container or sandbox with its
> own Codex folder is Guarded only for the conversation its launch opens?
>
> - **Accept it (recommended).** The executor adds your confirmation to the spec's design notes, and the Codex rule that
>   lists the cases the profile does not reach cites that confirmation. No code change. Cost: in that setup, `/new` and
>   `/clear` conversations run with whatever approval and sandbox settings the container's Codex folder holds, while the
>   session still reads as Guarded. Recommended because the case is narrow: Guarded, plus a container wrapper with its
>   own Codex folder, plus a conversation started inside the session. The user who builds such a container also controls
>   the Codex settings in it. The docs pages and the release note's caveats already name the case. The only fix is the
>   `-c` flag you chose to stop using.
> - **Keep the old Guarded flags for wrapped Guarded launches.** A Guarded Codex launch with an agent wrapper would get
>   the old `-a on-request -s workspace-write -c approvals_reviewer="auto_review"` in place of `--approve-for-me` (Codex
>   refuses the two together). Guarded would then cover every conversation inside a container again, and the profile's
>   other settings would be unchanged. Cost: `-c` comes back for every wrapped Guarded launch, since Farhelm cannot tell
>   which wrappers run containers. Those launches break outright once Codex removes `-c`. Guarded would be carried two
>   ways in the code, and this means another round of building and testing. That the newest Codex still honours this
>   `-c` setting has not been rechecked. If it no longer does, this option would not restore Guarded at all.
> - **Accept it, and also warn in the launcher.** The gap is accepted as in the first option. In addition, when a
>   Guarded Codex launch has an agent wrapper, the launcher would say that later conversations stay Guarded only if
>   Codex inside the wrapper reads the same Codex folder as the host. Cost: it warns rather than fixes, it shows for
>   every agent wrapper (most are not containers), and it adds new launcher wording and tests.

The maintainer's answer:

Maintainer answer (2026-12-13): "Yes, this is something we accept."

Decision: option 1 — accept that a Guarded Codex session behind an agent wrapper that runs Codex in a container or
sandbox with its own separate Codex folder is Guarded only for the conversation its launch opens. No code change is
needed; record the maintainer's confirmation in the spec's design notes and cite it from the Codex rule listing the
cases the profile does not reach.

### 2026-12-14: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-14 (claim c91497).
>
> ### Landing blocked: Guarded lapsing when a wrapper redirects Codex's folder and fails the probe
>
> The landing monitor blocked this plan at landing. None of its PRs merged, and main holds none of its work. The monitor
> rebased the stack onto the current main (which gained the host provisioning and credentials plan; nothing in it
> interacts with Codex launches), made two wording fixes the review asked for, and pushed the result (#5402, #5406,
> #5411). The next executor should build on the pushed stack and not rebase again. Clippy and the supervisor, protocol,
> desktop, end-to-end launch and helm test suites passed on the rebased stack (recorder runs `18c11ce0`, `16251ed3`,
> `fe334c94`, `71917d18`, `b282fd08`). One question is left, and it is yours: it weakens what Guarded promises, which
> the monitor may not accept on your behalf.
>
> #### Background
>
> For a Guarded Codex session this plan uses two things: Codex's `--approve-for-me` flag, which covers only the
> conversation the launch opens, and Guarded's approval and sandbox settings written into the session's own profile
> file, which covers the conversations after it (`/new`, `/clear`). The profile file goes into Codex's configuration
> folder. To find that folder, Farhelm runs the session's own command once and asks Codex where its folder is (the probe
> you chose on 2026-12-13). When the probe gets no answer, Farhelm falls back to the folder the login shell names, and
> writes a warning into the session's hook log.
>
> You have confirmed two cases where a Guarded Codex session stays Guarded only for its first conversation: a trusted
> project's own Codex settings overriding the profile, and a wrapper that runs Codex in a container or sandbox with its
> own Codex folder (your answer of 2026-12-13).
>
> #### What the landing found
>
> The landing's spec review found a third case. An agent wrapper (or a `codex` script earlier on `PATH`) that points
> Codex at a different folder on the same machine, and that also does not answer the probe, because it does not pass
> Codex's `app-server` subcommand through or takes more than ten seconds to answer. Farhelm then writes the profile into
> the login shell's folder, Codex reads the other folder, and every conversation after the first follows that folder's
> own approval and sandbox settings, possibly none, while Farhelm still shows the session as Guarded. The only sign is
> the warning in the hook log. Before this plan, Guarded's old flags covered every conversation in the session.
>
> This needs a wrapper that both redirects Codex's folder and breaks or slows Codex's own subcommands. A wrapper that
> sets the folder and passes its arguments through answers the probe, and then the profile goes to the right folder. A
> wrapper that fails the probe without redirecting the folder is also fine: the fallback folder is the right one. How
> often the bad combination occurs is not known. Farhelm's docs tell users to set Codex's folder in the login shell
> rather than in a wrapper, so it takes a hand-written wrapper that goes against that advice and also mishandles Codex's
> subcommands.
>
> #### Options
>
> - **A. Accept it, like the container case (recommended).** The executor adds this case to the rule that lists where
>   the profile does not reach and records your confirmation in the spec's design notes. No code change. The cost: in
>   this rare setup, a session shown as Guarded runs later conversations without Guarded's settings, with only the hook
>   log saying the probe failed. Recommended because the setup is rare and goes against the documented one, it matches
>   the container case you accepted, and B and C would also act on sessions that are fine. Taking A now and C later as a
>   follow-up is possible.
> - **B. Refuse such launches.** A Guarded Codex launch with a wrapper whose probe gets no answer fails to start, with
>   an error naming the wrapper. Farhelm cannot tell whether such a wrapper redirects Codex's folder, so this also
>   refuses launches whose fallback folder is right and that would stay Guarded, which may well be most probe failures.
>   It needs new code in the supervisor and its tests.
> - **C. Start the session, but show the problem.** When a Guarded Codex launch's probe gets no answer, Farhelm would
>   show a visible warning on the session (in the terminal or as a session notice) instead of only in the hook log,
>   saying later conversations may not be Guarded. The session still runs, so the gap stays; only its visibility
>   changes. Like B, it cannot tell a redirecting wrapper from a harmless one, so it would also warn on sessions that
>   are fine. It needs new code to carry the warning from the launch to the session's view, and you would still be
>   accepting the gap itself.
>
> B and C send the plan back for new code before it can land; A needs only the spec and history edits. Restoring the old
> flags is not an option: Codex refuses its separate approval and sandbox flags together with `--approve-for-me`, and
> the plan dropped the deprecated `-c` overrides at your request.

The maintainer's answer:

Maintainer answer (2026-12-13): "Hard failure. This is obvious to me. I don't know how that other wording crept in.
Probably just a wall of ridiculous, verbose text that I approved."

Decision: Drop the login-shell fallback when the `codex app-server` home probe fails.

- Whenever a Codex launch needs a per-session profile and runs the home probe, a probe failure (error, timeout, invalid
  response, or no usable `codexHome`) must fail the launch visibly via the launch failure sentinel with a clear error
  message — never fall back to the login shell's `$CODEX_HOME` / `~/.codex` and silently continue.
- This supersedes the fallback clause in the earlier 2026-12-13 decision ("If the probe fails, times out, or returns no
  usable `codexHome` ... fall back to the login shell's `$CODEX_HOME` ... and log a warning").
- Codex launches that need no per-session profile still skip the probe and write no profile. Pre-existing launch specs
  on disk without a probe field (`home_probe: None`) keep their existing login-shell resolution for in-flight
  compatibility.
- Build on the pushed stack (#5402, #5406, #5411) without rebasing again (per the landing block note). Update the
  supervisor implementation, specs (removing the fallback wording and recording that probe failure is a visible launch
  failure, with no Guarded-lapse gap for probe failure), docs, changelog fragment if affected, and unit/E2E tests
  accordingly.

### 2026-12-14: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-14 (claim c73d9d).
>
> ### Blocked at landing: older Guarded Codex sessions would start auto-approving at their next Restart or Replace
>
> The landing monitor blocked this plan while landing it on 2026-12-14. None of its PRs has merged; main holds nothing
> of this plan. The stack rebased cleanly onto the latest main, its checks passed so far, and the landing's cross-plan
> review found no interaction with what landed meanwhile. One finding of the landing's spec-compliance review needs your
> decision: it loosens approvals for existing sessions (actions the user used to approve would be approved by Codex's
> reviewer instead), and it goes against an earlier decision of yours.
>
> #### The problem
>
> A Guarded Codex session keeps Codex's workspace sandbox and, since the change you approved on 2026-12-11, asks Codex's
> automatic reviewer to approve eligible actions instead of asking the user. That change shipped only in 0.47.0-rc.6.
> Every earlier release, stable v0.46.0 and the 0.47 candidates rc.1 to rc.5 included, saved Guarded Codex sessions with
> on-request approvals and the workspace sandbox only, leaving the reviewer to the user's own Codex configuration: by
> default, Codex asks the user. When you approved the reviewer, you decided that running sessions and saved commands
> keep their old flags.
>
> This plan puts Guarded's settings (on-request approvals, the workspace sandbox and the automatic reviewer) into the
> per-session profile, as you chose on 2026-12-13, so that they cover every conversation in the Codex process. The
> supervisor decides what goes into the profile from the session's recorded permission choice (Guarded) and never reads
> the saved command. So a Guarded Codex session saved before 0.47.0-rc.6 gets the automatic reviewer at its next Restart
> or Replace. From then on, Codex's reviewer approves eligible actions that Codex used to ask the user about, while the
> session looks exactly as it did. Sessions saved by 0.47.0-rc.6 are unaffected, since their saved command already
> carries the reviewer.
>
> The stack's rules and docs currently say that a session saved before this change keeps its old flags and that the
> saved command and the profile agree. For these older sessions that is not true, so whichever option you choose, they
> need correcting.
>
> #### Options
>
> - **Accept it and say so (recommended).** Older Guarded Codex sessions behave like every other Guarded session from
>   their next Restart or Replace: the session already says Guarded, and Guarded now means Codex's reviewer approves
>   eligible actions. The work is wording only: the two rules that claim the saved command and the profile agree, the
>   Codex docs page, this plan's Breaking release-note entry and the earlier Guarded reviewer entry (which currently
>   says "Plain Restart and Replace keep the saved commands") would say that sessions saved before 0.47.0-rc.6 gain the
>   automatic reviewer at their next Restart or Replace, and the spec history would record your decision. Cost: users
>   who relied on Codex asking them in an older Guarded session lose that at their next Restart or Replace without being
>   asked, though the release note tells them, and Codex's reviewer can use extra model calls in those sessions.
> - **Keep the old behavior for those sessions.** Leave the reviewer out of the profile for sessions saved before the
>   reviewer existed. Cost: new code and a design choice. Farhelm records nothing that tells these sessions apart, so
>   either every session saved from now on gets a new stored field, with a missing field meaning "saved before this
>   release" (sessions from 0.47.0-rc.6 would count as old, which is harmless since their saved command carries the
>   reviewer), or the rule that the supervisor never reads a saved command gets an exception. Those older sessions would
>   then still show as Guarded while behaving differently from new Guarded sessions.
>
> #### Also found at landing, no decision needed
>
> Whichever option you choose, the next round of this plan should also make these small corrections, which the landing
> review asked for:
>
> - the capture module's rules still say a launch's hook arrives on the command line, while Codex's now arrives through
>   its profile (R-X039V, R-Q9024);
> - the rule for where Codex hooks are captured still reads as if a launch whose Codex cannot be asked where its folder
>   is falls back to the login shell's Codex folder (R-32V9K), which your decision that such a launch fails removed;
> - the Codex profile rule's summary should point to the homes the probe cannot see, such as a container wrapper's,
>   among its exceptions;
> - the blocked-agent instruction rule's summary says the instruction is never stored, but Codex's per-launch profile
>   now carries it for one launch (R-6K6BY);
> - the supervisor module that runs the home probe with its time limit and output cap should declare the Codex profile
>   rule in its spec manifest, so a later change there reaches that rule's reviewers.

The maintainer's answer:

Maintainer answer (2026-12-14): "Accept it and document it."

Decision: option 1 — accept that Guarded Codex sessions saved before 0.47.0-rc.6 gain Codex's automatic reviewer through
the per-session profile at their next Restart or Replace.

- No code change is needed for this.
- Update the two spec rules that claim saved commands and the profile agree, record this maintainer decision in
  `spec-lore/HISTORY.md`, update the Codex docs page, and update both changelog fragments (this plan's Breaking entry
  and the earlier Guarded automatic-reviewer entry) to state that Guarded Codex sessions saved before 0.47.0-rc.6 gain
  the automatic reviewer on their next Restart or Replace.
- Also apply the five small non-decision spec and manifest corrections noted under "Also found at landing, no decision
  needed" above.
