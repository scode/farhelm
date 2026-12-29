# Polish Hosts panel diagnostics, upload progress, and menu states

Improve nine everyday clarity and feedback rough edges across the Hosts panel, host menus, Host settings, sidebar
attention/filter host naming, and remote host provisioning from the `user-experience-tweaks` effort: stop repeating
identical connection errors inside Hosts details, explain connected `Too new` hosts in details for keyboard and mouse
users, fix garbled failed-deletion lines and menu Retry advice, drop frozen tunnel retry countdowns, disambiguate hosts
that share a short name in attention rows and session filters, explain why busy host menu commands are greyed out,
explain held closes and show `Saving…` during Host settings saves, report live byte progress during slow remote binary
uploads, and give concrete Linux/macOS service-stop commands and multi-line steps when a host is too old to update in
place.

**Executor effort:** Medium — nine focused GUI and helm provisioning polish fixes organized into three bite-sized PRs
with targeted unit/GUI tests and golden refreshes, reusing existing surfaces (`HostSentence`,
`DialogFrame::footer_band`, `hosts::status::live`, `hosts::HOST_WORK_PENDING`, `StepView.message`, and
`capture_transfer_child`'s watch channel) with no wire, database schema, or protocol changes.

## Dependencies

This plan runs
`(after host-ssh-error-clarity.md, hosts-panel-provisioning.md, sandbox-environment-errors.md, session-errors-and-retry.md)`.
Wait for all four plans to land on `main` first:

- `host-ssh-error-clarity.md` reorders `ConnectionFailure.detail` (reason first, multi-line), updates
  `BackendFailure::rendered` vs `rendered_for_app`, and updates `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`,
  `crates/gui/farhelm-gui/src/hosts.rs`, `crates/gui/farhelm-gui/src/hosts/progress.rs`, and
  `crates/gui/farhelm-gui/src/session_list/attention.rs`.
- `hosts-panel-provisioning.md` unfolds attention-revealed host details in `crates/gui/farhelm-gui/src/hosts.rs`, adds
  Copy buttons to `RefusalDialog` and `progress::run_section`, and edits
  `crates/farhelm-helm/src/provisioning/service.rs`.
- `sandbox-environment-errors.md` wires `HostSentence::host_lines` into `crates/gui/farhelm-gui/src/hosts/refusal.rs`,
  `crates/gui/farhelm-gui/src/hosts/progress.rs`, and `crates/gui/farhelm-gui/src/hosts/identity/phase.rs` (including
  the failed-deletion reason line), which the multi-line below-floor recovery steps and failed-deletion fix depend on.
- `session-errors-and-retry.md` adds the shared Retry unavailable-reason helper across
  `crates/gui/farhelm-gui/src/hosts/offers.rs`, `crates/gui/farhelm-gui/src/hosts/menu.rs`, and
  `crates/gui/farhelm-gui/src/hosts/remedies.rs`, which PR 2 extends to the other busy host menu commands so Retry and
  the rest of the host menu share one reason path.

## Project identity and checkout check

This goal targets the GitHub repository `scode/farhelm`. It runs inside the checkout the executing session starts in,
which is the nearest Git worktree or Jujutsu workspace containing the session's working directory (a `.git` file counts
as well as a `.git` or `.jj` directory; never walk past the nearest checkout to an enclosing one).

Before doing anything else — and before running the resume protocol or writing any file, including the working log —
verify that at least one remote of that nearest checkout points at `scode/farhelm` (comparing host, owner, and
repository name across SSH and HTTPS URLs, with or without `.git`). If it does not, stop immediately, write nothing, and
report that this goal must start from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout and claiming the plan (`plans/.agents/executing.md`, "Executing one plan", steps
5–7), resolve this plan's working log by running `cargo xtask records path plan/hosts-panel-status-and-actions` from the
checkout root (`plans/.agents/outside-files.md`, "Files outside the repository"): `log.md` in the directory that command
prints is the working log (never create a log beside the checkout), and `notes/` beside it holds artifacts for later
claimers.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path. If `log.md` already exists or open
`plan/hosts-panel-status-and-actions/*` PRs exist on GitHub, read the entire working log, the open PRs, and any
`## Decisions` entries on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative for what was
pushed), and run step 7's fresh-context resume check before continuing rather than starting over. If neither exists,
this is a fresh start. Push records before every GitHub-mutating step per `plans/.agents/outside-files.md`, "When
records are pushed", and `plans/.agents/executing.md`, "Executing one plan", step 9.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because no-workhorse mode
  is explicitly chosen, if `scode-galaxy-brain` is already active when this run starts, this goal file is the express
  instruction to stop it before continuing.
- Same-model, same-effort sub-agents are allowed when independent work can finish sooner without costing quality, at
  your judgment. Concurrent writers that might conflict may run in separate Git worktrees or Jujutsu workspaces whose
  results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with explicit model
  and effort where supported, and use `$scode-harness-shellout` when a demanded model is not available as a native
  sub-agent type.
- The per-PR review gate keeps the exact model, effort, and charter demanded under `## Review gate` below
  (`gpt-6.3-astra` at `medium` reasoning effort, no skill), and any scope reassessment runs at your own model and
  effort.
