# Hosts panel details, delete context, and setup errors

Improve everyday host troubleshooting, deletion safety, and provisioning error clarity in the Hosts panel and helm
provisioning service across six open findings from the `user-experience-tweaks` effort: opening a target host's own
details from sidebar attention, naming known sessions in Suspend/Delete confirmations, adding Copy to host refusal
dialogs and failed provisioning runs, deduplicating and clarifying failed setup/update messages, giving action-specific
refusals for a Mac with the Farhelm desktop app installed, and distinguishing disconnected or blocked uninstall refusals
with working remedies and Remove guidance.

Depends on `host-ssh-error-clarity.md` landing on `main` first (`(after host-ssh-error-clarity.md)`).

## Checkout

This goal runs in the checkout the executing session starts in, which must be a checkout of `scode/farhelm`. The
checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts as
well as a `.git` directory or `.jj` directory). That is the innermost checkout; never fall back to an enclosing checkout
if the nearest one fails.

Before doing anything else, verify that at least one remote of that nearest checkout points at `scode/farhelm`,
comparing host, owner, and repository name (SSH and HTTPS URLs match, with or without `.git`). If it does not, stop
before the resume protocol, write nothing (including the working log), and report that this goal must start from a
checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/hosts-panel-provisioning` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"): `log.md` in the directory that command prints is the working log (never beside the
checkout), and `notes/` beside it holds artifacts for later claimers.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path. If `log.md` already exists or open
`plan/hosts-panel-provisioning/*` PRs exist on GitHub, read the entire working log, the open PRs, and any `## Decisions`
entries on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative for what was pushed), and
resume from where the previous session left off per `plans/.agents/executing.md`, "Executing one plan", step 7. If
neither `log.md` nor open plan PRs exist, this is a fresh start. Push records before every GitHub-mutating step per
`plans/.agents/outside-files.md`, "When records are pushed", and `plans/.agents/executing.md`, "Executing one plan",
step 9.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the user's instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed and worth considering when independent work can finish sooner without
  costing quality, at your judgment. Concurrent writers that might conflict may run in separate Git worktrees or jj
  workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with
  explicit model and effort where supported, and use `$scode-harness-shellout` when a demanded model is not available as
  a native sub-agent type.
- The per-PR review gate keeps the exact model, effort, and charter demanded under `## Review gate` below (`opus` at
  `high` effort), and any scope reassessment runs at your own model and effort.
- Every sub-agent required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the step 11 whole-stack spec-compliance review, and the step 11 holistic user-facing text
  review on `gemini-4-neon` at `high` effort via Antigravity) is exempt from any delegation restriction and is never
  routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` resource watchdog immediately after the resume protocol and before any delegation, and keep
it running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-hosts-panel-provisioning-watchdog.json` in the parent directory of
  the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the outermost
  `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take its parent
  directory) — never inside the `plan/hosts-panel-provisioning` record directory (`plans/.agents/outside-files.md`,
  "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the executing checkout root, the user's home
  directory, the system temporary directory, the directory holding the watchdog status file, your session's scratch
  directory (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created on another filesystem
  (restart the sampler with it added; a removed path is measured at its nearest existing parent). Sample every 60
  seconds using the script's default alert levels (a filesystem under 5 GiB free, or under a quarter of its size for
  filesystems smaller than 20 GiB, or under 10% free while also under 20 GiB; memory, including any cgroup limit, under
  10% available while also under 4 GiB).
- **Verification:** Once per session before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5`: confirm a `--synthetic-alert` sampler delivers `ALERT`, killing a
  sampler via the `pid` in its status file reports an exit, and a `--stall-after 2` sampler watched by an observer armed
  first delivers `STALE` within two sample intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep them in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then
  `watchdog sample --status <file> --path <dir>...` as two separate `skillette-codex-wake-on-exit` runs (load
  `skillette` and follow that entry), then run `watchdog check --status <file>`. On exit 10, acknowledge and arm a fresh
  observer; after `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`,
  arm a new sampler, and run `watchdog check --status <file>`. Stop your own runs only through their handles.
  (`codex exec` uses the fallback below.)
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop launching
  new sub-agents, remove run-owned worktrees and build caches, wait for or stop the sub-agent most likely responsible,
  and resume launches only once `check` passes again. On `STALE`, `ERROR`, a monitor exit, or an unreadable source,
  pause launches until monitoring is restored and `check` passes (stopping any hung sampler first so two never write the
  same status file). Log unrecoverable shortages or repeated monitor failures as blockers. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither mechanism or verification fails, record that in `log.md`, run
  `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries (never
  poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and launches stay paused
  until `deno` is available. Record monitor handles, watched paths, and delivery mechanism in `log.md` and handoff
  notes. If the status file's heartbeat is still fresh when a session starts, stop the earlier session's monitors before
  starting yours and run `check` before the first launch on resume. Stop owned monitors when the run closes
  (`plans/.agents/executing.md`, step 12).

## Goal, requirement sources, and acceptance criteria

### Source 1: User request and settled decisions

Resolve these six verified open findings from `efforts/user-experience-tweaks/`:

1. `attention-details-opens-folded-row.md`: Pressing **Details** (or clicking an attention row outside its action
   button) for a host that needs attention opens Hosts with that row's own details unfolded for that visit — showing its
   evidence, remedy, undelivered credentials, failed tunnels, and any settings button — without toggling the global
   **Details** switch and without unfolding a folded run (including a running Update).
2. `hosts-rows-never-name-their-sessions.md`: Show known session titles (for example, `Known sessions: Fix login`) ONLY
   in environment **Suspend** and **Delete** (**Delete sandbox** / **Delete container**) confirmations, fetched fresh on
   click using an unfiltered per-host session listing (never the sidebar's filtered collection), while leaving Hosts
   Details rows untouched and keeping the existing fixed warnings (Delete warns that every session and file is destroyed
   because the list may be incomplete; Suspend warns that a session is active or couldn't be checked and suspending
   freezes running processes).
3. `host-refusal-text-cannot-be-copied.md`: Add a **Copy** button to the host refusal dialog and in the failed
   provisioning run section in Hosts, copying the displayed error text as shown.
4. `failed-setup-text-doubled-and-coded.md`: Stop duplicating failed setup/update/uninstall step text on both the step
   and the run; replace internal action code names (such as `install-farhelm`) with the human step title shown in the
   row; replace `"rerun provisioning"` with the actual host menu control name (**Re-run** / **Uninstall**); put
   preflight failures on the run only without falsely marking step 1 (`Create directories`) as failed; stop repeating
   use-as-is text on every skipped step; and do not append a generic Re-run instruction when the step error already
   carries a self-contained remedy (such as `AttachSupervisor` failures instructing the user to check Host settings and
   choose Retry, or Sign in).
5. `mac-app-refusal-omits-opening-it.md`: Word the Mac desktop-app refusal per operation (Add, Update, Uninstall)
   instead of one generic sentence; for Add, tell the user that the Farhelm desktop app is installed on that Mac but
   isn't running, and to open it there and try again (without suggesting starting a supervisor by hand).
6. `uninstall-refusals-hide-the-way-out.md`: Distinguish disconnected and blocked uninstall refusals instead of dropping
   errors into one generic `"not connected"` string: tell a stopped-service host (unit not running, unit file present)
   to choose **Update** (or **Re-run** if setup or Update failed) and then **Uninstall**; replace `"restart the helm"`
   on a `Retired` host with **Retry**; preserve SSH/probe/inspect and pre-probe Tailscale/sign-in errors on unreachable
   hosts; give a concrete next step for hand-started or foreign-unit supervisors; and include the unified Remove pointer
   (`REMOVE_INSTEAD`, or the GUI's own equivalent on GUI-only sign-in notes) across these refusals.

### Decisions already made

The maintainer settled the following decisions up front; no executor may reverse them:

- **Known session names ONLY in Delete / Suspend confirmations — keep Hosts Details untouched
  (`filtered-host-session-rename-refresh` = `confirmations-only`):** Do not put a session list in Hosts Details rows at
  all. Show known session titles only in the **Delete sandbox** / **Delete container** and **Suspend** confirmation
  dialogs, fetched fresh on click before confirming via the unfiltered per-host listing (`GET /api/sessions?host=<id>`),
  with a bounded list (up to 5 titles + overflow count/marker) and the existing fixed warnings. Because Hosts Details
  rows stay untouched, do not add open-row session-list caching or sidebar-filter refresh/polling logic in `hosts.rs`,
  do not edit `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, leave `CONTRACT/hosts-ui.md` `R-NBDPZ`'s details
  clause untouched (only finding 3's Copy updates touch `R-NBDPZ`), and leave
  `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-H800G`) and `crates/gui/farhelm-gui/src/hosts/CONTRACT.md`
  completely untouched.
- **Triage scope and principles:** Keep changes focused and unambiguous; drop out-of-scope polish; follow
  `product-council/PRINCIPLES.md` (start from the user, reuse existing patterns, fix causes rather than patching
  symptoms, avoid adding subtle new state).
- **Execution and review mode:** Explicit no-workhorse mode, with Option 1 (`opus` at `high` effort, general review
  charter) as the per-PR review gate unless overridden in `## Decisions`.

### Source 2: Binding repository constraints

- Product and module specs governing this work:
  - `CONTRACT/hosts-ui.md` (`R-QSNZS`, `R-NBDPZ`, `R-7RRYK`, `R-0JGEP`, `R-3YMM2`, `R-R0M7T`, `R-1JGF5`, `R-CM77P`,
    `R-45V35`, `R-E05H7`, `R-JPHQX`, `R-7PNC1`, `R-1AZV3`, `R-6V03Q`, `R-K8ZS0`, `R-Y45SE`, `R-VQBJT`, `R-Q4HRN`)
  - `CONTRACT/hosts-provisioning.md` (`R-ZCG2R`, `R-RZVT2`, `R-X4H7J`, `R-C8FF5`, `R-ADE27`, `R-27MHZ`, `R-KFY6N`,
    `R-SJSYW`, `R-R7GRE`, `R-CTVMY`, `R-QS055`, `R-6WP69`)
  - `CONTRACT/hosts-supported-setup.md` (`R-5SQ6A`, `R-CAMDZ`, `R-6CS4N`, `R-H1T6N`, `R-TXR86`)
  - `CONTRACT/hosts-connection.md` (`R-H3RQE`, `R-XTWEW`, `R-FNM4N`, `R-HG9BC`, `R-9AFPY`, `R-72Z0W`, `R-QPEP8`,
    `R-NEN0F`, `R-K0SBY`, `R-17698`)
  - `CONTRACT/tensorlake-hosts.md` (`R-8ZHNE`, `R-D008V`, `R-0QQ0X`, `R-MQH4Q`, `R-ZSN74`, `R-SQ526`, `R-6ZWQB`,
    `R-RHMWC`, `R-Y79SG`, `R-B2292`)
  - `CONTRACT/environments-containers.md` (`R-0RC7R`, `R-S6JK2`, `R-HKQQ0`)
  - `CONTRACT/environments-sandbox-sessions.md` (`R-9953G`, `R-N0VYH`, `R-0AT2H`)
  - `CONTRACT/destructive-consent.md` (`R-MSEN9`, `R-HXPNJ`, `R-T55JR`, `R-KZ5JW`, `R-C8Q6V`)
  - `CONTRACT/keyboard-focus.md` (`R-4PAGG`, `R-DJG9G`, `R-8E0C9`, `R-V4P1S`, `R-A06TZ`, `R-W4PPP`, `R-JM7S7`,
    `R-K8WN2`, `R-R6TZG`), `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/terminal-links.md` (`R-3FK26`),
    `CONTRACT/global.md` (`R-0GZCQ`, `R-BN9KY`, `R-AXJCJ`, `R-KJ5VF`, `R-CZJE4`)
  - Module specs: `INTERNALS.md` (`R-48XTJ`, `R-R73TB`, `R-F64VS`, `R-SMCM7`), `crates/INTERNALS.md` (`R-C3KTG`),
    `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-7KPFS`, `R-N9C6S`, `R-KB6F9`, `R-KNSJK`),
    `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-CYFE7`, `R-4S1GB`, `R-N8YZF`, `R-RAYAX`, `R-2TZ5M`, `R-BW9DK`,
    `R-DAVT7`, `R-MND9D`, `R-45WFZ`, `R-GYPW2`, `R-TRBNN`, `R-X70QV`, `R-PT006`),
    `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-H800G`, `R-B756T`, `R-KEJ14`, `R-J76YW`),
    `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-4XB1H`, `R-3ZXYP`),
    `crates/gui/farhelm-gui/src/hosts/CONTRACT.md`, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (`R-0J824`,
    `R-H0YYR`), `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-GR876`, `R-7WGKD`, `R-P5MAK`, `R-7AFVB`,
    `R-4G4QQ`, `R-1NQV8`, `R-3ZEX9`, `R-K8PV2`, `R-Y1A56`, `R-G0382`, `R-ESM6M`, `R-C4QBW`, `R-SWJ9D`, `R-HMDVC`,
    `R-8T5AV`, `R-V13MW`, `R-X5NMP`, `R-WP8W5`, `R-G5B1P`, `R-4ABD7`, `R-1QQ4J`),
    `crates/farhelm-helm/src/provisioning/INTERNALS.md` (`R-YWXCQ`), `crates/farhelm-helm/src/tensorlake/CONTRACT.md`
    (`R-38S1R`), `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-QPZ8A`, `R-0NTQR`, `R-6JWHW`),
    `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-DS2K6`, `R-JM7BE`),
    `crates/farhelm-helm/src/ui_channel/CONTRACT.md` (`R-HEVXV`, `R-4J40Y`),
    `crates/farhelm-helm/src/manager/CONTRACT.md` (`R-2K0SM`)
- `AGENTS.md`, "Code rules" (`R-48XTJ`: exhaustive provider dispatch via `HostKind::provider()` / `ProviderUi`, never
  branching on individual providers in shared code).
- `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- `AGENTS.md`, "Tests and validation", `.agents/test-authoring.md`, `.agents/test-evidence.md`, and
  `.agents/validation.md`.
- `plans/.agents/executing.md` and `plans/AGENTS.md` (no mid-run rebase, push fencing, never edit `plans/`, step 11
  whole-stack spec-compliance review and user-facing text review, trivial fixes and GUI golden updates folded into the
  owning PR).
- `website/AGENTS.md`, "Regular changes do not edit docs pages": do NOT edit user-facing docs pages under
  `website/src/content/docs/` or `scripts/docs-shots/`; use `website/docs-notes.d/` only if a non-obvious gotcha would
  otherwise be missed.
- `efforts/AGENTS.md` and `plans/.agents/planning.md`: this is an ordinary code plan — do NOT edit
  `efforts/user-experience-tweaks.md` (`Status:`, direction, decisions, `## Review of ...`, or new TODOs). Keep
  `efforts/user-experience-tweaks/` finding files and `efforts/user-experience-tweaks/INDEX.md` in step as items are
  resolved, and reassess the effort in the delivery report.
- `review_feedback_queue/AGENTS.md`, "Lifecycle": read `review_feedback_queue/AGENTS.md` before editing or deleting
  anything under `review_feedback_queue/`, and keep `review_feedback_queue/INDEX.md` in step in the same PR whenever a
  queued finding is removed or narrowed.

### Acceptance criteria

1. **Reveal target row details (`attention-details-opens-folded-row.md`):**
   - Only the attention list's **Details** button and attention-row press (outside its action button) set per-visit row
     details (`Disclosure.details = true`). The host rail's metered count (`host_rail.rs`, `R-K8ZS0`) and window
     notices' **Open Hosts** button (`session_list.rs`, `R-1AZV3`) keep today's reveal (`details: false`), and clicking
     a closed row's amber warning indicator (`host-warning-open-{id}`) still opens just that warning block.
   - Opening a host from the attention list — including `IdentityMismatch`, `IdentityUnverified`, `Duplicate`,
     `Retired`, `VersionSkew`, `Stopped`, `Suspended` with `resume_failed`, `Deleting { failure: Some(_) }`, and
     `Connected` with `credential_warning` or `tunnel_warning` — discloses that target row's own details (evidence,
     remedies, tunnel/credential diagnostics, environment details, and any **Open Host settings** button) for that visit
     and scrolls the expanded row into view (`R-4XB1H`, `R-3ZXYP`), without changing the global **Details** switch and
     without unfolding any folded running run — including a running **Update**, setup, or uninstall (`folded_wait` still
     shows when the run stays folded, and `revealing_a_failure_keeps_the_setup_folded` continues to pass).
   - Leaving Hosts, resetting the UI session, or a later press that brings a host's row into view (the metered count or
     a closed row's warning indicator) clears the per-visit row disclosure. Toggling the global **Details** switch
     clears its details and connection failure and, as today, keeps an undismissed warning open.
   - Revealing a host with no connection failure still does not expose a later, unrelated connection failure. A later
     undismissed setup or Update warning does show while the row is open (`R-ADE27`). An already dismissed warning still
     shows only under the global **Details** switch (`hosts.rs:1350`).
   - `CONTRACT/hosts-ui.md` (`R-QSNZS`, `R-7RRYK`, `R-0JGEP`) and `CONTRACT/hosts-provisioning.md` (`R-ZCG2R` summary)
     are updated as listed under `## Spec compliance`.
   - `efforts/user-experience-tweaks/attention-details-opens-folded-row.md` and its `INDEX.md` entry are removed in PR
     1.

2. **Name known sessions in Suspend and Delete confirmations (`hosts-rows-never-name-their-sessions.md`):**
   - Known sessions are shown ONLY in the **Suspend** and **Delete** (**Delete sandbox** / **Delete container**)
     confirmation dialogs — fetched fresh on click from an unfiltered per-host listing (`GET /api/sessions?host=<id>`,
     reusing `session_list/environment.rs::read_host_activity`), never from the sidebar's filtered
     `Collections::ordered::<SessionRow>()` (`R-HEVXV`, `R-Y45SE`, `R-Q4HRN`, `R-QPZ8A`). No new helm endpoint or wire
     field is added.
   - **Hosts Details rows stay untouched:** Do NOT render a `Known sessions:` line in Hosts Details rows, do NOT add
     open-row session-list caching or sidebar-filter refresh logic in `hosts.rs`, and do NOT modify
     `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-H800G`),
     or `crates/gui/farhelm-gui/src/hosts/CONTRACT.md`.
   - One shared formatting helper takes a slice of `SessionRow` plus a `truncated: bool` flag and returns
     `Option<HostSentence>`: `Known sessions: <t1>, <t2>…` (each title rendered as `HostText::from_host`, falling back
     to session ID only if empty), capped at 5 titles, followed by `, and N more` when `!truncated` and more than 5
     exist, or `, and more` (without a misleading number) when `truncated` is true. Returns `None` when empty.
   - **Suspend (`hosts/lifecycle.rs`):** Pass the rows and truncation flag from the `read_host_activity` call Suspend
     already makes directly into `ask(...)` (no extra request). Give the Suspend question a keyboard scroll stop
     (`.scroll_stop("Suspend details")`), since known session names can make its text scroll (`R-A06TZ`, `R-W4PPP`).
     Keep Suspend's existing warning that a session is active or couldn't be checked and that suspending freezes running
     processes, and keep focus starting on **Cancel** (`R-0QQ0X`, `R-D008V`).
   - **Delete sandbox / Delete container (`hosts/remove.rs`, `prompt.rs`):** Open the confirmation in the press, as
     today, via `prompt::ask_fallible_rewordable`, with focus on **Cancel** (`R-4PAGG`), the fixed warning, and a line
     saying Farhelm is checking which sessions it knows there. Start the unfiltered per-host
     `GET /api/sessions?host=<id>` read with it, and hold only the Delete answer (`Answer::disabled_while`) until the
     read settles (leaving `confirm_enabled` untouched so a busy host stays disabled either way; if the read cannot
     start, reword immediately to drop the checking line and release the hold). When the read settles, reword the
     question once in place (`Open::reword`) from a frozen value that holds the known-session list, or drop the checking
     line if the read failed or found none, and release the hold on Delete. Later session changes do not alter the list
     (`R-CYFE7`, `R-4S1GB`), and Delete waits for a frame showing the final wording (`R-45WFZ`). Cancel works
     throughout, and a result arriving after the question closed or the UI reset does nothing (`R-MND9D`, `R-KEJ14`). No
     duplicate-press hold or `moved_on` path is needed. Ordinary SSH **Remove** and the follow-up **Forget** sandbox
     prompt (which follows the Delete question that just listed the sessions) stay unchanged.
   - `CONTRACT/tensorlake-hosts.md` (`R-8ZHNE`, `R-D008V`), `CONTRACT/environments-containers.md` (`R-0RC7R`),
     `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-2TZ5M`, `R-BW9DK`), and the `R-SMCM7` history entries in
     `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md` are updated as listed under
     `## Spec compliance`.
   - `efforts/user-experience-tweaks/hosts-rows-never-name-their-sessions.md` and its `INDEX.md` entry are removed in PR
     1 (resolved under the maintainer's confirmations-only decision).

3. **Copy buttons on refusals and failed provisioning runs (`host-refusal-text-cannot-be-copied.md`):**
   - **PR 1 (`RefusalDialog`):** `crates/gui/farhelm-gui/src/hosts/refusal.rs` adds a **Copy** button (via
     `crate::components::copy_button`, `R-KB6F9`, `R-3FK26`) copying the refusal reason text as displayed (following the
     host-error line rendering on `main` after `host-ssh-error-clarity.md` so every displayed line is copied), without
     closing the dialog and without changing initial focus, Enter, or empty-click behavior on **Close**
     (`host-refusal-done`, `R-JM7S7`, `R-K8WN2`).
   - **PR 2 (`progress::run_section`):** Place one compact **Copy** button in `run_section`'s header (matching "Last
     connection error" in `hosts.rs`, panel-only so `Surface::Card` stays non-interactive with zero `Surface` branching,
     `R-1JGF5`) whenever a failed run has a failed step message or a run message (preflight failure), copying the failed
     step's displayed error text (or `run.message` when no step failed).
   - `CONTRACT/hosts-ui.md` (`R-NBDPZ`) is updated in PR 1 for refusal dialogs and extended in PR 2 for failed setup,
     Update or uninstall errors (leaving `R-NBDPZ`'s details clause untouched).
   - `efforts/user-experience-tweaks/host-refusal-text-cannot-be-copied.md` and its `INDEX.md` entry are removed in PR 2
     once both Copy controls are landed.

4. **Deduplicated, human-readable provisioning failure and use-as-is messages
   (`failed-setup-text-doubled-and-coded.md`):**
   - `fail_action` (`crates/farhelm-helm/src/provisioning/service.rs`) stores ONLY the bare error
     (`error.rendered_for_app()`) on `step.message`. It builds `run.message` from the step's human title in
     `run.steps[index].name` (never `action.label()`, `R-GR876`) and NEVER repeats the error in `run.message`:
     - Standard step failure: `"<step title> failed. Choose Re-run in this host's menu to try again."` for Setup/Update,
       or `"<step title> failed. Choose Uninstall in this host's menu to try again."` for Uninstall.
     - `ProvisioningAction::AttachSupervisor` failure: `run.message` is `"<step title> failed."` when the error already
       carries a complete remedy (`unchecked_sessions_peer()`, `SignInNeeded`, `attach_refusal(...)`, removed-host
       errors, and `old_build_answered(...)` once updated below). Four attach failures have no complete remedy of their
       own today (`R-0GZCQ`):
       1. `old_build_answered(...)` (Update-only in `execute_action`): complete its own step message to end
          `"Stop it, then choose Re-run in this host's menu to try again."` so `run.message` stays
          `"<step title> failed."` without repeating Re-run advice.
       2. The three shared `wait_for_supervisor` failures with no remedy of their own: the attach timeout, a failed
          attach request (`"requesting supervisor attach"`), and a failed host-list read
          (`"Couldn't read your list of hosts: ..."`). Leave `wait_for_supervisor`'s shared error text unchanged so
          sandbox and container session launches and prepared Tensorlake Adds (`tensorlake_add.rs`) keep their messages
          untouched (`R-0NTQR`, `R-2K0SM`, `R-C4QBW`, `R-RHMWC`). Instead, recognize those three by their fixed
          context/message (as `complete_advice` in `tensorlake_add.rs` does, with no new field on `BackendFailure`):
          `fail_action` appends `"Choose Re-run in this host's menu to try again."` to `run.message`, and
          `finish_preflight_failure` after `sessions_reach_checked_peer` appends it to the preflight error.
   - `finish_preflight_failure` sets `run.status = RunStatus::Failed` and `run.message = Some(message)` on the run only,
     leaving all steps `StepStatus::Pending` (never marking step 1 `Failed` or duplicating `message` onto it).
   - Sandbox and container session launches (`finish_session_launch`, not `fail_action`) keep their complete
     `run.message` untouched (`R-0NTQR`).
   - `finish_use_as_is` and `resolve_failed_add_discovery` set `step.message = None` on skipped/unfinished steps
     (explicitly clearing the old failed step's message in `resolve_failed_add_discovery` while leaving `Completed` and
     `Degraded` steps intact) and store one plain-spoken sentence (without `"ADD"` jargon) on `run.message`.
   - `progress::run_section` (`crates/gui/farhelm-gui/src/hosts/progress.rs`):
     - Displays a completed run's `run.message` ONLY when none of its steps is `StepStatus::Degraded` (and no step has a
       message), so degraded runs never repeat warnings whether 1 warning, 2+ joined warnings, or save-failed warnings
       (`R-ADE27`), while use-as-is runs display their single sentence once.
     - On a failed run, skips `run.message` if any step already displays identical text (covering `tensorlake_add.rs`
       without restructuring it).
   - `CONTRACT/hosts-provisioning.md` (`R-ZCG2R` detail) is updated as listed under `## Spec compliance`.
   - `efforts/user-experience-tweaks/failed-setup-text-doubled-and-coded.md` and its `INDEX.md` entry are removed in PR
     2.

5. **Action-specific Mac desktop-app refusals (`mac-app-refusal-omits-opening-it.md`):**
   - `parse_macos_reach_output` (`crates/farhelm-helm/src/provisioning/backend.rs`) returns a typed
     `ReachOutcome::MacDesktopApp` variant instead of one generic string.
   - One helper keyed on `ProvisioningOperation` formats distinct refusals while strictly honoring `R-5SQ6A` and
     `R-CAMDZ` (never suggesting starting a supervisor by hand):
     - `Add`: tells the user the Farhelm desktop app is installed on that Mac but isn't running, and to open it there
       and try again (covering both initial Add host and listed-host Re-run cleanly).
     - `Update`: tells the user remote Update isn't supported with the Farhelm desktop app installed, and to open
       Farhelm on that Mac to start or update it.
     - `Uninstall`: tells the user remote Uninstall isn't supported with the Farhelm desktop app installed, to uninstall
       Farhelm on that Mac instead, and appends `REMOVE_INSTEAD`.
   - Update all exhaustive `ReachOutcome` matches: `service.rs` (including the confirmation re-check using
     `plan.operation`), `snapshot_preparer.rs` (~line 84), and `tensorlake_add.rs` (~line 1986) (using the `Add` wording
     in the Linux environment preparers).
   - `efforts/user-experience-tweaks/mac-app-refusal-omits-opening-it.md` and its `INDEX.md` entry are removed in PR 3.

6. **Distinct, actionable Uninstall refusals (`uninstall-refusals-hide-the-way-out.md`):**
   - Unify `REMOVE_INSTEAD` in `crates/farhelm-helm/src/provisioning/uninstall_refusal.rs` with the local
     `remove_instead` string in `service.rs`
     (`"To stop using this host without uninstalling, choose Remove in this host's menu instead."`), keeping the symlink
     refusal's custom sentence intact.
   - `HostState::Retired` in `uninstall_plan` no longer mentions `"restart the helm"`; it tells the user to choose
     **Retry** from this host's menu to reconnect and then choose **Uninstall** again, followed by `REMOVE_INSTEAD`
     (`R-2K0SM`).
   - When `client.is_none()`, check `inspection.unit_running()` **before** `unit_file.exists` (`R-7AFVB`, `R-P5MAK`):
     - If `inspection.unit_running()` is true: give the "still running" refusal followed by `REMOVE_INSTEAD`. On Linux,
       keep the `"stop the supervisor there (systemctl --user stop {unit}) and choose uninstall again"` advice ONLY when
       `!unit_file.exists` (since stopping a unit whose unit file still exists leads straight to the stopped-service
       refusal).
     - Else if `unit_file.exists`: explain that Farhelm is installed on this host, but its service isn't running so
       uninstall can't check its sessions; advise choosing **Update** in this host's menu (or **Re-run** if setup or
       Update failed) to start it and then **Uninstall** again, followed by `REMOVE_INSTEAD` (`R-6CS4N`).
   - Disconnected pre-probe, probe, and inspect errors in `uninstall_plan`:
     - Keep `is_startup_failure()` errors returned as typed `BackendFailure` (never formatting `rendered_for_app()` into
       `Refused(String)`, preserving `R-7WGKD`, `R-XTWEW`, `R-H3RQE`, and existing startup-failure tests).
     - For non-startup `Err(failure)` from `probe` or `inspect` when `client.is_none()`, preserve `failure.rendered()`
       (which never holds a private startup stdout excerpt) alongside reconnect guidance and `REMOVE_INSTEAD`, instead
       of discarding the error into `not_connected()`.
     - In `uninstall_plan`'s disconnected branch, wrap non-`Pending` (and non-startup-failure) errors from
       `pin_tailscale_peer` and `sign_in_for_uninstall` so they preserve their own text and end with `REMOVE_INSTEAD`
       (`R-RZVT2`), while passing `Pending` sign-ins through untouched.
   - In `crates/gui/farhelm-gui/src/hosts/uninstall.rs`, for `setup_sign_in::plan`'s `Err(reason)` arm (failed, timed
     out, or connection closed during SSH sign-in): keep the existing `note(...)` path (no new refusal dialog) and
     append the GUI's own app-side Remove sentence (never importing `farhelm-helm`'s `REMOVE_INSTEAD`, `R-C3KTG`),
     joining untrusted `HostText` with app text safely per `R-N9C6S`. Cancelled sign-in still ends quietly (`R-1AZV3`)
     and none of these raises a warning mark (`R-6V03Q`).
   - `client.is_some() && !inspection.unit_running()` (hand-started supervisor) and
     `fragment.canonical != unit_file.canonical` (unit loaded from another path) give a concrete next step (stop/remove
     it on the host directly) followed by `REMOVE_INSTEAD`.
   - Generic `not_connected()` also includes `REMOVE_INSTEAD`.
   - The typed `ProvisioningRequestError::RemoveInstead` header (which puts a **Remove** button in `RefusalDialog`)
     stays on the exact states specified by `R-RZVT2` (broken states, symlinked lib dir, disconnected referenced
     container host, and Tensorlake/Podman).
   - `efforts/user-experience-tweaks/uninstall-refusals-hide-the-way-out.md` and its `INDEX.md` entry are removed in PR
     3.

7. **Bookkeeping:**
   - PR 1 narrows `review_feedback_queue/suspend-question-hides-what-it-found.md` and its
     `review_feedback_queue/INDEX.md` line to what remains (leaving `suspend-question-hides-why-it-asks.md` untouched).
   - PR 3 removes `review_feedback_queue/trailing-offline-uninstall-remove-advice.md` and its
     `review_feedback_queue/INDEX.md` entry, and removes this plan's entry from `TODO.md`.
   - Each PR adds its changelog fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").

## Implementation outline

### Existing mechanisms reused and generalized

- **`Runs::failure_target` (`Disclosure` in `crates/gui/farhelm-gui/src/hosts.rs`):** Generalize this existing per-visit
  struct with a `details: bool` field rather than adding a parallel map or mutating the global `details` switch. Keep
  `HostsPanel::reveal` / `SessionList::reveal_host` split cleanly so ONLY attention-list **Details** and row clicks set
  `details: true` (`session_list/attention.rs`), while `host_rail.rs` metered count and `session_list.rs` notices keep
  `details: false`, and `host-warning-open-{id}` keeps warning-only disclosure. Separate the open-row condition for
  details from the condition for drawing run steps so folded running runs (including Update) stay folded and keep
  `folded_wait`.
- **`session_list/environment.rs::read_host_activity` and `HostActivity`:** Promote `read_host_activity` and
  `HostActivity` (adding `truncated: bool`) to `pub(crate)` so Hosts Suspend (`hosts/lifecycle.rs`) and environment
  Delete (`hosts/remove.rs`) both read unfiltered per-host sessions via the existing `GET /api/sessions?host=<id>` path
  without adding any helm endpoint or wire field.
- **`prompt::ask_fallible_rewordable`, `Open::reword`, and `Answer::disabled_while`
  (`crates/gui/farhelm-gui/src/prompt.rs`):** Expose `ask_fallible_rewordable` over the existing `ask_inner` (returning
  `Option<Open<T>>` just like `ask_rewordable`, matching `Open::reword`'s existing fallible-prompt contract) so
  environment Delete opens its confirmation immediately in the press, holds only the Delete answer while the short
  session read runs, and rewords once in place with the frozen session names (`R-BW9DK`, `R-DAVT7`, `R-45WFZ`).
- **Shared known-sessions formatter (`HostSentence` / `HostText::from_host`):** One small helper in
  `crates/gui/farhelm-gui/src/hosts/identity.rs` taking `&[SessionRow]` + `truncated: bool` and producing
  `Option<HostSentence>` (`Known sessions: ...`, cap 5 + `, and N more` or `, and more` when truncated), reused by
  Suspend (`hosts/lifecycle.rs`) and Delete sandbox / Delete container (`hosts/remove.rs`).
- **`crate::components::copy_button`:** Reuse directly in `hosts/refusal.rs` and `hosts/progress.rs` (`run_section`
  header, matching `hosts.rs` `host-copy-failure-{id}`, following `main`'s line-by-line host error copying after
  `host-ssh-error-clarity.md`).
- **`StepView::name` and `ProvisioningAction::AttachSupervisor` (`crates/farhelm-helm/src/provisioning/service.rs`):**
  Reuse `run.steps[index].name` for human step titles; omit the generic retry suffix in `fail_action` for
  `AttachSupervisor` failures that carry their own remedy, complete `old_build_answered`'s Update-only text, and add the
  Re-run sentence in `fail_action` and the use-as-is preflight (`sessions_reach_checked_peer`) for the three shared
  `wait_for_supervisor` failures without a remedy of their own, leaving `wait_for_supervisor`'s shared text unchanged
  instead of adding a field to `BackendFailure`.
- **`ReachOutcome::MacDesktopApp` (`crates/farhelm-helm/src/provisioning/backend.rs`):** Keep `parse_macos_reach_output`
  pure parsing and format the three messages in one helper keyed on `ProvisioningOperation`.
- **`uninstall_refusal.rs::REMOVE_INSTEAD`:** Unify onto one constant across `uninstall_refusal.rs` and `service.rs`.

### Planned PR stack (3 bite-sized PRs)

1. **PR 1 (`01-hosts-row-details-and-sessions`)** — _Hosts panel GUI: reveal attention details, name known sessions in
   Suspend/Delete confirmations, and add Copy to refusal dialogs_
   - `crates/gui/farhelm-gui/src/session_list/environment.rs`: expose `read_host_activity` and `HostActivity` (with
     `truncated: bool`) as `pub(crate)`.
   - `crates/gui/farhelm-gui/src/prompt.rs`: add `ask_fallible_rewordable` over `ask_inner` returning `Option<Open<T>>`
     so a fallible centered confirmation can be reworded once in place (`Open::reword`).
   - `crates/gui/farhelm-gui/src/session_list/attention.rs` and `crates/gui/farhelm-gui/src/hosts.rs`: extend
     `Disclosure` with `details: bool`; set `details: true` only from attention **Details** / row clicks (leaving
     metered count and notices unchanged); retain a `details`-only target in `follow_runs`; toggling the global
     **Details** switch clears `details` and `failure` while recomputing `warning` from
     `status::persisted_warning(host)` so an undismissed warning (including one that arrived after reveal) stays open;
     keep folded running runs (including Update) folded with `folded_wait`; scroll revealed expanded rows into view;
     separate warning-indicator disclosure. Leave Hosts Details rows free of any session list or open-row session cache.
   - `crates/gui/farhelm-gui/src/hosts/identity.rs`: add the shared known-sessions `HostSentence` helper used by Suspend
     and Delete confirmations.
   - `crates/gui/farhelm-gui/src/hosts/lifecycle.rs`: pass `HostActivity` rows and `truncated` from existing
     `read_host_activity` into `ask(...)` to display known sessions in Suspend confirmations (keeping active/unchecked
     warning and Cancel focus); give the Suspend question a scroll stop (`.scroll_stop("Suspend details")`), since the
     names can make its text scroll.
   - `crates/gui/farhelm-gui/src/hosts/remove.rs`: open Delete sandbox / Delete container confirmations in the press via
     `prompt::ask_fallible_rewordable` with Cancel focus, the fixed warning, and a checking-sessions line; start
     `read_host_activity` with it and hold only the Delete answer via `Answer::disabled_while` until the read settles
     (rewording immediately if the read cannot start); reword once in place (`Open::reword`) from the original `Removal`
     (preserving its shared `layer` cell for Forget per `R-ZSN74` and reusing the original `confirm_enabled` value) with
     the frozen known-session list (or dropping the checking line on error/empty) and release the Delete hold.
   - `crates/gui/farhelm-gui/src/hosts/refusal.rs`: add **Copy** button in `RefusalDialog` footer (keeping initial focus
     and Enter on `Close`).
   - Spec edits: `CONTRACT/hosts-ui.md` (`R-QSNZS`, `R-7RRYK`, `R-0JGEP`, and `R-NBDPZ` for refusal dialog Copy only —
     leaving `R-NBDPZ`'s details clause untouched), `CONTRACT/hosts-provisioning.md` (`R-ZCG2R` summary),
     `CONTRACT/tensorlake-hosts.md` (`R-8ZHNE`, `R-D008V`), `CONTRACT/environments-containers.md` (`R-0RC7R`),
     `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-2TZ5M`, `R-BW9DK`), and record the maintainer's decision per
     `R-SMCM7` in `spec-lore/HISTORY.md` (`## Maintainer-confirmed decisions`) and
     `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md` (`## Decisions`) using the entries in `### Must change`
     item 11.
   - Documentation pass: update stale comments on `reveal`, `disclosed`, `failure_target`, and `set_details` in
     `hosts.rs`, the quotes of `R-0JGEP` in `hosts/progress.rs` (module docs and `Run::opens_its_row`: a running Update
     never opens its row by itself), module docs of `refusal.rs`, and test comments quoting `R-0JGEP` / `R-ZCG2R`.
   - Tests & goldens: add/update GUI tests (sidebar filtered to another host while Delete and Suspend confirmations
     still name the target's sessions; toggling Details on and off after attention reveal clears details and failure
     while keeping an undismissed warning; five long titles in a small window let Tab reach the Suspend text's scroll
     stop; Delete cannot be answered while the session read is out while Cancel works, waits for a frame showing the
     reworded text per `R-45WFZ`, and a failed session read leaves Delete with only the fixed warning and enables
     Delete; metered count and notice do not open row details; turning on global Details or pressing the attention row
     while an Update is running opens the row while keeping steps folded on the attention route; Copy in
     `RefusalDialog`); update `enforced_by` on edited rules where appropriate (including citing the new Suspend and
     Delete tests on `R-8ZHNE`, `R-D008V`, and `R-0RC7R`); update and publish GUI goldens if any scene in
     `crates/gui/farhelm-gui/src/goldens/hosts.rs` changes.
   - Bookkeeping: delete `attention-details-opens-folded-row.md` and `hosts-rows-never-name-their-sessions.md` under
     `efforts/user-experience-tweaks/` and remove their `INDEX.md` entries; narrow
     `review_feedback_queue/suspend-question-hides-what-it-found.md` and its `review_feedback_queue/INDEX.md` line to
     what remains (the Hosts Suspend question now names the known sessions, but still doesn't say whether Farhelm found
     active work or couldn't check, or which named session is working; leave `suspend-question-hides-why-it-asks.md`
     untouched); add changelog fragment.

2. **PR 2 (`02-provisioning-failure-messages`)** — _Provisioning failure & use-as-is messages plus failed-run Copy_
   - `crates/farhelm-helm/src/provisioning/service.rs`: update `fail_action` (bare error on step; human step title +
     real menu control on run without repeating the error; omit generic retry suffix for `AttachSupervisor` errors that
     already carry a complete remedy; complete `old_build_answered`'s Update-only text with
     `"Stop it, then choose Re-run in this host's menu to try again."`; add the Re-run sentence in `fail_action` and the
     use-as-is preflight after `sessions_reach_checked_peer` for the three shared `wait_for_supervisor` failures without
     a remedy of their own, leaving `wait_for_supervisor`'s shared text unchanged), `finish_preflight_failure` (run
     only, steps stay `Pending`), `finish_use_as_is`, and `resolve_failed_add_discovery` (clear unfinished/failed
     `step.message` to `None` while leaving `Completed` and `Degraded` steps intact; one plain-spoken sentence on
     `run.message`).
   - `crates/gui/farhelm-gui/src/hosts/progress.rs`: add one compact **Copy** button in `run_section`'s header for
     failed runs (copying the failed step's error or otherwise `run.message`, matching `main`'s line-by-line copying);
     show a completed run's `run.message` only when no step is `Degraded` (and no step has a message); skip
     `run.message` on a failed run when any step displays the identical text (covering `tensorlake_add.rs`).
   - Spec edits: `CONTRACT/hosts-ui.md` (`R-NBDPZ` extended for failed setup, Update or uninstall Copy) and
     `CONTRACT/hosts-provisioning.md` (`R-ZCG2R` detail for preflight failures).
   - Documentation pass: update `progress.rs` module docs, the failure sentence in `hosts/uninstall.rs` module docs
     (`R-ZCG2R`: a failure opens the row for its reason), test comments quoting `R-ZCG2R`, and the stale
     `"a session launch's setup"` mention in `execute_actions`'s doc comment in `service.rs`.
   - Tests & goldens: update and add tests in `crates/farhelm-helm/src/provisioning.rs` and
     `crates/gui/farhelm-gui/src/hosts/tests.rs` / `progress/tests.rs` (failed step error appears once using real helm
     message; an Update answered by an older supervisor says to stop it and then choose Re-run; an SSH setup attach
     timeout names Re-run once while a sandbox or container session launch or prepared Tensorlake Add whose attach times
     out names no Re-run; completed run with 2 warnings shows each once before/after Dismiss and when saving warnings
     fails; Copy on failed step and preflight failure); update `R-ZCG2R`'s `enforced_by`; update and publish affected
     goldens in `crates/gui/farhelm-gui/src/goldens/hosts.rs` (including `host_mac_update_app_refusal_setup`'s false
     step-1 failure).
   - Bookkeeping: delete `failed-setup-text-doubled-and-coded.md` and `host-refusal-text-cannot-be-copied.md` under
     `efforts/user-experience-tweaks/` and remove their `INDEX.md` entries; add changelog fragment.

3. **PR 3 (`03-mac-app-and-uninstall-refusals`)** — _Action-specific Mac desktop-app refusals and distinct, actionable
   Uninstall refusals_
   - `crates/farhelm-helm/src/provisioning/backend.rs`, `service.rs`, `snapshot_preparer.rs`, and `tensorlake_add.rs`:
     add typed `ReachOutcome::MacDesktopApp`, handle it exhaustively across all callers (including the confirmation
     re-check using `plan.operation`), and format three operation-specific messages (`Add`, `Update`, `Uninstall`).
   - `crates/farhelm-helm/src/provisioning/uninstall_refusal.rs`, `service.rs` (`uninstall_plan`), and
     `crates/gui/farhelm-gui/src/hosts/uninstall.rs`: unify `REMOVE_INSTEAD`; distinguish `Retired` (Retry), running
     service checked before stopped service (`inspection.unit_running()` before `unit_file.exists`, keeping Linux
     manual-stop advice only when `!unit_file.exists`), stopped service (Update or Re-run if setup or Update failed),
     non-startup probe/inspect errors (preserving `failure.rendered()` while keeping `is_startup_failure()` typed as
     `BackendFailure` per `R-7WGKD`), disconnected `pin_tailscale_peer` / `sign_in_for_uninstall` errors (preserving
     text + `REMOVE_INSTEAD`, passing `Pending` untouched), GUI `setup_sign_in::plan` `Err(reason)` note (appending
     GUI-local Remove sentence safely per `R-C3KTG` and `R-N9C6S`), hand-started supervisor, foreign unit fragment, and
     `not_connected`; preserve `R-RZVT2`'s `RemoveInstead` header boundary.
   - Tests & goldens: update and add unit tests in `crates/farhelm-helm/src/provisioning/backend.rs`,
     `uninstall_refusal.rs`, `provisioning.rs` (including extending
     `an_unconnected_host_is_refused_unless_its_unit_file_is_gone` for file-present + running vs file-present + inactive
     and checking `REMOVE_INSTEAD` beside the stopping warning, disconnected SSH sign-in failure keeping SSH error +
     Remove sentence, and confirming `offline_uninstall_keeps_startup_failures_at_probe_and_inspection` /
     `confirmed_uninstall_keeps_the_startup_excerpt_during_revalidation` keep passing), and
     `crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs`; update and publish
     `crates/gui/farhelm-gui/src/goldens/hosts.rs::host_mac_update_app_refusal_setup`.
   - Bookkeeping: delete `mac-app-refusal-omits-opening-it.md` and `uninstall-refusals-hide-the-way-out.md` under
     `efforts/user-experience-tweaks/` and remove their `INDEX.md` entries; delete
     `review_feedback_queue/trailing-offline-uninstall-remove-advice.md` and its `review_feedback_queue/INDEX.md` entry
     (since the still-running refusal now ends with `REMOVE_INSTEAD`); remove this plan's entry from `TODO.md`; add
     changelog fragment.

### Validation approach

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/test-authoring.md`, and the applicable
entries in `.agents/validation.md` (running slow builds/tests on boats or the SSH test worker when configured per
`plans/.agents/executing.md`, step 8):

- Narrow `cargo nextest` runs (through `python3 scripts/record-test-run.py`) targeting `farhelm-gui` (`hosts::`,
  `prompt_tests::`, `session_list::attention::`, `session_list::environment`) and `farhelm-helm` (`provisioning::`).
- `python -B scripts/check-test-sleeps.py` whenever Rust tests or helpers change (`docs/test-sleep-check.md`).
- `python3 -B scripts/spec-for check` (required for spec edits) and `python3 releasing/check-changelog.py format`.
- `dprint check` on changed Markdown files.
- Whenever rendered GUI golden scenes change (including `host_mac_update_app_refusal_setup` in PR 2 and PR 3, and any
  affected scene in PR 1), update and publish via `scripts/check-gui-goldens.py --update` and
  `scripts/gui-goldens.py publish` per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report".

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with the charter below, writing findings to a private file in your scratch directory. Supply the original
request, settled decisions, outline, current diff, and proposed departure (what changed, why it is necessary, and which
simpler alternative was ruled out). A new parser, installation registry, recovery protocol, or compatibility layer can
signal such a departure, and so can a new mechanism that duplicates an existing one or a generalization the outline did
not plan. A close reuse-versus-duplication call within the agreed scope is a routine fork: decide it after the
reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its
necessity before another repair round. Reuse an existing review or checkpoint that can answer this question rather than
scheduling periodic swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms
are outside their task.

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

## PR discipline

- Build the work as a linear stack of draft PRs using the `jjstack` skill, with bookmarks named
  `plan/hosts-panel-provisioning/<nn>-<short-name>` (`01-...`, `02-...`, `03-...`).
- Set the stack's base from `main@origin` (or the plan's own open PRs on resume, per `plans/.agents/executing.md`, step
  6). Never rebase onto `main@origin` mid-run or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- PRs stay drafts: never mark a PR ready and never merge.
- Within a run, restructure an earlier PR in the stack rather than stacking a fixup PR on top.
- Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", and complete a separate documentation pass over
  touched files (`AGENTS.md` / user docstring rules).

## Review gate

Before finishing each PR in the stack, delegate an independent review of that PR's changes to a single fresh-context
reviewer explicitly demanded at **`opus`** with **`high`** effort (via native sub-agent or `$scode-harness-shellout` —
do not write a raw launch command into the goal file; `$scode-harness-shellout` owns the launch mechanics). Give the
reviewer the executing checkout root, the commit range or bookmark to review, the path to a private findings file in
your scratch directory, and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. When tests or fixtures change, also apply the
> verbatim text of `.agents/test-authoring.md`. Report findings to the named findings file, most severe first, with the
> file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address every valid finding in the owning PR before moving to the next PR.

Do NOT commission a per-PR spec-compliance review or per-PR user-facing text review during step 8. Once the full stack
is ready at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11):

1. Run the whole-stack spec-compliance review once over `<stack-base>..<tip>` (one reviewer per shard when
   `scripts/spec-for` shards the diff).
2. Because this stack modifies user-visible in-app wording, run one holistic user-facing text review over
   `<stack-base>..<tip>` per `.agents/user-facing-text-review.md` (`gemini-4-neon` at `high` effort via Antigravity),
   folding accepted wording fixes back into their owning PRs and updating affected string tests and goldens.

## Decision logging and unattended fallback

- Log consequential implementation choices in `log.md` as they happen under a scannable `DECISION` label, including the
  alternatives considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation — no
  direct questions, no harness question tools, no offers of extra work.
- Resolve routine implementation forks within the agreed scope, log them as `DECISION`, and continue.
- If work hits a material scope expansion, a weakened guarantee, an omitted required behavior, or an unlisted spec rule
  change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", block per
  `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block` with a cold-read Blocked question). Put
  non-blocking observations and effort reassessment into the delivery report.

## Dependencies

- `(after host-ssh-error-clarity.md)` — wait for `host-ssh-error-clarity.md` to land on `main` before picking this plan,
  because both touch SSH/host error wording and `crates/gui/farhelm-gui/src/hosts/progress.rs` failure rendering.

## Done criterion

This goal is done when all three PRs exist as a clean linear stack of draft PRs passing their `opus` (`high`) review
gate, all six finding files and their `efforts/user-experience-tweaks/INDEX.md` entries are removed in their owning PRs,
`review_feedback_queue/suspend-question-hides-what-it-found.md` is narrowed in PR 1 and
`review_feedback_queue/trailing-offline-uninstall-remove-advice.md` is removed in PR 3 (with
`review_feedback_queue/INDEX.md` updated in step), this plan's `TODO.md` entry is removed in the last code PR, every
entry in `## Decisions` (if any) is satisfied, and step 11's whole-stack spec-compliance and user-facing text reviews
pass. Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step 11).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `CONTRACT/hosts-ui.md` `R-3YMM2`: Unaliased session-owned environment rows keep `<recipe> sandbox · <suffix>` /
  `<recipe> container on <place> · <suffix>`, while details, diagnostics, Suspend, and Delete keep exact resource or
  registry names.
- `CONTRACT/hosts-ui.md` `R-VQBJT` and `R-Q4HRN`: The global **Details** switch stays unpersisted and unchanged by
  revealing a host from attention; opening/closing Hosts preserves query, sort, selection, and the switch's setting.
- `CONTRACT/hosts-ui.md` `R-1AZV3`, `R-6V03Q`, and `R-K8ZS0`: Window notices only bring the host row into view (no
  per-visit details); the metered count opens Hosts at the first counted host and promises no more; a cancelled planning
  sign-in stays quiet; a refused uninstall raises no warning mark.
- `CONTRACT/hosts-ui.md` `R-Y45SE`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md` `R-HEVXV`, `R-4J40Y`,
  `crates/farhelm-helm/src/session_list/CONTRACT.md` `R-DS2K6`, `R-JM7BE`, and
  `crates/farhelm-helm/src/environment/CONTRACT.md` `R-QPZ8A`, `R-6JWHW`: The sidebar filter is a per-channel
  server-side query, so known session lists in Suspend and Delete confirmations come from a fresh unfiltered per-host
  cache read (`GET /api/sessions?host=<id>`, never waiting on a remote host or requiring Resume) and claim no
  completeness.
- `CONTRACT/destructive-consent.md` `R-C8Q6V`: Known session names in Suspend and Delete confirmations are convenience
  labels that may lag and never narrow the fixed warning about every session.
- `crates/gui/farhelm-gui/src/store/CONTRACT.md` `R-H800G`, `R-B756T`, `R-KEJ14`, and `R-J76YW`: Views keep no cached
  copy of shared session state (Hosts Details rows stay untouched); per-host confirmation reads use the store's one read
  helper, and a UI session reset drops in-flight reads and closes open confirmations.
- `CONTRACT/hosts-ui.md` `R-JPHQX` and `R-7PNC1`: Attention row presses can come from a problem, working, or Update row.
- `CONTRACT/hosts-ui.md` `R-1JGF5` and `R-CM77P`: The host progress hover card stays non-interactive (no Copy buttons on
  `Surface::Card`).
- `CONTRACT/hosts-ui.md` `R-45V35` and `R-E05H7`: Host refusal and removal dialogs keep pinned headers and footers
  (whole card scrolls on short windows) and keep the full destination in the body.
- `CONTRACT/hosts-ui.md` `R-R0M7T` and `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-GR876`: Row and hover use
  the plan's readable step names and fixed step colors, derived from the frozen action list.
- `CONTRACT/hosts-provisioning.md` `R-ADE27`: The open row shows each setup or Update warning once (including when
  saving it failed, and across multiple warnings); Adopt still clears old advice; already dismissed warnings stay under
  the global Details switch only.
- `CONTRACT/hosts-provisioning.md` `R-27MHZ`, `R-KFY6N`, `R-R7GRE`, `R-CTVMY`, `R-QS055`, `R-6WP69`, and
  `CONTRACT/hosts-supported-setup.md` `R-TXR86`: An older-supervisor Update failure still names both versions;
  below-floor hosts keep their manual Update remedy; Re-run stays idempotent; failed payload downloads show on the step
  that needed them; lingering failures still show the administrator command; automatic updates keep the ordinary failure
  display; each step reports its own result.
- `CONTRACT/hosts-provisioning.md` `R-RZVT2`, `R-X4H7J`, `R-C8FF5`, `R-SJSYW`,
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-P5MAK`, `R-7AFVB`, `R-3ZEX9`, `R-K8PV2`, `R-Y1A56`, `R-G0382`,
  `R-ESM6M`, `R-HMDVC`, `R-8T5AV`, and `crates/farhelm-helm/src/provisioning/INTERNALS.md` `R-YWXCQ`: Offline Uninstall
  requires the unit file gone and the unit not running; uninstall checks, Tailscale peer checks, their order (symlink
  first), and confirmation re-checks stay; refusals point to Remove (except containers/images on a connected host), and
  the typed `RemoveInstead` header stays scoped to `R-RZVT2`'s states.
- `CONTRACT/hosts-supported-setup.md` `R-5SQ6A`, `R-CAMDZ`, `R-6CS4N`, `R-H1T6N`, and
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-4G4QQ`, `R-1NQV8`, `R-G5B1P`, `R-4ABD7`, `R-1QQ4J`: Remote Mac
  setup, Update, and Uninstall remain refused when `Farhelm.app` is installed, with no manual supervisor-start
  workaround suggested and final re-check retained before writing; snapshot preparation still fails closed.
- `crates/farhelm-helm/src/manager/CONTRACT.md` `R-2K0SM`, `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-C4QBW`,
  `R-WP8W5`, and `CONTRACT/tensorlake-hosts.md` `R-MQH4Q`, `R-RHMWC`, `R-Y79SG`: Name Update, Re-run, or Retry only
  where Hosts offers it and it works; Suspend offers stay unchanged.
- `CONTRACT/hosts-connection.md` `R-H3RQE`, `R-XTWEW`, `R-9AFPY`, `R-FNM4N`, `R-HG9BC`, `R-72Z0W`, `R-QPEP8`, `R-NEN0F`,
  `R-K0SBY`, `R-17698`, and `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-7WGKD`, `R-V13MW`, `R-X5NMP`,
  `R-SWJ9D`: App-only startup stdout excerpts and sign-in error text stay strictly out of logs and agent replies
  (startup `BackendFailure`s remain typed); owned-elsewhere and changed-identity hosts stay refused before stopped-unit
  Update advice; Tailscale peer pinning, pending sign-ins, attach waits, and retained last failures stay unchanged.
- `CONTRACT/tensorlake-hosts.md` `R-0QQ0X`, `R-ZSN74`, `R-SQ526`, `R-6ZWQB`, `R-B2292`,
  `CONTRACT/environments-containers.md` `R-S6JK2`, `R-HKQQ0`, `crates/farhelm-helm/src/tensorlake/CONTRACT.md`
  `R-38S1R`, `CONTRACT/environments-sandbox-sessions.md` `R-9953G`, `R-N0VYH`, `R-0AT2H`,
  `CONTRACT/destructive-consent.md` `R-MSEN9`, `R-HXPNJ`, `R-T55JR`, `R-KZ5JW`, and `CONTRACT/keyboard-focus.md`
  `R-4PAGG`, `R-DJG9G`, `R-8E0C9`, `R-V4P1S`: Environment Delete and Suspend confirmations keep the shared activity
  check, Forget flow, whole-sandbox/container deletion, non-skippable rules, initial focus on **Cancel**, moved-on
  guards for late questions, fixed warnings, and step explanations.
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` `R-CYFE7`, `R-4S1GB`, `R-N8YZF`, `R-RAYAX`, `R-DAVT7`, `R-MND9D`,
  `R-45WFZ`, `R-GYPW2`, `R-TRBNN`, `R-X70QV`, `R-PT006`, `CONTRACT/security.md` `R-07RYQ`,
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-7KPFS`, `R-N9C6S`,
  `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` `R-0J824`, `R-H0YYR`, and `CONTRACT/global.md` `R-BN9KY`: Known
  session lists are frozen with the question (and on Delete's in-place reword, Delete waits for a frame showing the
  final wording while Cancel remains usable and closed/in-flight/reset rewords do nothing); framed dialogs release
  modals before returning focus; untrusted host text is escaped and joined with app words only in a `HostSentence`.
- `crates/INTERNALS.md` `R-C3KTG`: The GUI does not depend on `farhelm-helm` (uses its own app-side Remove sentence on
  GUI-only sign-in notes).
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-KB6F9` and `CONTRACT/terminal-links.md` `R-3FK26`: Copy goes
  through the counted, best-effort `copy_button` clipboard path.
- `CONTRACT/keyboard-focus.md` `R-JM7S7`, `R-K8WN2`, `R-A06TZ`, `R-W4PPP`, `R-R6TZG`,
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-KNSJK`, and `crates/gui/farhelm-gui/src/focus/CONTRACT.md`
  `R-4XB1H`, `R-3ZXYP`: Enter and empty clicks in the refusal dialog keep their meaning with Copy added; bodies made
  longer by session names remain keyboard-scrollable (including Suspend's new scroll stop); `disabled_while` exposes its
  reason accessibly; scrolling revealed rows into view follows the focus module's reveal rules.
- `crates/farhelm-helm/src/environment/CONTRACT.md` `R-0NTQR`: Failed environment session launch runs keep their
  complete `run.message`, with no host-menu Re-run advice added.
- `CONTRACT/global.md` `R-0GZCQ`, `R-AXJCJ`, `R-KJ5VF`, `R-CZJE4`, and `INTERNALS.md` `R-48XTJ`, `R-R73TB`, `R-F64VS`,
  `R-SMCM7`: Concrete, actionable errors shown once; in-app remedies; matching controls; host isolation; exhaustive
  provider dispatch through `HostKind::provider()` and `ProviderUi`; no maintainer-confirmed decision contradicted; and
  the maintainer's `confirmations-only` decision recorded in `spec-lore/`.

### Must change

All eleven edits below are scoped to the settled findings and the maintainer's up-front decision
(`filtered-host-session-rename-refresh` = `confirmations-only`), without changing any security boundary, cross-cutting
principle, or destructive-consent guard. Because Hosts Details rows stay untouched, `CONTRACT/hosts-ui.md` `R-NBDPZ`'s
details clause, `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-H800G`), and
`crates/gui/farhelm-gui/src/hosts/CONTRACT.md` are left untouched. Each item below states whether it was **confirmed
with the maintainer**, **follows directly from the maintainer's decision**, or **follows directly from settled
behavior**:

1. **`CONTRACT/hosts-ui.md` `R-QSNZS` (follows directly from settled behavior — PR 1)**
   - **Current summary:**
     `Details, or a press on a row outside its button, shows Hosts with that host's row in view and its menu toggle focused; the session filter is unchanged. The target's last connection failure and any undismissed setup or Update warning come into view even with the details switch off. The failure stays exposed through retries. The switch keeps its setting.`
   - **Planned new summary:**
     `Details, or a press on a row outside its button, shows Hosts with that host's row in view and its menu toggle focused; the session filter is unchanged. That row's details, its last connection failure and any undismissed setup or Update warning show for that visit (what ends it sooner is in detail) even with the details switch off, without unfolding a folded run (a running Update's included). The failure stays exposed through retries. The switch keeps its setting.`
   - **Planned detail update:** Replace `The target's last connection failure … The switch keeps its setting.` with:
     `For that visit the row also shows its own details, including evidence, remedies, failed tunnels, undelivered credentials and any settings button, with its last connection failure and any undismissed setup or Update warning, even with the details switch off. A running setup, Update or uninstall that is folded stays folded. Leaving Hosts, a reset, or a later press that brings a host's row into view (the metered count or a closed row's warning indicator) ends this. So does using the details switch, except that an undismissed warning stays open for the visit. The failure stays exposed through retries. The warning stays exposed across host reconnects. The switch keeps its setting.`

2. **`CONTRACT/hosts-ui.md` `R-7RRYK` (follows directly from settled behavior — PR 1)**
   - **Current summary:**
     `Success returns the status spot to its normal label and leaves the row folded (unless global details are on), keeping a warning indicator on the closed row when the run finished with an undismissed warning. Failure or an uncertain outcome expands it.`
   - **Planned new summary:**
     `Success returns the status spot to its normal label and leaves the row folded (unless global details are on or this visit opened the row's details from the attention list), keeping a warning indicator on the closed row when the run finished with an undismissed warning. Failure or an uncertain outcome expands it.`
   - **Planned detail update:** Replace the first sentence with:
     `On success the status spot returns to its normal label and the row stays folded unless global details are on or this visit opened the row's details from the attention list (R-QSNZS).`

3. **`CONTRACT/hosts-ui.md` `R-0JGEP` (follows directly from settled behavior — PR 1)**
   - **Current summary:** ``During an update the host row stays folded, shows \``Updating…\` until a progress snapshot
     exists, then the current step, step count and client-measured elapsed time.`
   - **Planned new summary:** ``A running update never opens its host row by itself. The row shows \``Updating…\` until
     a progress snapshot exists, then the current step, step count and client-measured elapsed time.`
   - **Planned detail update:** Replace the first sentence with:
     ``While an update is running, its host row stays folded unless its details are open (the switch, or R-QSNZS, which leaves the steps folded), and shows \``Updating…\`
     until a progress snapshot is available.`

4. **`CONTRACT/hosts-ui.md` `R-NBDPZ` (follows directly from settled behavior — PR 1 and PR 2; details clause untouched
   per maintainer decision `confirmations-only`)**
   - **Current summary:**
     `Every expanded host row shows phase words (Connected included); actions open from the row or avatar menu; details show per-row facts (list in detail). Hosts offers Copy for the connection failure as displayed, including when opened from the attention list. A closed row with an undismissed setup or Update warning shows an indicator that opens that warning.`
   - **Planned new summary (final after PR 2; PR 1 covers refusal dialogs first):**
     `Every expanded host row shows phase words (Connected included); actions open from the row or avatar menu; details show per-row facts (list in detail). Hosts offers Copy for the connection failure, host refusal dialogs, and failed setup, Update or uninstall errors as displayed. A closed row with an undismissed setup or Update warning shows an indicator that opens that warning.`
   - **Planned detail update (Copy only; leave the details list sentence untouched):**
     - PR 1: after the Copy sentence, add: `Copy is also offered in host refusal dialogs.`
     - PR 2: extend that Copy sentence to:
       `Copy is also offered in host refusal dialogs and for failed setup, Update or uninstall errors as displayed in the Hosts row.`

5. **`CONTRACT/tensorlake-hosts.md` `R-8ZHNE` (confirmed with the maintainer — PR 1)**
   - **Current summary:**
     ``Hosts calls it **Delete sandbox**, offers no Uninstall, and always asks with a plain dialog; \``Remove hosts
     without asking\` never skips it.`
   - **Planned new summary:**
     ``Hosts calls it **Delete sandbox**, offers no Uninstall, and always asks with a plain dialog that names the sessions Farhelm knows there and warns that every session goes; \``Remove
     hosts without asking\` never skips it.`
   - **Current detail:**
     `The hosts panel calls this removal **Delete sandbox** instead of Remove. The dialog names the sandbox and says its files and sessions will be gone.`
   - **Planned new detail:**
     `The hosts panel calls this removal **Delete sandbox** instead of Remove. The dialog names the sandbox and says its files and sessions will be gone. Whatever the sidebar's filter, it names at most five known sessions and counts the rest (or says more when the listing is truncated). The names may be incomplete (R-QPZ8A), so the warning about every session stays. With none known, or if they can't be read, the dialog shows only the warning.`

6. **`CONTRACT/tensorlake-hosts.md` `R-D008V` (confirmed with the maintainer — PR 1)**
   - **Current summary:**
     `The Suspend confirmation is titled **Suspend <host>?** with Cancel and Suspend in the footer; close, Escape and Cancel dismiss without suspending.`
   - **Planned new summary:**
     `The Suspend confirmation is titled **Suspend <host>?**, names the sessions Farhelm knows there, and has Cancel and Suspend in the footer; close, Escape and Cancel dismiss without suspending.`
   - **Current detail:** `Its explanation sits below the heading.`
   - **Planned new detail:**
     `Its explanation sits below the heading, keeping the warning about active or unchecked sessions. Whatever the sidebar's filter, the known session names follow R-8ZHNE's limits: at most five and a count of the rest (or more when truncated), possibly incomplete, and left out when none are known or they can't be read.`

7. **`CONTRACT/environments-containers.md` `R-0RC7R` (confirmed with the maintainer — PR 1)**
   - **Current summary:** `Host-level Delete container always destroys the whole container after its confirmation.`
   - **Planned new summary:**
     `Host-level Delete container always destroys the whole container after its confirmation, which names the sessions Farhelm knows there and warns that every session goes.`
   - **Planned new detail:**
     `The dialog names the container and says its files and sessions will be gone. Whatever the sidebar's filter, the known session names follow R-8ZHNE's limits: at most five and a count of the rest (or more when truncated), possibly incomplete (R-QPZ8A), so the warning about every session stays, and left out when none are known or they can't be read.`

8. **`CONTRACT/hosts-provisioning.md` `R-ZCG2R` (follows directly from settled behavior — PR 1 summary, PR 2 detail)**
   - **Current summary:**
     `Setup and uninstall planning show in the folded row; confirming expands the run once, the user may fold it, success folds the row and failure opens it.`
   - **Planned new summary (PR 1):**
     `Setup and uninstall planning show in the folded row; confirming expands the run once, the user may fold it, success folds the row (exceptions in R-7RRYK) and failure opens it.`
   - **Current detail sentence:** `Failure opens the row for the step and its reason.`
   - **Planned detail sentence (PR 2):**
     `Failure opens the row for its reason, shown on the step that failed or, when a check before the first step failed, on the run.`

9. **`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` `R-2TZ5M` (confirmed with the maintainer — PR 1)**
   - **Current summary:**
     `Live state may refuse a missing or unavailable target, the tab close chord's included while its close button is enabled. Question and request use the snapshot that admitted the press, except that the host removal question reads the host's connection phase and build as it opens.`
   - **Planned new summary:**
     `Live state may refuse a missing or unavailable target, the tab close chord's included while its close button is enabled. Question and request use the snapshot that admitted the press, except that the host removal question reads the host's connection phase and build as it opens, and the Hosts questions before deleting or suspending a sandbox or container name sessions read after the press.`
   - **Planned detail update:** Add after the paragraph on the host removal question:
     `The Hosts questions before deleting or suspending a sandbox or container also name the sessions a read after the press found (R-8ZHNE, R-0RC7R, R-D008V; Delete fills them in once the read settles per R-BW9DK). The question freezes those names with the rest (R-CYFE7). They claim no completeness and never narrow the target or the warning about every session.`

10. **`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` `R-BW9DK` (follows directly from the maintainer's decision —
    PR 1)**
    - **Current summary:**
      `The centered bulk Stop, Delete, Restart/Replace, Suspend and Stop and suspend questions can be reworded in place. So can a single session's Delete when its environment reconnects (R-P529B).`
    - **Planned new summary:**
      `The centered bulk Stop, Delete, Restart/Replace, Suspend and Stop and suspend questions can be reworded in place. So can a single session's Delete when its environment reconnects (R-P529B), and a host-level Delete sandbox or Delete container question once its known-sessions read settles.`
    - **Planned detail update:** Add after the sentence about a single session's Delete:
      `A host-level Delete sandbox or Delete container question also rewords once in place when its post-press session read settles (R-8ZHNE, R-0RC7R), replacing its checking line with the frozen session names (or dropping it) and releasing the hold on its Delete answer while keeping Cancel usable throughout.`

11. **`spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md` (`R-SMCM7`; record of the
    maintainer's decision — PR 1)**
    - **Current text:** No history entry records this decision.
    - **Planned addition to ``spec-lore/HISTORY.md`` (under ``## Maintainer-confirmed decisions``):**
      ``- 2026-12-29 (R-8ZHNE, R-D008V, R-0RC7R, R-NBDPZ): the maintainer chose to name a sandbox's or container's known sessions only in the Hosts questions before Delete and Suspend, read afresh on the click. Listing them in Hosts Details rows was declined. The warning that every session goes stays, because the list can be incomplete. Source: planning answer \``filtered-host-session-rename-refresh\`,
      plan \`hosts-panel-provisioning\`.`
    - **Planned addition to ``spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`` (under ``## Decisions``):**
      ``- 2026-12-29 (R-2TZ5M, R-BW9DK): follows from the same decision. The Hosts questions before deleting or suspending a sandbox or container name sessions read after the press, and the Delete question opens immediately and rewords once in place when that read settles so Cancel stays usable throughout. Source: planning answer \``filtered-host-session-rename-refresh\`,
      plan \`hosts-panel-provisioning\`.`

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No. No helm–supervisor wire messages, framing, hello, streams, or `PROTOCOL_VERSION`
  change.
- **`R-6D400` (terminal and agent host wire):** No. Touches neither `terminal-host` nor `agent-host`.
- **`R-RDJKN` (release site and web):** No. Changes nothing fetched from `get.farhelm.io` or `farhelm.io`, and nothing
  on the feedback endpoint.
- **`R-ZM4W8` (persisted state):** No. No database schema, migration, stored preference, file format, or default
  changes.
- **`R-QMPWJ` (running sessions):** No. Changes no running session path, launch format, or resume checkpoint.
- **`R-C5698` (installer and updater layout):** No. Changes nothing the installer writes, nothing the updater reads, and
  no Mac bundle layout.
- **Older/newer component formats or snapshot fixtures:** No wire/storage format changes; GUI golden fixtures are
  updated where rendered host scenes change (including `host_mac_update_app_refusal_setup`).
- **Survives restart / running sessions after update:** No.
- **Installer/updater layout, Mac bundle, release site:** No.
- **Agent CLI surface / terminal visibility:** No. `farhelm agent` CLI and agent replies are untouched; startup
  `BackendFailure`s remain typed so app-only SSH stdout excerpts stay excluded from logs and agent replies (`R-7WGKD`,
  `R-H3RQE`); failed session launches do not pass through `fail_action`, and the attach timeout text they share with it
  is unchanged (`R-0NTQR`).
- **Outbound connections, credentials, trust decisions, destructive actions:** No new outbound connections, credential
  flows, trust decisions, or destructive actions. Checked `CONTRACT/destructive-consent.md`,
  `CONTRACT/tensorlake-hosts.md`, and `CONTRACT/environments-containers.md` to confirm adding read-only
  `Known sessions:` lines to Delete and Suspend confirmations preserves all existing destruction/freeze warnings,
  non-skippable rules, and Cancel focus.
- **Per-harness or per-provider branches outside `AGENTS.md`, "Code rules":** No. Provider wording remains behind
  `HostKind::provider()` and `ProviderUi`; `ReachOutcome::MacDesktopApp` is a platform outcome, not a provider branch.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Yes. Environment Delete makes a
  short local helm read for its known-session line. Its question opens in the press and covers the window. Delete stays
  disabled until the read settles, and Cancel works throughout, so nothing overlaps. Suspend keeps the read it already
  makes. Row reveal and **Copy** are immediate.

### Execution-time review

Run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11)
and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed above that qualifies
under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (`plans/.agents/executing.md`,
step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

## Release note

No release note needed.
