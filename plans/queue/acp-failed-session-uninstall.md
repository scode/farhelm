# Let stopped failed Antigravity (ACP) sessions clear Uninstall and declare hosts-provisioning on farhelm-proto

## Checkout and resume protocol

This goal runs inside the checkout the executing session runs in, verified as a checkout of `scode/farhelm` on GitHub
(nearest Git worktree or jj workspace containing the working directory; a `.git` file counts; compare remotes by host,
owner, and repo ignoring a trailing `.git`; root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Never try an
enclosing checkout. If the nearest checkout is not `scode/farhelm`, stop before creating or writing anything (including
the working log) and report that the goal must be started from a Farhelm checkout. Every repository file path below is
relative to the checkout root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md` steps 1–12. Right after winning the claim, resolve the plan's
working log path as `log.md` in the directory printed by `cargo xtask records path plan/acp-failed-session-uninstall`
(`plans/.agents/outside-files.md`), and invoke the `agent-resumeable` skill with that absolute path. If `log.md` already
exists or open `plan/acp-failed-session-uninstall/*` PRs exist, read the entire log, `notes/`, open PRs, and any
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
at `farhelm-plan-acp-failed-session-uninstall-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files"), never inside the `plan/acp-failed-session-uninstall` record directory.
Watch the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, your scratch
directory, and any other filesystem used for worktrees or build outputs, at a 60-second interval with default alert
thresholds. Verify the delivery mechanism on throwaway status files in scratch space (`--interval 5`,
`--synthetic-alert`, killed `pid`, `--stall-after 2`) before arming the real observer and sampler (Claude Code Monitor,
Codex `skillette-codex-wake-on-exit`, or plain background fallback per `scode-build-goal`). Run `watchdog check` before
new workload launches and at natural boundaries, act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles in
the working log, and stop your owned monitors when closing.

## Goal and acceptance criteria

This merged plan covers two closely related `TODO.md` entries from the 2026-12-10 spec review:

1. **Let a stopped, failed Antigravity (ACP) session stop blocking Uninstall.** Report authoritative agent exit on
   `farhelm_proto::SessionStatus::Error` (`agent_ended: bool`) so a stopped or exited failed directly integrated agent
   keeps showing `Error` with its cause while clearing Uninstall, stopping row Delete from asking when tabless, letting
   `farhelm agent delete` succeed without `--stop-if-running`, stopping bulk Restart/Replace from skipping it, and
   fixing the stale Replace `"once stopped"` wording everywhere it appears.
2. **Declare the parts `farhelm-proto` now decides.** Add `"hosts-provisioning"` to `implements` in
   `crates/farhelm-proto/CONTRACT.md` so future edits to `SessionInfo::agent_known_ended` route `R-SJSYW` automatically.

Acceptance criteria:

- **Wire representation and protocol gate:** `farhelm_proto::SessionStatus::Error` carries
  `#[serde(default, skip_serializing_if = "std::ops::Not::not")] agent_ended: bool` (so older `helm.db` `session_cache`
  rows without the field decode conservatively as `false`, and grid-session `Error` wire JSON is unchanged). Check at
  execution time whether `PROTOCOL_VERSION = 104` has shipped in any release tag; join 104 only if unshipped per
  `R-62WE3`, otherwise bump `PROTOCOL_VERSION` (with no cross-protocol-version shims per `R-5V0X2`).
- **Separate displayed-row guard selection from incoming `FailedRun` verification:**
  - Keep `failed_run` unconditionally populated on `SessionStatus::Error` whenever an adopted run identity exists, even
    when `agent_ended == true`.
  - `SessionInfo::agent_known_ended()` returns `*agent_ended` for `StreamKind::DirectAgent` in `Error` (and `true` for
    `StreamKind::Grid`, keeping grid behavior unchanged).
  - `SessionInfo::failed_run_guard()` returns `None` when `agent_ended == true`, so new Stop/Delete/Replace actions use
    ended-agent guards (`refuse_if_agent_running: true` / `NothingAlive` / `AgentEnded`) and connected environment
    session Delete omits `failed_run` (matching `Exited`, `Interrupted`, and terminal `Error` rows).
  - Add a separate raw accessor (e.g., `SessionInfo::failed_run()`) returning the raw `failed_run` on a direct `Error`
    ignoring `agent_ended`, and use it in `DeleteGuard::failed_run_refusal` and supervisor `check_failed_run` so an
    in-flight Stop/Delete/Replace sent while a failed direct agent was running still succeeds if that exact run exits
    before handling (never spuriously refusing or stranding two sessions on Replace).
- **Single authoritative liveness predicate in the supervisor and `SessionsChanged` emission:**
  - Move `direct_agent_running` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs`) onto
    `DirectStatus::agent_running(&self) -> Option<bool>` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs` so
    `DirectStatus::session_status()`, `service/core`, `service/handlers`, and all three `SessionStatus::Error` sites in
    `crates/farhelm-supervisor/src/service/status.rs` share one predicate.
  - Set `agent_ended: true` on a direct-agent `Error` only on authoritative exit evidence
    (`agent_running() == Some(false)`) or a durable retained launch error with no started host (never for
    suppressed/unowned runtimes, unreadable hosts, or permanent host refusals per `R-1PMHJ`/`R-BQ832`). Leave
    `agent_ended: false` on grid `Error` rows.
  - Include `status.agent_running()` in `watch_direct_status`'s `listed_status()` tuple so `agent_ended` transitions
    under durable `LastOutcome::Error` emit `SessionsChanged` (`R-MQYER`).
- **Remove dead synthetic `FailedRun` workarounds:** Once `agent_ended: true` covers host-less and host-gone ended
  direct errors, remove the now-unreachable synthetic failure-digest workarounds introduced when ended direct errors
  could not use ended-agent guards (`retained_failure` / `failed_attempt` / `RunCells::retained_failure`,
  `ended_direct_attempt`, and `require_ended = entry_terminal_missing` in `DeleteGuard::FailedRun`).
- **Helm Uninstall, stale Replace wording, and GUI wording:**
  - Delete the `failed_note` / `failed_but_maybe_running` branch in `require_no_running_sessions`
    (`crates/farhelm-helm/src/provisioning/service.rs`) and test both `agent_ended: false` (still refused) and
    `agent_ended: true` (allowed).
  - Fix the stale Replace `"once stopped"` wording in all three places:
    `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-K8PV2`), `crates/farhelm-helm/src/provisioning/service.rs`,
    and `crates/farhelm-proto/src/lib.rs`.
  - Update GUI Delete, Replace, and bulk Delete wording
    (`crates/gui/farhelm-gui/src/session_list/{delete,replace,bulk}.rs` — including header Delete, tabless plain
    Replace, and bulk rows per `R-T55JR`) by reusing `stop::shows_agent_ended` so ended failed direct agents say they
    failed and ended rather than claiming they may still be running, while preserving `restart.rs`'s
    `"the {program} failed — "` vs `"never started"` distinction (`R-1DHJ0`).
- **Manifest, specs, docs, changelog, and TODO:**
  - Add `"hosts-provisioning"` ONLY to `implements` in `crates/farhelm-proto/CONTRACT.md` (leave unrelated spec warnings
    untouched).
  - Update `R-9BG71` (`CONTRACT/destructive-consent.md`, recording approval in `spec-lore/HISTORY.md`), `R-2PHC8`
    (`CONTRACT/sessions-lifecycle.md`), `R-399SH` (`crates/farhelm-proto/CONTRACT.md`), `R-B2QVC`
    (`crates/farhelm-helm/src/sessions/CONTRACT.md`), `R-K8PV2` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`),
    `R-JGQCF` (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`), `R-N0Z5E`
    (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), add the `agent_ended` rule in
    `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, and update `R-5939G` and `R-P529B`
    (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`).
  - Update `website/src/content/docs/docs/using/manage-hosts.mdx` and
    `website/src/content/docs/docs/using/stop-restart-resume.mdx`.
  - Amend the unreleased `releasing/changelog.d/antigravity-acp.md` fragment (per `AGENTS.md`, "Changelog fragments":
    follow-up to unreleased work edits its existing fragment instead of adding a second one).
  - Remove **both** covered `TODO.md` entries ("Let a stopped, failed Antigravity (ACP) session stop blocking
    Uninstall." and "Declare the parts `farhelm-proto` now decides.").

## Decisions already made

- **Approach (maintainer, Round 1):** Option A — report authoritative agent exit on `SessionStatus::Error`
  (`agent_ended: bool`) so Stop clears failed Antigravity (ACP) sessions for Uninstall and Delete/Replace/bulk actions
  treat ended failed sessions as ended.
- **Merged scope (maintainer, Round 1):** Merge `pfu-4` ("Declare the parts `farhelm-proto` now decides.") into this
  plan, adding `"hosts-provisioning"` only to `crates/farhelm-proto/CONTRACT.md`'s `implements` (leaving other spec
  warnings untouched).
- **Approved product rules (maintainer, Round 1):** `R-9BG71` (`CONTRACT/destructive-consent.md`) and `R-2PHC8`
  (`CONTRACT/sessions-lifecycle.md`) — exact approved wording is recorded in `## Spec compliance` below. `R-SJSYW`
  (`CONTRACT/hosts-provisioning.md`) stays unchanged.
- **Review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter.
- **Release note:** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request and maintainer answers:** Report exit of failed directly integrated agents on `SessionStatus::Error`
  and declare `hosts-provisioning` on `farhelm-proto` (`TODO.md`, "Let a stopped, failed Antigravity (ACP) session stop
  blocking Uninstall." and "Declare the parts `farhelm-proto` now decides."; Round 1 answers).
- **Binding repository constraints:** `R-SJSYW`, `R-D9RM5`, `R-8TA7N`, `R-3ZEX9`, `R-D5CQS`, `R-W9YGA`, `R-9JSRZ`,
  `R-W8GJX`, `R-QKWRB`, `R-BHMV9`, `R-62WE3`, `R-GHG95`, `R-AF6SM`, `R-KMQPJ`, `R-MA1F7`, `R-5MTN3`, `R-M429Y`,
  `R-5V0X2`, `R-MSEN9`, `R-T55JR`, `R-SBZ3E`, `R-A4QZ1`, `R-CR7XB`, `R-KZ5JW`, `R-BTHWQ`, `R-MVW5B`, `R-FMMJV`,
  `R-X4PSX`, `R-G7ACS`, `R-ZAA63`, `R-CGF1W`, `R-T5Y4Q`, `R-KDK57`, `R-NE49M`, `R-313KE`, `R-5Y41Z`, `R-D683N`,
  `R-YJHT6`, `R-WEFWM`, `R-1K60C`, `R-C5WEG`, `R-XSZ2K`, `R-1QASV`, `R-2RM4X`, `R-PQZDH`, `R-3V5KZ`, `R-CH7N8`,
  `R-4B1FS`, `R-HEN3Y`, `R-T6SEX`, `R-0BYNZ`, `R-PFCSP`, `R-PR742`, `R-F0H4X`, `R-X79PX`, `R-WK3VG`, `R-48XTJ`,
  `R-STXSN`, `R-F64VS`, `R-4DGJ9`, `R-S6GA7`, `R-CWTPV`, `R-0GZCQ`, `R-KJ5VF`, `R-NDD3T`, `R-ZKTPS`, `R-158VX`,
  `R-94YRK`, `R-B6ZV0`, `R-Y0HXW`, `R-9H18Q`, `R-K3WPG`, `R-PAD9D`, `R-W1MDY`, `R-GDF5Z`, `R-6EZDQ`, `R-91B8Y`,
  `R-A2RY0`, `R-TMNM3`, `R-MQYER`, `R-1PMHJ`, `R-KMFRF`, `R-BQ832`, `R-BYFGV`, `R-NNGTQ`, `R-6EKEX`, `R-1P2ZG`,
  `R-EY962`, `R-NMG3V`, `R-KS6WW`, `R-AE47K`, `R-HADPJ`, `R-A2BX8`, `R-0HQSX`, `R-0STE1`, `R-PWN9D`, `R-GG433`,
  `R-3VXG8`, `R-1DHJ0`, `R-CYFE7`, `R-DT3YT`, `R-2ZREY`, `R-DRQ71`, `R-BW9DK`, `R-DAVT7`, `R-45WFZ`, `R-CA47T`,
  `R-397JH`.
- **Planner-proposed implementation choices:**
  - **Single cohesive PR:** Adding `agent_ended` to the struct variant `SessionStatus::Error` touches every workspace
    crate to compile anyway, and splitting proto/supervisor from helm/GUI/specs creates an incoherent intermediate state
    where Uninstall refusals and Delete/Replace prompts disagree with the active guards. Ship code, tests, specs, docs,
    changelog fragment amendment, and both `TODO.md` removals in one PR.
  - **Unify `direct_agent_running` onto `DirectStatus::agent_running(&self)`** instead of duplicating exit checks across
    `runtime.rs`, `direct_agents.rs`, and the three construction sites in `status.rs`.
  - **Reuse `stop::shows_agent_ended`** in `delete.rs`, `replace.rs`, and `bulk.rs` while keeping `restart.rs`'s
    direct-agent-error check separate so `restart.rs` still distinguishes `"the {program} failed — "` from
    `"never started"`.

### Stack outline (1 PR)

**PR 01 (`plan/acp-failed-session-uninstall/01-report-ended-direct-error`) — Report ended direct-agent errors on
`SessionStatus::Error` and declare `hosts-provisioning` on `farhelm-proto`**

1. **`crates/farhelm-proto`:**
   - Check `git tag` / shipped releases for `PROTOCOL_VERSION = 104`; join 104 if unshipped (`R-62WE3`), otherwise bump
     `PROTOCOL_VERSION` (+1).
   - Add `#[serde(default, skip_serializing_if = "std::ops::Not::not")] agent_ended: bool` to `SessionStatus::Error` in
     `crates/farhelm-proto/src/lib.rs`.
   - Update `SessionInfo::agent_known_ended()` to return `*agent_ended` for `StreamKind::DirectAgent` in `Error` (and
     fix its doc comment removing the stale Replace `"once stopped"` wording).
   - Update `SessionInfo::failed_run_guard()` to return `None` when `agent_ended == true`, add raw
     `SessionInfo::failed_run()` (ignoring `agent_ended`), and update `DeleteGuard::failed_run_refusal` to use
     `failed_run()`.
   - Add unit tests pinning serde omission when `false`, presence when `true`, default `false` on older cached JSON,
     `agent_known_ended()`, `failed_run_guard() == None` with `failed_run() == Some(r1)` when `agent_ended: true`, and
     `DeleteGuard::failed_run_refusal` accepting `r1` after exit while refusing `r2`.
   - Edit `crates/farhelm-proto/CONTRACT.md`: append `"hosts-provisioning"` to `implements` and update `R-399SH`.
2. **`crates/farhelm-supervisor`:**
   - Move `direct_agent_running` onto `DirectStatus::agent_running(&self) -> Option<bool>` in
     `crates/farhelm-supervisor/src/direct_agent/runtime.rs`; use `self.agent_running() == Some(false)` in
     `DirectStatus::session_status()`, and delegate/update `service::core::direct_agents` callers.
   - Use one helper in `crates/farhelm-supervisor/src/service/status.rs` across all three `SessionStatus::Error` sites
     (active runtime, durable error, and cached `launch_error` fallback): for `StreamKind::DirectAgent`, `true` on
     `agent_running() == Some(false)` or a durable launch error retained with no started host (never for
     unowned/suppressed runtimes or permanent host refusals); `false` for `StreamKind::Grid`.
   - Include `status.agent_running()` in `direct_agents::listed_status()` so `watch_direct_status` emits
     `SessionsChanged` when `agent_ended` changes under durable `LastOutcome::Error` (`R-MQYER`).
   - Update `check_failed_run` to check raw `SessionInfo::failed_run()` instead of `failed_run_guard()` so an in-flight
     Stop/Delete/Replace still matches the same run after exit.
   - Remove the now-dead synthetic `FailedRun` workarounds (`retained_failure`, `failed_attempt`,
     `RunCells::retained_failure`, `ended_direct_attempt`, and `require_ended = entry_terminal_missing` in
     `DeleteGuard::FailedRun`) and update affected supervisor tests (including proving the live-to-exited in-flight
     `failed_run` acceptance and `SessionsChanged` emission).
   - Update `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-N0Z5E`),
     `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-JGQCF`), and add the `agent_ended` rule to
     `crates/farhelm-supervisor/src/service/status/CONTRACT.md`.
3. **`crates/farhelm-helm`:**
   - In `crates/farhelm-helm/src/provisioning/service.rs`, delete the `failed_note` / `failed_but_maybe_running` branch
     in `require_no_running_sessions`, fix its doc comment (removing the stale Replace `"once stopped"` wording), and
     add tests covering `Error { agent_ended: false }` (refused) and `Error { agent_ended: true }` (allowed).
   - Update `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-K8PV2`) and
     `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-B2QVC`).
   - Update any affected helm tests (including `agent_requests` and `sessions` Replace / connected environment Delete
     tests for ended direct errors).
4. **`crates/gui/farhelm-gui`:**
   - Update Delete, Replace, and bulk Delete wording in
     `crates/gui/farhelm-gui/src/session_list/{delete,replace,bulk}.rs` (reusing `stop::shows_agent_ended` so ended
     failed direct agents say they failed and ended rather than claiming they may still be running, including header
     Delete, tabless plain Replace, and bulk rows) while keeping `restart.rs`'s `"the {program} failed — "` wording
     intact (`R-1DHJ0`).
   - Update `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-5939G`, `R-P529B`) and GUI session-list tests
     (including bulk prompt rewording when `agent_ended` changes).
5. **Product specs, docs, changelog, and `TODO.md`:**
   - Update `CONTRACT/destructive-consent.md` (`R-9BG71`, recording maintainer approval in `spec-lore/HISTORY.md`) and
     `CONTRACT/sessions-lifecycle.md` (`R-2PHC8`) with the exact approved wording below.
   - Update `website/src/content/docs/docs/using/manage-hosts.mdx` and
     `website/src/content/docs/docs/using/stop-restart-resume.mdx`.
   - Amend unreleased `releasing/changelog.d/antigravity-acp.md` so it no longer describes stopped failed ACP sessions
     as blocking Uninstall.
   - Remove both covered entries from `TODO.md`.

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
  skill. Bookmark format: `plan/acp-failed-session-uninstall/<nn>-<short-name>`.
- Keep PRs as drafts; never mark ready and never merge. Restructure commits instead of stacking fixups on top. Never
  edit files under `plans/`.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"), `.agents/validation.md`,
  `.agents/test-evidence.md`, and `.agents/test-authoring.md`. Run `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` for Rust test changes, `python3 releasing/check-changelog.py format`, and the
  website build (`cd website && bun install --frozen-lockfile && bun run build`) for the docs updates.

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

The goal is achieved when the PR exists as a draft PR on GitHub, has passed its Opus 5.5 high review gate and required
spec-compliance reviews, covers all acceptance criteria and both `TODO.md` removals, and satisfies the latest
`## Decisions` entry (if any). Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step
11), not part of this goal.

## Spec compliance

Reviewed at planning across 3 shards plus `--part hosts-provisioning` and `--part destructive-consent` (and separately
for `crates/farhelm-proto/CONTRACT.md`).

### Must honor

- `R-SJSYW`, `R-D9RM5`, `R-8TA7N`, `R-KFY6N`, `R-V0PFN`, `R-39HEM` (`CONTRACT/hosts-provisioning.md`), `R-3ZEX9`
  (`crates/farhelm-helm/src/provisioning/CONTRACT.md`), `R-D5CQS`, `R-W9YGA`, `R-9JSRZ`
  (`crates/farhelm-helm/src/provisioning/INTERNALS.md`): Uninstall refuses any unended session (including still-running
  or unreadable failed direct agents) and open tabs, re-checks at confirmation, and still stops lingering `agent-host`
  processes via `stop-terminal-hosts`.
- `R-W8GJX`, `R-QKWRB` (`crates/agent-host/CONTRACT.md`), `R-AE47K`, `R-HADPJ`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-A2BX8` (`SHARED/running-sessions.md`): `agent-host`
  contract and checkpoints stay unchanged.
- `R-BHMV9`, `R-62WE3`, `R-GHG95`, `R-AF6SM`, `R-KMQPJ`, `R-5MTN3`, `R-M429Y` (`crates/farhelm-proto/CONTRACT.md`),
  `R-MA1F7` (`crates/farhelm-proto/INTERNALS.md`), `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-Q1FGJ`, `R-52R0D`, `R-FT86W`,
  `R-G8EEG`, `R-HZP4G` (`CONTRACT/durability-and-upgrades.md`): `agent_ended` lives once on `SessionStatus::Error`,
  defaults to `false` for cached rows, joins unshipped 104 or bumps `PROTOCOL_VERSION` with no cross-version shims, and
  marked Replace verifies its guard before creation and enforces it at deletion.
- `R-MSEN9`, `R-T55JR`, `R-SBZ3E`, `R-A4QZ1`, `R-CR7XB`, `R-KZ5JW`, `R-BTHWQ`, `R-MVW5B`, `R-FMMJV`, `R-X4PSX`,
  `R-G7ACS` (`CONTRACT/destructive-consent.md`), `R-ZAA63` (`crates/farhelm-helm/src/environment/CONTRACT.md`),
  `R-CGF1W`, `R-T5Y4Q`, `R-KDK57`, `R-NE49M`, `R-313KE`, `R-5Y41Z`, `R-D683N`: Freeze guards from displayed row, word
  prompts truthfully (including tabless plain Replace and bulk Delete rows), reword open bulk questions when
  `agent_ended` changes, and never skip environment Deletes.
- `R-YJHT6`, `R-WEFWM`, `R-1K60C`, `R-C5WEG`, `R-XSZ2K` (`CONTRACT/agent-cli-core.md`), `R-1QASV`, `R-2RM4X`, `R-PQZDH`
  (`crates/farhelm/src/agent/CONTRACT.md`): `farhelm agent delete` without `--stop-if-running` allows ended direct
  errors with no tabs and refuses live/unreadable ones.
- `R-3V5KZ`, `R-CH7N8`, `R-4B1FS`, `R-HEN3Y`, `R-T6SEX`, `R-0BYNZ`, `R-PFCSP` (`CONTRACT/session-list.md`), `R-PR742`,
  `R-F0H4X`, `R-X79PX` (`crates/farhelm-helm/src/session_list/CONTRACT.md`), `R-WK3VG`
  (`crates/farhelm-helm/src/store/CONTRACT.md`): `Error` remains ended under `has_ended()`; older cached rows decode
  `agent_ended: false`; `Unknown` retains prior status.
- `R-48XTJ`, `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-S6GA7`, `R-CWTPV` (`INTERNALS.md`), `R-0GZCQ`, `R-KJ5VF`
  (`CONTRACT/global.md`): Decide via `AgentKind::stream_kind()`, never by naming a specific harness.
- `R-NDD3T`, `R-ZKTPS`, `R-158VX`, `R-94YRK`, `R-B6ZV0`, `R-Y0HXW`, `R-9H18Q`, `R-K3WPG`, `R-PAD9D`, `R-W1MDY`,
  `R-GDF5Z`, `R-6EZDQ`, `R-91B8Y`, `R-A2RY0`, `R-TMNM3`: Keep failed direct agents in `Error` after exit; preserve full
  process-tree/scope cleanup and truthful prompts.
- `R-MQYER` (`crates/farhelm-supervisor/src/service/CONTRACT.md`), `R-1PMHJ`, `R-KMFRF`, `R-BQ832`, `R-BYFGV`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-NNGTQ`, `R-6EKEX`, `R-1P2ZG`, `R-EY962`, `R-NMG3V`,
  `R-KS6WW`, `R-BDDCN`: Emit `SessionsChanged` when `agent_ended` changes; keep unreadable/permanently refused hosts
  conservative (`agent_ended: false`); keep `terminal_missing` false while an exited direct agent's host retains its
  transcript.
- `R-0HQSX`, `R-0STE1`, `R-PWN9D`, `R-GG433`, `R-3VXG8`, `R-1DHJ0` (`CONTRACT/session-view.md`), `R-CYFE7`, `R-DT3YT`,
  `R-2ZREY`, `R-DRQ71`, `R-BW9DK`, `R-DAVT7`, `R-45WFZ`, `R-CA47T`, `R-397JH`, `R-MG4R6`, `R-6A50T`, `R-59V36`,
  `R-EH422`, `R-6XCCZ`.

### Must change

#### Maintainer-approved product rule changes (approved in Round 1)

1. **`R-9BG71`** (`CONTRACT/destructive-consent.md`, PR 01):
   - **Current summary:** "Destructive requests carry the shown state as a precondition. The supervisor refuses when the
     session has more alive than that. Delete and Replace (including Replace with) showing no tabs require verified
     absence of tabs before teardown. For a directly integrated agent showing Error, Stop, session Delete and Replace
     (including Replace with) require proof of the same run before teardown. Both checks apply in bulk and with
     confirmations skipped. See detail for all-tab warnings, the Restart exception and tab Close's exemption."
   - **Current detail (paragraph 4):** "A directly integrated agent showing Error can still be running. Stop, session
     Delete and Replace (including Replace with) may stop that displayed run only, including in a batch or when
     confirmation is skipped. If the run has changed or cannot be identified, refuse before teardown."
   - **Approved new summary:** "Destructive requests carry the shown state as a precondition. The supervisor refuses
     when the session has more alive than that. Delete and Replace (including Replace with) showing no tabs require
     verified absence of tabs before teardown. For a directly integrated agent showing Error whose agent is not shown as
     ended, Stop, session Delete and Replace (including Replace with) require proof of the same run before teardown.
     Both checks apply in bulk and with confirmations skipped. See detail for all-tab warnings, the Restart exception
     and tab Close's exemption."
   - **Approved new detail (paragraph 4):** "A directly integrated agent showing Error can still be running unless its
     listing reports that its agent has ended. While the agent is not shown as ended, Stop, session Delete and Replace
     (including Replace with) may stop that displayed run only, including in a batch or when confirmation is skipped; if
     the run has changed or cannot be identified, refuse before teardown (the same run having since ended still
     matches). Once the listing shows the agent has ended, Stop, Delete and Replace follow the ordinary ended-agent
     consent rules."
2. **`R-2PHC8`** (`CONTRACT/sessions-lifecycle.md`, PR 01):
   - **Current detail (Known gap):** "Known gap: when the source is a directly integrated agent showing Error and its
     failed run has already changed before create starts, single Replace refuses up front before creating anything.
     Other preconditions — such as an unseen shell tab opened while the launcher was open, or a source that changes
     during creation — are still checked only when removing the source after the new session exists, leaving both
     sessions running with Replace's both-sessions-exist error."
   - **Approved new detail (Known gap):** "Known gap: when the source is a directly integrated agent showing Error whose
     agent has not ended and its failed run has already changed before create starts, single Replace refuses up front
     before creating anything. Other preconditions — such as an ended Error row restarted before create, an unseen shell
     tab opened while the launcher was open, or a source that changes during creation — are still checked only when
     removing the source after the new session exists, leaving both sessions running with Replace's both-sessions-exist
     error."

#### Module contract and manifest updates (`fix in this work`, PR 01)

- **Manifest (`crates/farhelm-proto/CONTRACT.md`):** Append `"hosts-provisioning"` to `implements`.
- **`R-399SH`** (`crates/farhelm-proto/CONTRACT.md`): Document `SessionStatus::Error.agent_ended` (default `false`,
  omitted when `false`), guard selection (`failed_run` when `agent_ended: false`, ended-agent check omitting
  `failed_run` when `agent_ended: true`), keeping `failed_run` populated when `agent_ended: true` so incoming
  `failed_run` verification still matches after exit, and the hello protocol gate.
- **`R-B2QVC`** (`crates/farhelm-helm/src/sessions/CONTRACT.md`): Qualify Stop's `failed_run` to direct `Error` rows
  whose listing does not show `agent_ended: true`, with ended direct `Error` rows sending
  `refuse_if_agent_running: true` and omitting `failed_run`.
- **`R-K8PV2`** (`crates/farhelm-helm/src/provisioning/CONTRACT.md`): Remove the post-Stop Uninstall refusal, accepted
  gap, Delete remedy, and stale Replace `"once stopped"` wording; state a direct agent's `Error` counts as unended only
  while `agent_ended` is false/absent.
- **`R-JGQCF`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`): Include an ended direct-agent `Error` in
  the ended-agent guard, scope `failed_run` to direct-agent `Error` not proved ended (with an in-flight `failed_run`
  still matching after exit), and remove the obsolete host-less `FailedRun` paragraph.
- **`R-N0Z5E`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): State that `Error` sets `agent_ended` only
  on authoritative exit evidence (`Link::Gone` or witnessed exit without permanent host refusal, `R-1PMHJ`).
- **New rule** (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`): State that on a direct agent's `Error`,
  `agent_ended` is true only on authoritative exit evidence (`agent_running() == Some(false)`) or a durable retained
  launch error with no started host, across protocol errors, durable launch errors, and cached launch-error fallbacks;
  false while running, unreadable/permanently refused, or unowned without a retained failure; and false/omitted on grid
  `Error` rows.
- **`R-5939G`** & **`R-P529B`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): Include ended direct-agent
  `Error` rows in ended-agent guards, scope `failed_run` (including `?delete_environment_session=true`) to direct
  `Error` rows whose agent is not confirmed ended, and require a fresh bulk answer when `agent_ended` changes.

### Planning checklist of concerns

- **R-3BX7G (supervisor wire):** Yes — adds `agent_ended: bool`
  (`#[serde(default, skip_serializing_if = "std::ops::Not::not")]`) to `SessionStatus::Error` in
  `crates/farhelm-proto/src/lib.rs`, joining unshipped protocol 104 or bumping `PROTOCOL_VERSION` (+1). Opened
  `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`,
  `crates/farhelm-helm/src/sessions/CONTRACT.md`.
- **R-6D400 (terminal and agent host wire):** No — agent-host and terminal-host wire protocols and checkpoints are
  unchanged.
- **R-RDJKN (release site and web):** No.
- **R-ZM4W8 (persisted state):** Yes — `SessionInfo` is persisted in `helm.db`'s `session_cache.info_json`;
  `#[serde(default)]` decodes pre-existing rows conservatively as `agent_ended: false`. Opened
  `crates/farhelm-helm/src/store/CONTRACT.md` (`R-WK3VG`).
- **R-QMPWJ (running sessions):** No — running hosts and checkpoints are untouched.
- **R-C5698 (installer and updater layout):** No.
- **Path-independent concerns:** Wire/cached format & field meaning (yes, `SessionStatus::Error.agent_ended`,
  `agent_known_ended()`, `failed_run_guard()`; opened `farhelm-proto/CONTRACT.md` and `helm/store/CONTRACT.md`); restart
  survival (yes, `helm.db` `session_cache` preserves `agent_ended` across helm restarts); installer/updater/release site
  (no); agent CLI surface (yes — behavioral only, `farhelm agent delete` without `--stop-if-running` now accepts ended
  failed direct agents; opened `CONTRACT/agent-cli-core.md` and `CONTRACT/agent-cli-approvals.md`);
  outbound/credentials/trust/destructive (yes — destructive consent and Uninstall relaxed for ended failed direct
  agents; opened `CONTRACT/destructive-consent.md`, `CONTRACT/hosts-provisioning.md`,
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`); per-harness/per-provider branching outside map (no — uses
  `AgentKind::stream_kind()`).

Execution MUST run the spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) on PR 01 (because it edits
spec files) and on the full stack before delivery. Any rule change not listed above, if it needs the maintainer, is a
block.

## Release note

No release note needed.