- Every sub-agent required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of
  Blocked questions and delivery reports, the step 11 whole-stack spec-compliance review, and the step 11 holistic
  user-facing text review on `gemini-4-neon` at `high` effort via Antigravity) is exempt from any delegation restriction
  and is never routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` resource watchdog immediately after the resume protocol and before any delegation, and keep
it running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time so every harness runs the same file. Put the status file at
  `farhelm-plan-hosts-panel-status-and-actions-watchdog.json` in the parent directory of the executing checkout (derived
  per `scode-build-goal`, "Placing the files": walk up from `$PWD` to the outermost `.git`/`.jj` checkout without
  resolving symlinks and ignoring a home-directory dotfiles checkout, then take its parent directory) — never inside the
  `plan/hosts-panel-status-and-actions` record directory (`plans/.agents/outside-files.md`, "Files outside the
  repository").
- **Watched paths and thresholds:** Pass `--status <file>` and `--interval 60`, with a separate `--path` for: the root
  of the checkout the executing session runs in, the user's home directory, the system temporary directory, the
  directory holding the status file, your session's scratch directory (`AGENTS.md`, "Agent scratch space"), and any
  worktree or build directory created on another filesystem (restart the sampler with it added; a removed path is
  measured at its nearest existing parent). Keep the script's default alert levels (a filesystem under 5 GiB free, or
  under a quarter of its size for volumes smaller than 20 GiB, or under 10% free while also under 20 GiB; memory,
  including any cgroup limit, under 10% available while also under 4 GiB).
- **Verification (every session before starting real monitors):** Prove delivery on fresh throwaway status files in your
  scratch directory with `--interval 5` using the same mechanism as the real monitors: `--synthetic-alert` delivers an
  `ALERT`, killing the test sampler via the `pid` in its status file reports an exit, and `--stall-after 2` watched by
  an observer armed first delivers `STALE` within two sample intervals of the missed sample. Stop all throwaway runs
  afterward.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: whenever either expires or restarts, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Load `skillette` and arm `watchdog observe --status <file> --exit-on-event` first, then
  `watchdog sample --status <file> --path <dir>...`, as two separate runs via `skillette-codex-wake-on-exit`, then run
  `watchdog check --status <file>`. On an observer exit 10 callback, acknowledge it and arm a fresh observer; on
  `STALE`, also stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, arm a new sampler,
  and run `watchdog check --status <file>`. Ignore callbacks from runs this session did not arm. (`codex exec` uses the
  fallback below.)
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop launching
  new sub-agents, remove run-owned worktrees and build caches, wait for or stop the sub-agent most likely responsible,
  and resume launches only once `check` passes again. On `STALE`, `ERROR`, a monitor exit, or an unreadable source,
  pause launches until monitoring is restored (stopping any hung sampler first so two never write the same status file)
  and `check` passes. Log unrecoverable shortages or repeated monitor failures as blockers. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither mechanism or verification fails, record that in `log.md`, run
  `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries (never
  poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and launches pause until
  `deno` is available. Record monitor handles, watched paths, and delivery mechanism in `log.md` and handoff notes. On
  resume, if the status file's heartbeat is still fresh, stop the earlier session's monitors (via logged handles or the
  `pid` in the status file) before starting yours, and run `check` before the first launch. Stop all owned monitors when
  closing the plan (`plans/.agents/executing.md`, "Executing one plan", step 12).

## Goal, requirement sources, and acceptance criteria

### Requirement sources

1. **User request and settled UX findings:** Resolve these nine verified open findings from
   `efforts/user-experience-tweaks/` (two other initially grouped findings — `host-update-omits-sessions-survive.md` and
   `take-over-advice-names-open-dialog.md` — were verified already fixed on `main` in PRs #7012, #7146, and #7011 and
   are excluded from this plan):
   1. `hosts-details-repeat-the-same-error.md` — Do not repeat the same connection error text under
      `"Last connection error"` and again in the phase evidence line below it on an unreachable or retrying host row.
   2. `too-new-host-help-hover-only.md` — Show both versions and the update remedy in Hosts details for a connected
      `Too new` host so keyboard and mouse users alike can read what `Too new` means without mouse hover.
   3. `failed-deletion-line-garbles-its-reason.md` — Remove `"Click Retry to try again"` from the failed-deletion
      evidence lead so `: <reason>` directly follows the failure summary, and word the remedy line as
      `"Choose Retry from this host's menu to try deleting it again."`.
   4. `tunnel-retry-seconds-never-count-down.md` — Replace the frozen `"Tunnels failed (retrying in <N>s): "` wording in
      Hosts details with `"Tunnels failed (retrying): "` so the UI never displays a static countdown that never ticks.
   5. `same-short-name-hosts-indistinguishable.md` — When two or more listed hosts share a short name, show their full
      display name instead of the colliding short name in the sidebar attention list (and its working progress hover
      card), the session-list host filter chip, and the filtered empty-list sentence.
   6. `busy-host-menu-greys-without-reason.md` — Explain why busy host menu commands are greyed out (in both their
      visible description line and hover help) instead of keeping their idle descriptions while unavailable.
   7. `host-settings-close-dead-during-save.md` — Show `"Waiting for the save to finish…"` in the Host settings footer
      when Close, `×`, or Escape is held by an in-flight save, and label Destination and Alias **Save** buttons
      `"Saving…"` while saving.
   8. `host-upload-shows-no-amount.md` — Report received and total byte counts at a bounded rate in the running remote
      binary upload step's message, and display a running step's progress text in the open Hosts row and in the progress
      hover card.
   9. `old-host-cleanup-names-no-command.md` — Rewrite the below-upgrade-floor manual recovery refusal onto separate
      numbered lines, replace `"upgrade floor"` with `"oldest version this Farhelm can update from"`, and include the
      concrete Linux (`systemctl --user disable --now farhelm-supervisor.service`) and macOS
      (`launchctl bootout "user/$(id -u)/io.farhelm.supervisor"`) commands for stopping a Farhelm-managed supervisor
      service.

2. **Binding repository constraints:**
   - Product parts: `CONTRACT/global.md` (`R-0GZCQ`, `R-AXJCJ`, `R-KJ5VF`, `R-BN9KY`, `R-CZJE4`), `CONTRACT/hosts-ui.md`
     (`R-NBDPZ`, `R-QSNZS`, `R-15A3P`, `R-0JGEP`, `R-CM77P`, `R-1JGF5`, `R-S21X7`, `R-3YMM2`, `R-6KH77`, `R-XXTAK`,
     `R-M37S7`, `R-J1X1F`, `R-TSR6T`), `CONTRACT/hosts-connection.md` (`R-FNM4N`, `R-H3RQE`, `R-0380F`, `R-G048R`,
     `R-Z97BQ`, `R-SD8RV`, `R-G8CKR`, `R-FDMZZ`, `R-48RSY`, `R-RKE1Q`), `CONTRACT/hosts-provisioning.md` (`R-CTVMY`,
     `R-KFY6N`, `R-AZHTV`, `R-77V0C`, `R-ZCG2R`), `CONTRACT/hosts-supported-setup.md` (`R-24ZQJ`, `R-8P7CR`),
     `CONTRACT/session-list.md` (`R-57D90`, `R-S7722`), `CONTRACT/environments-sandbox-sessions.md` (`R-4S0RT`),
     `CONTRACT/host-operation-waits.md` (`R-F39XV`, `R-AHFM9`, `R-1QVQG`), `CONTRACT/keyboard-focus.md` (`R-2805S`,
     `R-R6TZG`, `R-AMCX3`), `CONTRACT/launcher-flow.md` (`R-X9EF2`, `R-ETMN8`), `CONTRACT/security.md` (`R-07RYQ`,
     `R-4MRGE`), and `CONTRACT/desktop-chrome-and-ui.md` (`R-4J7VJ`).
   - Module specs: `INTERNALS.md` (`R-48XTJ`, `R-F64VS`, `R-SMCM7`), `crates/gui/farhelm-gui/src/hosts/CONTRACT.md`
     (`R-PJQMQ`), `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (`R-VJ0D4`, `R-EZSBF`),
     `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-DBKX9`, `R-KB711`),
     `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-7P3DR`), `crates/gui/farhelm-gui/src/components/CONTRACT.md`
     (`R-BHA03`, `R-N9C6S`, `R-V21EK`, `R-43P5B`, `R-SCPF4`, `R-73S9R`, `R-95RYK`), `crates/farhelm-helm/INTERNALS.md`
     (`R-3FF5Q`), `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-T6BVF`, `R-7WGKD`, `R-KXYW8`, `R-2S9FC`,
     `R-GR876`, `R-JSRGA`), `crates/farhelm-helm/src/provisioning/INTERNALS.md` (`R-6TQR6`, `R-R0Y41`, `R-F5RFS`), and
     `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-S6T33`).
   - `AGENTS.md`, "Code rules" (`R-48XTJ`: exhaustive dispatch on host kind and provider kind), "Conventional Commits",
     "Changelog fragments", "TODO.md and FLAKES.md", and "Tests and validation".
   - `.agents/spec-compliance-review.md`, "Short UI operations", `.agents/test-authoring.md`,
     `.agents/test-evidence.md`, and `.agents/validation.md`.
   - `website/AGENTS.md`, "Regular changes do not edit docs pages": never edit `website/src/content/docs/` or
     `scripts/docs-shots/`; add a factual note under `website/docs-notes.d/` only if a subtle gotcha would otherwise be
     missed from the diff and `CONTRACT/`.
   - `efforts/AGENTS.md` and `plans/.agents/planning.md`: this is an ordinary code plan — leave
     `efforts/user-experience-tweaks.md` untouched (`Status:`, direction, existing decisions, `## Review of ...`, and
     new TODOs belong to plan review). Remove each resolved finding file under `efforts/user-experience-tweaks/` and its
     entry (updating section counts) in `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it, and
     reassess the effort in the delivery report.

3. **Decisions already made (do not silently reverse):**
   - **Drop the frozen tunnel retry seconds rather than adding a wire timestamp:** Replacing
     `"retrying in {delay_secs}s"` with `"retrying"` matches `tunnel_warning` and `"Unreachable, retrying"`, avoids a
     wire-format change on `TunnelState`, and avoids waking Hosts every second on the shared clock for background tunnel
     backoff.
   - **Keep `StatusMark` non-focusable:** Solve `too-new-host-help-hover-only` by adding the version/update remedy to
     Hosts details (`phase::remedy`, reusing `phase::hover`), rather than making every `StatusMark` a keyboard tab stop.
   - **Leave narrow 56px host rail avatars on short names (`R-XXTAK`):** Disambiguate colliding short names in the
     sidebar attention list, progress hover card, session-list host filter chip, and filtered empty sentence where there
     is room to read the full name and where one-click Update buttons sit.
   - **Show upload byte progress on the running step (open row and progress hover card), not on the narrow folded inline
     status (`R-0JGEP`, `R-ZCG2R`):** Setup rows already expand to show the running step's `message`, and adding
     `StepStatus::Running` to `Surface::Card::lines` puts the amount in the hover card for folded Update and Setup rows
     (and attention working rows) without clipping it off a narrow one-line status strip or churning its accessible name
     every two seconds.
   - **No extra SSH `inspect` probe for below-floor refusal:** `upgrade_floor_refusal` runs from `probe` before
     `inspect`, so include both the Linux systemd and macOS `user/<uid>` launchd commands for Farhelm-managed setups
     directly in the refusal rather than adding an extra remote round trip.
   - **Keep Host settings close modal during saves (`R-VJ0D4`, `R-DBKX9`, Short UI operations):** Explain the held close
     in the footer instead of allowing early close during a save.
   - **Execution and review mode:** Explicit no-workhorse mode, with Option 4 (single fresh-context agent with the
     general charter on `gpt-6.3-astra` at `medium` reasoning effort, no skill) as the per-PR review gate unless
     overridden in `## Decisions`.

### Acceptance criteria

