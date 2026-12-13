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
- **Release note:** `No release note needed.`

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

No release note needed.