1. **No duplicate connection error in Hosts details (`hosts-details-repeat-the-same-error.md`):**
   - Pass `failure_shown: bool` (true whenever `HostsPanel::row` in `crates/gui/farhelm-gui/src/hosts.rs` actually draws
     `"Last connection error"`, i.e., `(self.details || chosen) && host.connection_failure.is_some()`) into
     `phase::detail_lines` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`) — no brittle substring matching
     against multi-line `ConnectionFailure.detail` (after `host-ssh-error-clarity.md`, `last_error` is single-line while
     `detail` can span lines, and `HostActor::publish_refresh` replaces `connection_failure` atomically with every
     non-`Connecting` state).
   - When `failure_shown` is true:
     - for `HostStateView::Unreachable { .. }`, omit the duplicate evidence line (including for the local no-supervisor
       host under `R-PJQMQ`) while keeping any remedy line from `phase::remedy` (including local-supervisor reopen
       advice and `RemoteSupervisorStopped`'s Update advice from `host-ssh-error-clarity.md`);
     - for `HostStateView::Connecting { attempt, stage, last_error: Some(_) }`, keep `"Attempt {attempt}: {progress}"`
       and drop only the redundant `" (last error: …)"` suffix (`R-FNM4N`).
   - When `failure_shown` is false (for example after a helm restart when `connection_failure` is `None`), continue
     showing `last_error` in `detail_lines` as today.
   - Leave `phase::connection_line` (progress hover card) and `phase::evidence` (unavailable session card) unchanged so
     surfaces without `"Last connection error"` keep their full diagnostics.
   - Test with a multi-line `ConnectionFailure.detail` (matching `host-ssh-error-clarity.md`'s landed format) and with
     Details on for the local no-supervisor host (keeping
     `the_local_host_without_a_supervisor_opens_its_row_to_say_what_to_do` with Details off passing).

2. **Connected `Too new` hosts explained in Hosts details (`too-new-host-help-hover-only.md`):**
   - In `phase::remedy` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`), for
     `HostStateView::Connected { newer_version: true, .. }`, return `Some(hover(line, &host.state))` so the detail
     remedy reuses the exact version comparison (`build_version` as host text and `farhelm_proto::BUILD_VERSION`) and
     `"Update Farhelm on this machine."` advice without duplicating the sentence (`session_pane/unavailable.rs` never
     calls `phase::remedy` for a connected host).
   - Ordinary `Connected { newer_version: false, .. }` hosts continue returning `None`. Keep `StatusMark` non-focusable
     and keep the existing hover text (`R-15A3P`).

3. **Clean failed-deletion evidence and menu-accurate Retry remedy (`failed-deletion-line-garbles-its-reason.md`):**
   - In `ProviderUi::deleting_detail` (`crates/gui/farhelm-gui/src/environment_ui.rs`), remove
     `" Click Retry to try again"` from both `Tensorlake` and `Podman` `failed = true` strings so `host_evidence`
     appends `: <reason>` directly after the failure summary (keeping `sandbox-environment-errors.md`'s `.host_lines`
     rendering intact).
   - In `phase::remedy` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`), word
     `HostStateView::Deleting { failure: Some(_) }` as `"Choose Retry from this host's menu to try deleting it again."`
     (matching `Retired`).

4. **No frozen tunnel retry countdown (`tunnel-retry-seconds-never-count-down.md`):**
   - In `phase::tunnel_lines` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`), render
     `TunnelState::Retrying { reason: Some(reason), .. }` as `"Tunnels failed (retrying): "` followed by `reason`
     (matching `tunnel_warning`'s `"tunnels failed, retrying"`), leaving `TunnelState` unchanged on the wire and keeping
     `R-S6T33`'s backoff loop in `crates/farhelm-helm/src/tensorlake/tunnels.rs` untouched.

5. **Disambiguate hosts sharing a short name (`same-short-name-hosts-indistinguishable.md`):**
   - In `crates/gui/farhelm-gui/src/hosts/identity.rs`, generalize `label` to accept a closure or computed `HostText`
     (instead of a plain `fn(&HostView) -> HostText` pointer) and add `distinct_name_among` and `attention_name_among`:
     when any other listed host (`other.id != host.id`) produces the same `short_name` text as `host`, return
     `display_name(host)` for `host` instead of `short_name(host)` (preserving `R-0380F`: `short_name` itself still
     comes from that host alone). Unaliased session-owned environments keep `<recipe> sandbox · <suffix>` /
     `<recipe> container on <place> · <suffix>` (`R-3YMM2`).
   - Wire `attention_name_among` into `crates/gui/farhelm-gui/src/session_list/attention.rs` (both `Row` display and
     `RowLayoutKey.name`, so adding or removing a colliding host updates `LayoutKey` cleanly under `R-M37S7`) and
     `crates/gui/farhelm-gui/src/hosts/progress/card.rs` (card title).
   - Wire `distinct_name_among` into `crates/gui/farhelm-gui/src/session_list/filters.rs` (`chip` and `empty_state`,
     using `collections.ordered::<HostView>()`). Leave narrow 56px rail avatars on `short_name` (`R-XXTAK`).
   - Update the stale comment on `crates/gui/farhelm-gui/src/session_list/row.rs::short_name` (which currently claims no
     two surfaces name one host differently).
   - Add `"R-57D90"` and `"R-S7722"` to `implements_rules` in `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` so edits to
     `hosts/identity.rs` route the session-list filter chip and empty-list rules it decides.

6. **Busy host menu items explain why they are greyed out (`busy-host-menu-greys-without-reason.md`):**
   - Leave `Offers` and `offers()` (`crates/gui/farhelm-gui/src/hosts/offers.rs`) unchanged so existing test call sites
     stay untouched. Do not add a new `BusyReason` enum or `lifecycle_busy_reason`.
   - Build on the shared Retry unavailable-reason helper landed by `session-errors-and-retry.md` with one compact
     host-busy-reason helper returning `Option<&'static str>`:
     - when `hosts::status::live(progress, in_flight)` reports an active `Activity`: `Activity::Setup` ->
       `"Available when setup finishes"`, `Activity::Update` -> `"Available when the update finishes"`,
       `Activity::Uninstall` -> `"Available when uninstall finishes"`;
     - otherwise, when a provisioning run is active or host work is in flight (`in_flight.is_some()` or
       `run_active(progress)`): reuse `hosts::HOST_WORK_PENDING` (`"Wait for the current work on this host to finish"`),
       matching `settings_button`, Sign in, and Adopt.
     - Retry keeps its explicit `retry_probe == Some(RetryProbe::Running)` reason from `session-errors-and-retry.md`
       alongside this shared host-busy reason so Retry and the rest of the menu never have competing reason logic.
   - In `crates/gui/farhelm-gui/src/hosts/menu.rs`, whenever a command is disabled by that host-busy reason, display
     that reason as both its `.description(...)` and `HoverHelp::tooltip(...)` (with `.help_covers_line()` per `R-95RYK`
     so screen readers do not repeat it). Keep `LaunchHold` unchanged when only a session launch holds an
     otherwise-enabled command (`R-X9EF2`, `R-ETMN8`), keep `Update::Greyed`'s platform update wording (`R-TSR6T`), and
     keep `Remove` enabled during `can_remove_during_setup_sign_in` (`R-RKE1Q`).
   - Honor `R-2805S`: because changing an item's visible description changes `MenuFace`, `HostMenu::unchanged` closes an
     open menu if host work starts or finishes underneath it (matching `session_list/menu.rs`), while a session launch
     greying commands without changing descriptions still leaves the menu open. Keep the existing test name
     `a_new_build_a_lost_connection_or_a_greyed_command_leaves_the_menu_as_it_was` (covering new build, lost connection,
     and a session launch greying commands) and add a new test verifying that host work starting/finishing closes an
     open host menu (updating `R-2805S`'s `enforced_by` citation if adding the new test).

7. **Host settings explains held close and shows `Saving…` (`host-settings-close-dead-during-save.md`):**
   - In `crates/gui/farhelm-gui/src/hosts/settings.rs`:
     - In `field_row`, label the `Field::Destination` and `Field::Alias` **Save** button `"Saving…"` while `saving` is
       true and `"Save"` otherwise (keeping `"Save"` while `signing_in` waits for SSH sign-in, matching `R-VJ0D4`), with
       `.accessible_name("Save")` and `.busy(saving || signing_in)` (`R-7P3DR`, matching Checkouts' Save button).
     - Track held closes with one `close_held: bool` field on `HostSettingsDialog` (no separate screen-reader-only
       announcement key): set it where `dismissed` returns `Dismissal::Stay` for a save (`saving && !choosing`), clear
       it automatically once `!saving`, and show a non-interactive `"Waiting for the save to finish…"` status row via
       `DialogFrame::footer_band` (`Role::Status`, `Live::Polite`, revealing the band when first shown, with no extra
       scroll stop per `R-73S9R`) whenever
       `(self.close_held && saving) || self.waiting_close.as_ref().is_some_and(|mark| !focus::has_moved_on(mark, cx))`
       (covering both ordinary saves and remembered switch/icon closes until no save holds the dialog or a remembered
       close is cancelled). The dialog redraws when either hold is set (`dismissed` sets `waiting_close` without
       notifying today) and when later input cancels a remembered close, so the line never outlives the close it
       describes.

8. **Remote binary upload shows live byte progress (`host-upload-shows-no-amount.md`):**
   - In `crates/farhelm-helm/src/provisioning/backend.rs`, define
     `pub(crate) type TransferProgress = tokio::sync::watch::Sender<Option<(u64, u64)>>;` (a watch sender carrying
     `Option<(u64, u64)>` for `(received_bytes, total_bytes)`) and add a default method `upload_path_with_progress` on
     `ProvisioningBackend` (defaulting to `upload_path` so fake/test/e2e/offline backends remain unchanged). Implement
     it on `SystemBackend` to thread `Option<TransferProgress>` through `upload_source` -> `remote_put` -> `upload` ->
     `capture_transfer_child`.
   - In `capture_transfer_child`, whenever `bytes > observed_bytes && bytes <= source_bytes`, update `observed_bytes`,
     renew `deadline` (`R-6TQR6`, `R-AZHTV`, `R-77V0C`), and send `Some((observed_bytes, source_bytes))` on the optional
     watch sender (naturally bounded by the existing 2-second `TRANSFER_PROGRESS_POLL`; never send before the file
     exists and grows). Never pass a progress sender to `install_bytes` / `install_bytes_checked` (`R-JSRGA`, `R-7WGKD`)
     or from the snapshot preparer's `execute_install_action` (which has no host run or step).
   - In `crates/farhelm-helm/src/provisioning/service.rs`, wire `upload_path_with_progress` for
     `ProvisioningAction::UploadPayload` inside `execute_actions`: create a `tokio::sync::watch::channel(None)`, select
     between the upload future and `progress_rx.changed()` in the same task running the step, format received/total
     bytes in matching binary units via one small helm helper (for example `"12.4 of 48.2 MiB"` or `"512 of 900 KiB"`),
     and whenever the formatted string changes call `self.set_step(host, index, StepStatus::Running, Some(text)).await`
     (which updates under `self.memory.lock().await` and bumps the fleet feed per `R-3FF5Q`). Because the task drops
     `progress_rx` and calls the terminal `set_step` / `fail_action` sequentially after the action finishes, reports
     always apply in order and no late report can ever overwrite a finished step.
   - In `crates/gui/farhelm-gui/src/hosts/progress.rs`, keep `Surface::Panel` showing a running step's `message` and
     update `Surface::Card::lines` to include `StepStatus::Running` alongside `Degraded` and `Failed` (`R-CM77P`), so
     the running upload amount (and `"Downloading Farhelm"` / environment build messages) appears in both open Hosts
     rows and progress hover cards. Leave `progress::status_mark` (`R-0JGEP`, `R-ZCG2R`) and `attention.rs`'s
     `LayoutKey` (`R-M37S7`, `R-J1X1F`) unchanged.

9. **Actionable multi-line below-floor manual cleanup steps (`old-host-cleanup-names-no-command.md`):**
   - In `crates/farhelm-helm/src/provisioning/service.rs`, update `upgrade_floor_refusal` (citing `R-KXYW8` and
     `R-KFY6N` in comments rather than restating them) to:
     - replace `"older than this helm's upgrade floor of {floor}"` with plain wording naming `{floor}` as the oldest
       version this Farhelm can update from;
     - format the manual recovery steps on separate numbered lines (`\n`) so `RefusalDialog` and `progress::run_section`
       (which use `HostSentence::host_lines` after `sandbox-environment-errors.md`) display them as readable lines and
       Copy copies them cleanly, while `peer_text` on every host value still escapes line breaks so a host can never
       forge an extra numbered step (`R-07RYQ`, `R-4MRGE`);
     - in step 1 (stop the supervisor service), include concrete commands worded for hosts Farhelm set up: on Linux
       `systemctl --user disable --now farhelm-supervisor.service` (using `crate::units::SUPERVISOR_UNIT_NAME`) and on
       macOS `launchctl bootout "user/$(id -u)/io.farhelm.supervisor"` (targeting `user/<uid>`, never `gui/<uid>`, per
       `R-KXYW8`, `R-24ZQJ`, `R-8P7CR`; optionally sharing the launchd label constant beside `SUPERVISOR_UNIT_NAME`);
     - keep the exact probed executable path, the shared/custom binary directory guard, optional data directory handling
       (leaving unknown data directories unknown), and the final remove-and-add step (`R-KFY6N`, `R-T6BVF`).
   - At confirmation re-check (`service.rs`), separate the prefix from `refusal` with `\n`, and verify (updating
     `BackendFailure::rendered` in `crates/farhelm-helm/src/provisioning/backend.rs` if `host-ssh-error-clarity.md` did
     not already fold `context` line breaks) that `BackendFailure::rendered` folds line breaks in `context` to spaces
     for single-line logs while `BackendFailure::rendered_for_app` preserves them for the app; add a test covering both
     renderings of this confirmation refusal.
   - Update the existing confirmation-check assertion on `"upgrade floor"` in `crates/farhelm-helm/src/provisioning.rs`
     and update the hard-coded refusal fixture in `crates/gui/farhelm-gui/src/goldens/hosts.rs`
     (`host_update_refusal_setup`) to the new multi-line text.

10. **Bookkeeping and spec compliance:**
    - Update the routine spec rules and manifest pins listed under `## Spec compliance` (`### Must change`) in the PR
      whose code changes that behavior, and update `enforced_by` test citations on modified rules where new tests are
      added.
    - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its entry (and decrement its section
      count) in `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.
    - Remove this plan's `TODO.md` entry in PR 3 (the last code PR).
    - Add a changelog fragment under `releasing/changelog.d/` in every user-facing PR (`AGENTS.md`, "Changelog
      fragments").
    - Leave `efforts/user-experience-tweaks.md` untouched for plan review, and leave `website/src/content/docs/` and
      `scripts/docs-shots/` untouched.

## Implementation outline

### Existing mechanisms reused or generalized

- **`phase::detail_lines` and `phase::remedy` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`):** Pass one
  `failure_shown: bool` into `detail_lines` instead of duplicating failure-matching logic or fragile substring checks,
  and reuse `phase::hover` directly in `phase::remedy` for connected `Too new` hosts.
- **`ProviderUi::deleting_detail` (`crates/gui/farhelm-gui/src/environment_ui.rs`):** Keep provider-specific deletion
  wording in the single exhaustive `ProviderUi` module (`R-48XTJ`).
- **`hosts::identity::short_name` / `attention_name` (`crates/gui/farhelm-gui/src/hosts/identity.rs`):** Generalize
  `label` and add thin list-aware wrappers (`distinct_name_among`, `attention_name_among`) over existing `short_name`
  and `display_name` rather than duplicating collision checks in `attention.rs`, `progress/card.rs`, and `filters.rs`.
- **`hosts::status::live`, `hosts::HOST_WORK_PENDING`, and `session-errors-and-retry.md`'s shared Retry helper
  (`crates/gui/farhelm-gui/src/hosts/menu.rs`, `offers.rs`, `remedies.rs`):** Reuse the existing activity mapping and
  busy wording and extend the queued Retry helper rather than introducing a parallel `BusyReason` enum or modifying
  `Offers`.
- **`DialogFrame::footer_band` and Checkouts' Save button (`crates/gui/farhelm-gui/src/hosts/settings.rs`):** Render
  `"Waiting for the save to finish…"` in the existing footer band slot (with `Role::Status` and `Live::Polite`, no new
  scroll stop) driven by one `close_held: bool` plus an uncancelled `self.waiting_close` (`!focus::has_moved_on`), and
  match Checkouts' Save button (`"Saving…"`, `.accessible_name("Save")`, `.busy(...)`).
- **`capture_transfer_child`, `tokio::sync::watch`, `set_step`, and `StepView.message`
  (`crates/farhelm-helm/src/provisioning/backend.rs`, `service.rs`, `hosts/progress.rs`):** Reuse the existing 2-second
  remote `stat` polling loop, watch-channel transport, `set_step` (with its `R-3FF5Q` feed bump), and existing
  `StepView.message` field (already used for `"Downloading Farhelm"` in `prepare_payloads`), requiring zero wire or
  protocol changes.
- **`crate::units::SUPERVISOR_UNIT_NAME` and `HostSentence::host_lines`:** Reuse the canonical systemd unit constant
  (and `user/<uid>/io.farhelm.supervisor` per `R-KXYW8`) and the multi-line host text renderer landed by
  `sandbox-environment-errors.md`.

### Planned PR stack (3 bite-sized draft PRs)

1. **PR 1 (`plan/hosts-panel-status-and-actions/01-hosts-details-and-naming`) — Hosts details diagnostics and colliding
   short-name disambiguation**
   - `crates/gui/farhelm-gui/src/hosts.rs` and `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`:
     - Pass `failure_shown: bool` (`(self.details || chosen) && host.connection_failure.is_some()`) into
       `phase::detail_lines`. When `failure_shown` is true, omit the duplicate `Unreachable` evidence line (including
       for the local no-supervisor host under `R-PJQMQ`) and strip the redundant ` (last error: …)` tail on `Connecting`
       while keeping `"Attempt N: <progress>"` (`R-FNM4N`), all remedies, and unchanged `connection_line`/`evidence` for
       surfaces without `"Last connection error"`.
     - Add the connected `newer_version: true` arm to `phase::remedy` returning `Some(hover(line, &host.state))`.
     - Update `phase::remedy` for `HostStateView::Deleting { failure: Some(_) }` to
       `"Choose Retry from this host's menu to try deleting it again."`.
     - Update `phase::tunnel_lines` to show `"Tunnels failed (retrying): "` instead of
       `"Tunnels failed (retrying in {delay_secs}s): "`.
   - `crates/gui/farhelm-gui/src/environment_ui.rs`: remove `" Click Retry to try again"` from
     `ProviderUi::deleting_detail(true)` for both `Tensorlake` and `Podman`.
   - `crates/gui/farhelm-gui/src/hosts/identity.rs`, `crates/gui/farhelm-gui/src/session_list/attention.rs`,
     `crates/gui/farhelm-gui/src/hosts/progress/card.rs`, `crates/gui/farhelm-gui/src/session_list/filters.rs`, and
     `crates/gui/farhelm-gui/src/session_list/row.rs`: generalize `label`, add `distinct_name_among` and
     `attention_name_among`, wire them into attention rows (including `RowLayoutKey.name`), the progress hover card
     title, the host filter chip, and the filtered empty-list sentence, and update the stale comment on
     `session_list/row.rs::short_name`.
   - Spec & manifest updates: `CONTRACT/hosts-ui.md` (`R-15A3P`, `R-6KH77`), `CONTRACT/session-list.md` (`R-57D90`,
     `R-S7722`), and `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` (`R-PJQMQ` detail and adding `"R-57D90"`,
     `"R-S7722"` to `implements_rules`) per `### Must change`.
   - Documentation pass & tests: update stale doc comments in `phase.rs` (`tunnel_lines`, `remedy`, `detail_lines`),
     `environment_ui.rs` (`deleting_detail`), `identity.rs`, `attention.rs`, `filters.rs`, and `session_list/row.rs`;
     update/add unit and GUI tests in `hosts/identity/phase/tests.rs`, `hosts/identity/tests.rs`,
     `hosts/environment_tests.rs`, `hosts/tests.rs` (including multi-line `ConnectionFailure.detail` and local-host
     Details-on coverage for `R-PJQMQ`), `session_list/attention/tests.rs`, `session_list/filters/tests.rs`, and
     `hosts/progress/card/tests.rs`; refresh any affected GUI goldens.
   - Bookkeeping: delete `hosts-details-repeat-the-same-error.md`, `too-new-host-help-hover-only.md`,
     `failed-deletion-line-garbles-its-reason.md`, `tunnel-retry-seconds-never-count-down.md`, and
     `same-short-name-hosts-indistinguishable.md` from `efforts/user-experience-tweaks/`, remove their bullets and
     decrement counts (**Host setup and connections** by 3, **Keyboard and accessibility** by 1, **Tunnels** by 1) in
     `efforts/user-experience-tweaks/INDEX.md`, and add a changelog fragment under `releasing/changelog.d/`.

2. **PR 2 (`plan/hosts-panel-status-and-actions/02-host-menu-reasons-and-settings-close`) — Busy host menu reasons and
   Host settings close-during-save feedback**
   - `crates/gui/farhelm-gui/src/hosts/menu.rs`, `crates/gui/farhelm-gui/src/hosts/remedies.rs` /
     `crates/gui/farhelm-gui/src/hosts/offers.rs`:
     - Leave `Offers` and `offers()` untouched. Add one host-busy-reason helper returning `Option<&'static str>` using
       `hosts::status::live(progress, in_flight)` (`"Available when setup finishes"`,
       `"Available when the update finishes"`, `"Available when uninstall finishes"`) and falling back to
       `hosts::HOST_WORK_PENDING` when a run is active or work is in flight, unified with
       `session-errors-and-retry.md`'s shared Retry unavailable-reason helper.
     - Replace the visible description and hover tooltip (with `.help_covers_line()`, `R-95RYK`) of busy-disabled host
       menu items with that reason while keeping `LaunchHold` unchanged when only a session launch holds an item
       (`R-X9EF2`, `R-ETMN8`), keeping `Update::Greyed`'s platform update wording (`R-TSR6T`), and keeping `Remove`
       enabled during `can_remove_during_setup_sign_in` (`R-RKE1Q`).
   - `crates/gui/farhelm-gui/src/hosts/settings.rs`:
     - Show `"Saving…"` on Destination and Alias **Save** buttons while `saving` is true (keeping `"Save"` while
       `signing_in`), with `.accessible_name("Save")` and `.busy(saving || signing_in)` (`R-7P3DR`).
     - Track `close_held: bool` (set where `dismissed` returns `Dismissal::Stay` for `saving && !choosing`, cleared
       automatically when `!saving`) and show `"Waiting for the save to finish…"` in `DialogFrame::footer_band`
       (`Role::Status`, `Live::Polite`, revealing on first draw) whenever
       `(self.close_held && saving) || self.waiting_close.as_ref().is_some_and(|mark| !focus::has_moved_on(mark, cx))`,
       redrawing when either hold is set and when later input cancels a remembered close.
   - Spec updates: `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (`R-VJ0D4`) per `### Must change`, plus updating
     `R-2805S`'s `enforced_by` in `CONTRACT/keyboard-focus.md` when adding the host-work menu-close test.
   - Documentation pass & tests: update doc comments in `menu.rs`, `remedies.rs`/`offers.rs`, and `settings.rs`; update
     `hosts/menu/tests.rs::a_new_build_a_lost_connection_or_a_greyed_command_leaves_the_menu_as_it_was` (keeping its
     exact test name for `R-2805S`) to verify a session launch greying commands leaves the menu open while adding tests
     that busy host menu items explain why they are unavailable (for setup/update/uninstall and generic in-flight host
     work) and that starting/finishing host work closes an open menu (`R-2805S`); add tests in `hosts/settings/tests.rs`
     verifying `"Saving…"` (with accessible name `"Save"`) on Destination/Alias Save and
     `"Waiting for the save to finish…"` when Close, `×`, or Escape is pressed during an in-flight save (including from
     another section) or remembered switch/icon save, its automatic clearing on settle, and its going at once, while the
     save is still out, when later input cancels a remembered close (beside `input_after_a_waiting_close_cancels_it`,
     and for input that changes no page, as in `selecting_permission_help_cancels_a_waiting_close_without_toggling`);
     refresh any affected GUI goldens.
   - Bookkeeping: delete `busy-host-menu-greys-without-reason.md` and `host-settings-close-dead-during-save.md` from
     `efforts/user-experience-tweaks/`, remove their bullets and decrement **Host setup and connections** by 2 in
     `efforts/user-experience-tweaks/INDEX.md`, and add a changelog fragment under `releasing/changelog.d/`.

3. **PR 3 (`plan/hosts-panel-status-and-actions/03-upload-progress-and-old-host-cleanup`) — Remote binary upload byte
   progress and multi-line below-floor recovery steps**
   - `crates/farhelm-helm/src/provisioning/backend.rs`, `crates/farhelm-helm/src/provisioning/installation.rs`, and
     `crates/farhelm-helm/src/provisioning/service.rs`:
     - Add `TransferProgress` (`tokio::sync::watch::Sender<Option<(u64, u64)>>`) and default
       `ProvisioningBackend::upload_path_with_progress`, implemented on `SystemBackend` through `upload_source` ->
       `remote_put` -> `upload` -> `capture_transfer_child`, sending `Some((observed_bytes, source_bytes))` when
       `observed_bytes` grows within `source_bytes` (only for `UploadPayload`, never for `install_bytes` and never from
       the snapshot preparer's `execute_install_action`).
     - In `execute_actions` (`service.rs`), select between the `UploadPayload` action and `progress_rx.changed()` in the
       same task, format progress in matching binary units (e.g., `"12.4 of 48.2 MiB"`), and call
       `self.set_step(host, index, StepStatus::Running, Some(text)).await` only when the formatted string changed
       (bumping the fleet feed per `R-3FF5Q` and avoiding any late-overwrite race).
     - Rewrite `upgrade_floor_refusal` with numbered lines (`\n`), `"oldest version this Farhelm can update from"` in
       place of `"upgrade floor"`, and Linux systemd (`systemctl --user disable --now farhelm-supervisor.service` via
       `crate::units::SUPERVISOR_UNIT_NAME`) plus macOS launchd
       (`launchctl bootout "user/$(id -u)/io.farhelm.supervisor"`, targeting `user/<uid>`, never `gui/<uid>`) stop
       commands for Farhelm-managed setups, preserving all `R-KFY6N` / `R-T6BVF` path, escaping, and shared-directory
       guards.
     - At confirmation re-check (`service.rs`), separate the prefix from `refusal` with `\n`, and verify (or update
       `BackendFailure::rendered` in `backend.rs` if needed) that `rendered()` folds `context` line breaks to spaces
       while `rendered_for_app()` preserves them.
   - `crates/gui/farhelm-gui/src/hosts/progress.rs`:
     - Update `Surface::Card::lines` to display `step.message` when `step.status == StepStatus::Running` (`R-CM77P`),
       leaving `progress::status_mark` (`R-0JGEP`, `R-ZCG2R`) unchanged.
   - Spec updates: `CONTRACT/hosts-provisioning.md` (`R-CTVMY`, `R-KFY6N`),
     `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-T6BVF`), and `CONTRACT/hosts-ui.md` (`R-CM77P`) per
     `### Must change`.
   - Documentation pass & tests: update doc comments in `backend.rs`, `service.rs` (citing `R-KXYW8`, `R-KFY6N`, and
     `R-3FF5Q` rather than restating them), `progress.rs`, and `progress/card.rs`; add/update tests in
     `crates/farhelm-helm/src/provisioning.rs` (upload progress updates `UploadPayload` step message and bumps the fleet
     feed revision, unchanged text does not bump, terminal status/message is clean when the upload finishes;
     `upgrade_floor_refusal` names both commands on separate lines with `user/` and no `gui/`, host values with line
     breaks add no extra numbered line, shared-directory and unknown-data guards stay intact; confirmation re-check
     assertion updated from `"upgrade floor"` to the new wording; both `rendered()` and `rendered_for_app()` tested on
     the confirmation refusal) and `crates/gui/farhelm-gui/src/hosts/progress/tests.rs` and
     `hosts/progress/card/tests.rs` (running step message appears in panel and hover card, keeping the current step
     readable in a short window); update `crates/gui/farhelm-gui/src/goldens/hosts.rs` (`host_update_refusal_setup`) to
     the new multi-line refusal and refresh any affected GUI goldens.
   - Bookkeeping: delete `host-upload-shows-no-amount.md` and `old-host-cleanup-names-no-command.md` from
     `efforts/user-experience-tweaks/`, remove their bullets and decrement **Host setup and connections** by 2 in
     `efforts/user-experience-tweaks/INDEX.md`, remove this plan's entry from `TODO.md`, and add a changelog fragment
     under `releasing/changelog.d/`.

### Validation approach

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/test-authoring.md`, and the applicable
entries in `.agents/validation.md` (running slow builds/tests on boats or the SSH test worker when configured per
`plans/.agents/outside-files.md`, "The maintainer's settings"):

- Narrow `cargo nextest` runs (through `python3 scripts/record-test-run.py`) targeting `farhelm-gui` (`hosts::`,
  `session_list::attention::`, `session_list::filters::`, `environment_ui`) and `farhelm-helm` (`provisioning::`).
- `python -B scripts/check-test-sleeps.py` whenever Rust tests or helpers change (`docs/test-sleep-check.md`).
- `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on changed Markdown files.
- Whenever rendered GUI golden scenes change (check `crates/gui/farhelm-gui/src/goldens/hosts.rs`), visually inspect,
  update, and publish via `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` per
  `plans/AGENTS.md`, "Trivial fixes go in the work, not the report".

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new wire field to
`TunnelState`, making `StatusMark` focusable across the app, adding an inline upload counter to `progress::status_mark`,
adding an extra SSH `inspect` call during below-floor refusal, or changing Host settings to close before a save
finishes), run a fresh-context review at your own model and effort with the charter below, writing findings to a private
file in your scratch directory. Supply the original request, settled decisions, this outline, the current diff, and the
proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). Repeated corrective
reviews of the same component also require reassessing its necessity before another repair round. A close
reuse-versus-duplication call within the agreed scope is a routine fork: decide it after reassessment and log it as
`DECISION`. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task.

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

- Build the work as a linear stack of three draft PRs using the `jjstack` skill, with bookmarks named
  `plan/hosts-panel-status-and-actions/<nn>-<short-name>` (`01-hosts-details-and-naming`,
  `02-host-menu-reasons-and-settings-close`, `03-upload-progress-and-old-host-cleanup`).
- Set the stack's base once from `main@origin` (or the plan's own open PRs on resume, per `plans/.agents/executing.md`,
  "Executing one plan", step 6). Never stack on another plan's PRs and never rebase onto `main@origin` mid-run or before
  delivery (`plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- PRs stay drafts: never mark a PR ready and never merge.
- Within a run, restructure an earlier PR in place rather than stacking a fixup PR on top.
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", and complete a separate documentation pass over
  every touched file.

## Review gate

Before finishing each PR in the stack, delegate an independent review of that PR's changes to Option 4 — a single
fresh-context agent with no skill, explicitly demanded at **`gpt-6.3-astra`** with **`medium`** reasoning effort (via
native sub-agent when available, otherwise via `$scode-harness-shellout` — never embed a raw shell launch command;
`$scode-harness-shellout` owns the launch mechanics). Give the reviewer the executing checkout root (filled in at run
time), the commit range or bookmark to review, the relevant acceptance criteria from this goal, the path to a private
findings file in your scratch directory, the verbatim text of `.agents/test-authoring.md` whenever tests or fixtures
change (`AGENTS.md`, "Tests and validation"), and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named findings file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address every valid finding in the owning PR before moving on to the next PR.

Do **not** commission a per-PR spec-compliance review or per-PR user-facing text review during step 8. Once the full
stack is ready at `plans/.agents/executing.md`, "Executing one plan", step 11:

1. Run the whole-stack spec-compliance review once over `<stack-base>..<tip>` (one reviewer per shard when
   `scripts/spec-for` shards the diff).
2. Because this stack adds and modifies user-visible in-app wording, run one holistic user-facing text review over
   `<stack-base>..<tip>` per `.agents/user-facing-text-review.md` (`gemini-4-neon` at `high` effort via Antigravity),
   folding accepted wording fixes back into their owning PRs and updating affected string tests and goldens.

## Decision logging and unattended fallback

- Log consequential implementation choices in `log.md` as they happen under a scannable `DECISION` label, including the
  alternatives considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation — no
  direct questions, no harness question tools, no offers of extra work, and no confirmation prompts.
- Resolve routine implementation forks within the agreed scope, log them as `DECISION`, and continue.
- If work hits a material scope expansion, a weakened guarantee, an omitted required behavior, or an unlisted spec rule
  change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", push all consistent
  work and block per `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block` with a cold-read Blocked
  question). Put non-blocking observations, follow-ups, and effort reassessment into the delivery report.

## Done criterion

This goal is done when all three draft PRs exist in one clean linear stack on the step-6 base passing their
`gpt-6.3-astra` (`medium`) review gate and required checks, all nine resolved finding files under
`efforts/user-experience-tweaks/` and their entries/counts in `efforts/user-experience-tweaks/INDEX.md` are updated in
their owning PRs, this plan's `TODO.md` entry is removed in PR 3, every entry in `## Decisions` (if any) is satisfied,
and step 11's whole-stack spec-compliance and user-facing text reviews pass. Delivering the report (including effort
reassessment) is the executor's closing step (`plans/.agents/executing.md`, "Executing one plan", step 11); merging is
the landing monitor's job.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Paths:**
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-gui/src/hosts.rs \
    crates/gui/farhelm-gui/src/hosts/identity.rs \
    crates/gui/farhelm-gui/src/hosts/identity/phase.rs \
    crates/gui/farhelm-gui/src/hosts/offers.rs \
    crates/gui/farhelm-gui/src/hosts/menu.rs \
    crates/gui/farhelm-gui/src/hosts/remedies.rs \
    crates/gui/farhelm-gui/src/hosts/settings.rs \
    crates/gui/farhelm-gui/src/hosts/progress.rs \
    crates/gui/farhelm-gui/src/hosts/progress/card.rs \
    crates/gui/farhelm-gui/src/environment_ui.rs \
    crates/gui/farhelm-gui/src/session_list/attention.rs \
    crates/gui/farhelm-gui/src/session_list/filters.rs \
    crates/gui/farhelm-gui/src/session_list/row.rs \
    crates/farhelm-helm/src/provisioning/service.rs \
    crates/farhelm-helm/src/provisioning/backend.rs \
    crates/farhelm-helm/src/provisioning/installation.rs
  ```
- **Affected product parts:**
  ```sh
  python3 -B scripts/spec-for --part hosts-ui
  python3 -B scripts/spec-for --part hosts-provisioning
  python3 -B scripts/spec-for --part hosts-connection
  python3 -B scripts/spec-for --part environments-sandbox-sessions
  python3 -B scripts/spec-for --part session-list
  python3 -B scripts/spec-for --part host-operation-waits
  ```

### Must honor

- `CONTRACT/hosts-connection.md` `R-FNM4N`, `R-H3RQE`, `R-0380F`, `R-G048R`, `R-Z97BQ`, `R-SD8RV`, `R-G8CKR`, `R-FDMZZ`,
  `R-48RSY`, `R-RKE1Q`: Last connection failure stays separate from current `Attempt N` progress; Copy gives the full
  displayed diagnostic; short names remain display-only and derived from their own host, never storing aliases; Host
  settings keeps drafts across section switches; Remove stays available during a pending SSH sign-in hold.
- `CONTRACT/hosts-ui.md` `R-NBDPZ`, `R-QSNZS`, `R-0JGEP`, `R-1JGF5`, `R-S21X7`, `R-3YMM2`, `R-XXTAK`, `R-M37S7`,
  `R-J1X1F`, `R-TSR6T`: Unaliased session-owned environments keep `<recipe> sandbox · <suffix>` /
  `<recipe> container on <place> · <suffix>` in Hosts and attention; narrow 56px rail avatars stay on short names;
  folded Update inline status stays unchanged; progress hover cards stay non-interactive, preserve tail previews on
  short windows, and stay shared between Hosts and attention; upload byte progress ticks in step messages never
  invalidate session menus below the attention list; the local row's greyed Update keeps its platform update text.
- `CONTRACT/hosts-provisioning.md` `R-AZHTV`, `R-77V0C`, `R-ZCG2R`, `CONTRACT/hosts-supported-setup.md` `R-24ZQJ`,
  `R-8P7CR`, `crates/farhelm-helm/INTERNALS.md` `R-3FF5Q`, `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-7WGKD`,
  `R-KXYW8`, `R-2S9FC`, `R-GR876`, `R-JSRGA`, and `crates/farhelm-helm/src/provisioning/INTERNALS.md` `R-6TQR6`,
  `R-R0Y41`, `R-F5RFS`: Upload stall clocks still start only after the first post-marker remote size report and renew
  only on verified growth within `source_bytes`; every changed upload progress message bumps the fleet feed at the
  shared mutation boundary; upload and installation stay separate steps from one frozen list; no upload progress is
  emitted for secret-bearing `install_bytes` uploads; the macOS stop command addresses the job in `user/<uid>`
  (`io.farhelm.supervisor`), never `gui/<uid>`; below-floor recovery adds no protocol field, host state, or scheduling
  rule.
- `CONTRACT/environments-sandbox-sessions.md` `R-4S0RT` and `crates/farhelm-helm/src/environment/INTERNALS.md`
  `R-S6T33`: Failed deletions still show the provider reason alongside Retry guidance in Hosts and attention; outbound
  tunnel bind retry backoff (1s, 2s, 4s… up to 30s) is unchanged.
- `CONTRACT/keyboard-focus.md` `R-2805S`, `R-R6TZG`, `R-AMCX3`, `CONTRACT/launcher-flow.md` `R-X9EF2`, `R-ETMN8`,
  `CONTRACT/desktop-chrome-and-ui.md` `R-4J7VJ`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-DBKX9`, `R-KB711`,
  `crates/gui/farhelm-gui/src/store/CONTRACT.md` `R-7P3DR`, and `crates/gui/farhelm-gui/src/components/CONTRACT.md`
  `R-BHA03`, `R-N9C6S`, `R-V21EK`, `R-43P5B`, `R-SCPF4`, `R-73S9R`, `R-95RYK`: Host menu items that change descriptions
  when host work starts or finishes close the open menu rather than shifting commands under the pointer, while
  session-launch holds keep their own reasons and descriptions stable; help that repeats a visible line is marked
  `.help_covers_line()`; saving Save buttons stay busy rather than disabled; every way of closing Host settings goes
  through the same dismissal and stays held during in-flight saves; footer status announcements use polite live regions
  without adding extra scroll stops; host text stays escaped and direction-isolated.
- `CONTRACT/host-operation-waits.md` `R-F39XV`, `R-AHFM9`, `R-1QVQG`, `CONTRACT/global.md` `R-0GZCQ`, `R-AXJCJ`,
  `R-KJ5VF`, `R-BN9KY`, `R-CZJE4`, `CONTRACT/security.md` `R-07RYQ`, `R-4MRGE`, and `INTERNALS.md` `R-48XTJ`, `R-F64VS`,
  `R-SMCM7`, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` `R-EZSBF`: Progress updates never block status or other
  hosts; host values remain escaped and cannot forge extra numbered steps; exhaustive per-provider and per-host-kind
  dispatch stays intact; no maintainer-confirmed decision is weakened or contradicted.

### Must change

All edits below are routine spec and manifest alignments that follow directly from the settled UX findings. None meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security-critical rule change, no fundamental
cross-cutting principle change, and no genuine product ambiguity):

1. **`CONTRACT/hosts-ui.md` `R-15A3P` (follows directly from settled behavior — PR 1)**
   - **Current summary:**
     `A supervisor newer than the helm (a newer build on the same protocol, or a higher protocol) reads Too new, gets no Update, and its hover names both versions, and both protocols when they differ.`
   - **Planned new summary:**
     `A supervisor newer than the helm (a newer build on the same protocol, or a higher protocol) reads Too new, gets no Update, and its hover and Hosts details name both versions (and both protocols when they differ) and advise updating Farhelm on this machine.`
   - **Planned detail update:** Append to `R-15A3P` detail:
     `For a connected host that reads Too new, Hosts details also include that version comparison and advise updating Farhelm on this machine so keyboard users can read it without hovering.`

2. **`crates/gui/farhelm-gui/src/hosts/CONTRACT.md` `R-PJQMQ` (follows directly from settled behavior — PR 1)**
   - **Current summary:** unchanged (still accurate).
   - **Current detail clause:**
     `and keep the helm's dial failure only as evidence, as the Hosts panel row's evidence line and as the unavailable-session card's diagnostics.`
   - **Planned new detail clause:**
     `and keep the helm's dial failure only as evidence: in the Hosts panel row as its evidence line, or under **Last connection error** when that already shows it, and as the unavailable-session card's diagnostics.`

3. **`CONTRACT/hosts-ui.md` `R-6KH77` (follows directly from settled behavior — PR 1)**
   - **Current summary:**
     `The attention list above sessions has one row per host with its rail mark, short name (or, for an unaliased session-owned environment, its Hosts label, R-3YMM2), state and the action that state offers.`
   - **Planned new summary:**
     `The attention list above sessions has one row per host with its rail mark, short name (full display name when another listed host shares that short name, or, for an unaliased session-owned environment, its Hosts label, R-3YMM2), state and the action that state offers.`
   - **Planned detail update:** Add to `R-6KH77` detail:
     `When two or more listed hosts share a short name, the attention row and its progress card show each host's full display name instead of the colliding short name.`

4. **`CONTRACT/session-list.md` `R-57D90` (follows directly from settled behavior — PR 1)**
   - **Current summary:**
     `A chosen host shows beside the status segments as a removable chip with its mark and short name, matching the rail; its tooltip gives name and destination only.`
   - **Planned new summary:**
     `A chosen host shows beside the status segments as a removable chip with its mark and short name (full display name when another listed host shares that short name); its tooltip gives name and destination only.`
   - **Planned detail update:** Add to `R-57D90` detail:
     `When two or more listed hosts share a short name, the chip shows the host's full display name so filtered hosts can be told apart.`

5. **`CONTRACT/session-list.md` `R-S7722` (follows directly from settled behavior — PR 1)**
   - **Current summary:**
     `An empty filtered list names its filters (e.g. "No waiting sessions on [host mark] devbox.") using the rail's host identity.`
   - **Planned new summary:**
     `An empty filtered list names its filters (e.g. "No waiting sessions on [host mark] devbox.") using the host's mark and short name (full display name when another listed host shares that short name).`
   - **Current detail sentence:** `The host identity is the rail's, including aliases, Local and removed hosts.`
   - **Planned new detail sentence:**
     `The host is named as its chip names it (R-57D90): its mark and short name, or its full display name when another listed host shares that short name, including aliases, Local and removed hosts.`

6. **`crates/gui/farhelm-gui/src/hosts/CONTRACT.md` manifest `implements_rules` (follows directly from settled behavior
   — PR 1)**
   - **Current manifest:** `implements_rules = ["R-08DR0","R-1JGRX","R-3FK26","R-SPM3V","R-4YZ96","R-PQK43","R-Y12FT"]`
   - **Planned manifest:** Add `"R-57D90"` and `"R-S7722"` to `implements_rules` because `hosts/identity.rs` decides the
     host names shown in the session-list filter chip and empty-list sentence.

7. **`crates/gui/farhelm-gui/src/hosts/INTERNALS.md` `R-VJ0D4` (follows directly from settled behavior — PR 2)**
   - **Current summary:** unchanged (still accurate).
   - **Planned detail update:** Insert right after
     `"the folder's save out, and a Destination or Alias save out, hold them the same way."`:
     `Every **Save** reads **Saving…** while its save is out; a Destination **Save** waiting for the SSH sign-in keeps **Save**. A close that a save holds, a remembered one included, shows and politely announces **Waiting for the save to finish…** in the footer until no save holds it or the remembered close is cancelled. Except for a switch or icon choice, the press is not remembered: the dialog stays open after the save.`

8. **`CONTRACT/hosts-provisioning.md` `R-CTVMY` (follows directly from settled behavior — PR 3)**
   - **Current summary:**
     `Remote binary upload appears as its own step before installation; while the helm first downloads the files, the step that needs them shows as running.`
   - **Planned new summary:**
     `Remote binary upload appears as its own step before installation and, once the file starts growing on the host, shows received and total bytes; while the helm first downloads the files, the step that needs them shows as running.`
   - **Current detail sentence:**
     `During a download from get.farhelm.io that step says **Downloading Farhelm** in the open host row.`
   - **Planned new detail update:** Replace that sentence with:
     `During a download from get.farhelm.io that step says **Downloading Farhelm** in the open host row and in the progress hover card (R-CM77P).`
     And append:
     `Once the host's file starts growing, the running upload step reports received and total bytes (for example "12.4 of 48.2 MiB") from the host's periodic file-size reports. Before that it shows no amount (R-77V0C).`

9. **`CONTRACT/hosts-ui.md` `R-CM77P` (follows directly from settled behavior — PR 3)**
   - **Current summary:** unchanged (still accurate).
   - **Current detail clause:** `and any degraded or failed step's reason`
   - **Planned new detail clause:** `the running step's progress text; and any degraded or failed step's reason`

10. **`CONTRACT/hosts-provisioning.md` `R-KFY6N` (follows directly from settled behavior — PR 3)**
    - **Current summary:** unchanged (still accurate).
    - **Planned detail update:** Insert right after `"then remove the host from Farhelm and set it up again."`:
      `The refusal lists these steps on separate lines and gives the commands that stop the service on Linux and on a Mac for a host Farhelm set up.`

11. **`crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-T6BVF` (follows directly from settled behavior — PR 3)**
    - **Current summary:** unchanged (still accurate).
    - **Current detail:**
      `Beyond R-KFY6N: a single refusal helper takes the floor as an input and uses the probed program and data paths in its manual recovery advice: stop the host's Farhelm supervisor service, remove its dedicated Farhelm installation directory, optionally remove the data directory if losing that data is accepted, then remove the host from Farhelm and set it up again. The reported executable can live in a shared or custom binary directory: its parent is not assumed to be Farhelm-owned, and the advice says to remove only Farhelm-owned files there, preserving the shared parent. A missing data path stays unknown rather than being inferred from the executable.`
    - **Planned new detail:**
      `Beyond R-KFY6N: a single refusal helper takes the floor as an input and uses the probed program and data paths in its manual recovery advice. The advice puts each step on its own numbered line: stop the host's Farhelm supervisor service, with R-KFY6N's Linux and Mac commands for a service Farhelm set up; remove its dedicated Farhelm installation directory; optionally remove the data directory if losing that data is accepted; then remove the host from Farhelm and set it up again. The reported executable can live in a shared or custom binary directory: its parent is not assumed to be Farhelm-owned, and the advice says to remove only Farhelm-owned files there, preserving the shared parent. A missing data path stays unknown rather than being inferred from the executable.`

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (wire / protocol / hello / streams / stored launches): **No** — `TunnelState`, `StepView`, `HostView`, and
    all helm–supervisor and UI-channel wire types stay unchanged; upload progress reuses existing
    `StepView.message: Option<String>`.
  - `R-6D400` (terminal/agent hosts, client tags, hello negotiation, adoption/replay, snapshots/checkpoints): **No**.
  - `R-RDJKN` (fetches from get.farhelm.io / farhelm.io / feedback endpoint): **No**.
  - `R-ZM4W8` (what survives a restart, schemas, file formats, state-directory layout, defaults): **No** — all changes
    are presentation, in-memory step progress, and refusal wording.
  - `R-QMPWJ` (older sessions or resumed conversations hitting changed paths or rejected input): **No**.
  - `R-C5698` (installer layout, updater/uninstall expectations, release site): **No** — below-floor manual steps cite
    existing unchanged Linux and macOS service paths and launchd domain (`R-KXYW8` for
    `user/<uid>/io.farhelm.supervisor` and `~/Library/LaunchAgents/io.farhelm.supervisor.plist`;
    `crates/farhelm-helm/src/units.rs` for Linux).
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Wire/protocol/persisted format or snapshot fixture changes: **No** (GUI golden fixtures change where rendered host
    scenes update, not wire or storage format fixtures).
  - Restart survival or running-session survival across updates: **No**.
  - Installer/updater/Mac bundle/release-site layout: **No**.
  - Agent CLI surface or terminal output: **No**.
  - Outbound connections, credential flows, trust decisions, or destructive actions: **No** — manual steps already
    instructed stopping the service and removing files and now include the concrete stop commands; upload progress runs
    only on `UploadPayload` (the public binary), never on `install_bytes` / credential delivery.
  - Per-harness or per-provider branches outside `AGENTS.md`, "Code rules": **No** — failed-deletion wording stays
    inside exhaustive `ProviderUi::deleting_detail` (`crates/gui/farhelm-gui/src/environment_ui.rs`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - **Host settings close during save:** An ordinary Host settings save (Destination, Alias, Checkouts, Credentials,
    Tunnels, or a switch/icon choice) is a short helm round trip (or bounded wait under `R-F39XV`). This plan preserves
    the existing modal hold (`R-VJ0D4`, `R-DBKX9`) so the dialog never closes before the result is known and adds no new
    overlap; it only surfaces `"Waiting for the save to finish…"` and `"Saving…"` so the hold is visible.
  - **Busy host menu:** Host provisioning runs and in-flight host operations already disable competing commands on that
    host; this plan only explains the existing hold in the menu without adding overlap.
  - **Remote binary upload:** A multi-megabyte SSH upload over a slow link is genuinely long-running (`R-AZHTV`);
    showing live received/total bytes uses the existing non-blocking pushed progress view.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11 over
`<stack-base>..<tip>` (never per PR during step 8), using one fresh-context reviewer per shard when `scripts/spec-for`
splits the diff. Any follow-up fixes after that pass follow `.agents/spec-compliance-review.md`, "Repeating a review"
(Tier 0 local verification, Tier 1b `--since <prev>` delta review, or Tier 2 full rerun as applicable). Any unlisted
rule change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer" is a block (`plans/.agents/executing.md`, "Executing one plan", step 10).

## Release note

No release note needed.
