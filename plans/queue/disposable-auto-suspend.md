# Plan: Auto-suspend idle billed environments (Step 1c)

## Goal

Automatically suspend idle billed disposable environments from the helm so forgotten sandboxes do not bill indefinitely
while the helm connection stays open, and persist suspension timestamp and cause in provider-neutral storage across all
disposable-environment providers.

This is Step 1c of Wave 1 in `efforts/disposable-environments-and-tensorlake-v1.md` (Steps 1a, 1b, and 1d have already
landed on `main`). It builds on Step 1b's `ProviderKind::running_cost` policy and cleaned-up `HostView` and Step 1d's
grouped `Stop and suspend` path, while keeping `farhelm-supervisor` free of disposable-provider lifecycle logic and
making zero changes to the `terminal-host` or `agent-host` protocols.

### Acceptance criteria

- Exhaustive `ProviderKind::auto_suspend_when_idle()` decides auto-suspend eligibility (`Tensorlake` eligible, `Podman`
  ineligible), covering **both session-owned and standalone** billed environments without using `place_host()`, host
  kind, or `is_session_owned` as a proxy for billing.
- Provider-neutral preference `Preferences.idle_auto_suspend_minutes: Option<u32>` (`None` = 30-minute default,
  `Some(0)` = Off, `Some(n)` for `n` in `5..=1440`, refused with HTTP 400 when out of range and never clamped per
  `R-XNSEJ`, `Carried` in config bundles) is stored in `preferences` (never in `tensorlake::Settings`), bumped on the
  fleet feed on commit, and edited in **Settings → Hosts** via an immediate-save preset picker (`Off`, `15 minutes`,
  `30 minutes`, `1 hour`, `2 hours`, `4 hours`, displaying any valid custom API value in `5..=1440`), indexed in
  Settings Search and wired into close-wait, close-refusal scroll, and config-import blocking.
- Provider-neutral `hosts` columns (`environment_suspended_at`, `environment_suspend_cause`) replace
  `tensorlake_suspended_at` (`SCHEMA_VERSION` 112 → 113), migrating legacy non-NULL timestamps with `NULL`/`Unknown`
  cause, resetting both columns to `NULL` in config bundles, persisting timestamp and cause (`User`, `StopAndSuspend`,
  `Idle`, `Unknown`) for both Tensorlake and Podman in one shared `environment::lifecycle` path, preserving valid
  existing `(timestamp, cause)` on an idempotent suspend (`transitioned == false`), leaving externally observed
  suspensions `Unknown`, and clearing both columns together on Resume or a newer `Running` observation.
- The supervisor extends `TabInfo` (`farhelm-proto` helm–supervisor `PROTOCOL_VERSION` 107 → 108; **zero** changes to
  `terminal-host` or `agent-host` protocols) with `has_running_children: bool`, computed via one `procs::snapshot()`
  during `ListSessions` only when at least one session has a live open host tab (failing closed to `true` when the
  snapshot fails, the tab's `TerminalAnchor` is unavailable, or the anchor PID/start time cannot be verified; checking
  for non-zombie children of `anchor.pid`).
- A helm-owned background task (`crates/farhelm-helm/src/environment/auto_suspend.rs`) tracks per-host idle time (reset
  on helm start, host connect/resume, counted user terminal/direct-agent input via `attention::terminal_input`, or any
  inhibitor clearing), runs per-host expiry checks concurrently without stalling unrelated hosts, acquires the host's
  provisioning lock, rechecks all in-helm inhibitors **both before and after** a fresh live `ListSessions` RPC using raw
  supervisor statuses (`R-12H9H`), cancels cleanly on any inhibitor or failed/truncated read, otherwise suspends with
  `SuspendCause::Idle`, logs and backs off on provider failure, and never auto-resumes (`R-4TF9J`).
- Connected zero-session idle billed hosts auto-suspend after the full idle duration elapses with no launch,
  provisioning, approval, or mutation in flight.
- GUI surfaces show distinct suspension causes (`Idle`, `Stop and suspend`, `User`, migrated `Unknown`, externally
  observed `Unknown`) from one exhaustive `ProviderUi` home (`environment_ui.rs`, delegated from
  `hosts/identity/phase.rs`), update idle-timeout notes in Settings → Tensorlake, launcher creation confirmation/help,
  and Add host setup, keep `wake_state.rs` re-suspension detection accurate, add a `feat:` changelog fragment, and
  remove the covered `TODO.md` entry in the final PR.
- **Effort reporting (`efforts/disposable-environments-and-tensorlake-v1.md`):** In the delivery report, summarize what
  was learned (including completing Wave 1) and recommend the next horizon / Wave 2 reassessment, leaving
  `efforts/disposable-environments-and-tensorlake-v1.md` and any new `TODO.md` entries to the maintainer's review.

## Decisions already made

All decisions below were explicitly settled with the maintainer on the planning questions page:

- **Standalone sandboxes:** Cover **both session-owned and standalone** billed sandboxes (`Add host`).
- **Default duration & Settings control:** **30 minutes** default, **immediate-save preset picker** in **Settings →
  Hosts** (`Off`, `15m`, `30m`, `1h`, `2h`, `4h`; API accepts `0` = Off or `5..=1440` minutes, refused with 400 outside
  range; displays any valid custom API value).
- **Extra open shell tabs:** Extend `farhelm-supervisor` to sample shell-tab child/foreground processes and report
  `TabInfo.has_running_children` over a normal helm–supervisor `PROTOCOL_VERSION` bump (107 → 108). Idle open shell tabs
  allow auto-suspend; shell tabs with running child processes (or unverifiable state) block auto-suspend. **No
  `terminal-host` or `agent-host` protocol changes** (the maintainer explicitly required kicking back if either of those
  were needed; codebase verification confirmed `HostTab` already carries `TerminalAnchor { pid, start }` and
  `procs::snapshot()` handles both Linux and macOS cleanly in `farhelm-supervisor`).
- **`Waiting` sessions:** `Waiting` counts as idle (matching manual Suspend's activity check). Auto-suspend always reads
  raw supervisor status (`R-12H9H`), so a `blocked` session whose raw status is `Running` still blocks auto-suspend.
- **Zero-session billed hosts:** Auto-suspend connected idle zero-session billed hosts after the full idle duration
  elapses with no provisioning/launch/mutation in flight.
- **Pending agent approvals:** Inhibit on **asking host only** (`entry.origin.host == host` in `approvals.rs`; no
  cross-host target-host plumbing in `agent_requests.rs`).
- **Maintainer-gated rule confirmations:** Explicitly approved replacement rules for `R-QC2AG` (`CONTRACT/security.md`),
  `R-4MQ7F` (`CONTRACT/agent-integration.md`), `R-0AT2H` (`CONTRACT/environments-sandbox-sessions.md`), `R-AM9XZ`
  (`CONTRACT/environments-sandbox-sessions.md`), and `R-655AB` (`CONTRACT/tensorlake-hosts.md`), adapted to the settled
  picks above. Record these confirmations in `spec-lore/HISTORY.md` (`R-SMCM7`).
- **Execution mode:** No-workhorse mode (settled by planning policy; executor works at its own model, with same-model
  sub-agents allowed).
- **Review gate:** Single fresh-context **Opus 5.5** agent at **high** effort with the general review charter below.
- **Release note:** `No release note needed.` (folded full list only).

## Implementation outline and requirement sources

### Requirement sources

1. **User request (verbatim `TODO.md`, `## Plan follow-ups`):**
   > Step 1c: auto-suspend idle billed environments. Part of finishing Wave 1 in one planning sitting (order
   > `(after 1b)` and `(after 1d)` so it builds directly on 1b's running-cost policy and cleaned-up `HostView` and
   > covers both single and grouped Stop-and-suspend paths cleanly while keeping its safety review isolated).
   > Automatically suspend idle billed environments so forgotten sandboxes do not bill indefinitely while the helm
   > connection counts as activity. Reverses R-AM9XZ, reconciles R-655AB for covered hosts, and interacts with R-4TF9J
   > and R-0AT2H: settle during planning which host-wide activity signals block auto-suspend (running agent, foreground
   > shell processes, extra tabs, pending user or agent-initiated work, in-flight grouped Stop and suspend, zero-session
   > launch leftovers), default duration, whether standalone sandboxes are covered, provider-neutral preference storage
   > (not `tensorlake::Settings`), and helm-owned timer + recheck + cancel semantics. Persist suspension timestamp and
   > cause (user, Stop and suspend, idle, unknown) in provider-neutral `hosts` columns (replacing
   > `tensorlake_suspended_at`), preserving unknown cause for migrated legacy rows and externally observed suspensions
   > and never overwriting a known cause on an idempotent request (R-VX6TW). Effort:
   > `efforts/disposable-environments-and-tensorlake-v1.md`.
2. **Effort brief (`efforts/disposable-environments-and-tensorlake-v1.md`):**
   - Keep `farhelm-supervisor` free of disposable-provider lifecycle logic (the supervisor's
     `TabInfo.has_running_children` is a generic host-tab process fact, completely provider-unaware).
   - Decide auto-suspend eligibility through exhaustive `ProviderKind` policies, store preferences in a provider-neutral
     home (`Preferences`, never `tensorlake::Settings`), add provider-neutral `hosts` columns (no per-provider columns),
     respect config-bundle export/reset rules, keep UI wording in `environment_ui.rs`, and specify provider-neutral
     behavior in `crates/farhelm-helm/src/environment/CONTRACT.md`.
   - Leave Wave 2 and any brief updates or new TODOs to review.
3. **Binding repository constraints:**
   - `R-0GR9Q`, `R-H9ZJQ`, `R-48XTJ` (exhaustive provider homes, no provider comparisons or wildcards in shared code;
     update `crates/farhelm-helm/src/environment/mod.rs` provider map).
   - `R-4DZA6` (`sessions/CONTRACT.md`): never inspect terminal input payloads; hook `crate::attention::terminal_input`
     after `if !counts { return; }` so passive `Focus`, buttonless `Mouse::Move`, `Wheel`, `Resize`, and direct-agent
     `SetMode`/`SetConfigOption` never reset the idle clock.
   - `R-XQSR9` (`store/CONTRACT.md`): migrated `helm.db` schema matches fresh-create DDL byte-for-byte without
     rebuilding `hosts` (check column presence in rewind/migration tests, update `checkout_config.rs` schema test).
   - `R-S6GA7`, `R-CWTPV`, `R-7NVTN` (`INTERNALS.md`): server-owned task execution (including in-flight mutation guards
     and `put_preferences` `run_owned`), no startup sweep, no inter-process locks.
   - `R-2N1JJ`, `R-CZJE4`, `R-N7GHQ`, `R-1QVQG`, `R-AHFM9`: one slow host's live `ListSessions` or 60-second `Suspend`
     must never stall other hosts' timers, `GET /api/sessions`, or terminal I/O.
   - `R-BHMV9`, `R-62WE3`, `R-HECB1` (`farhelm-proto/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`): bump
     helm–supervisor `PROTOCOL_VERSION` (107 → 108) with golden/compat tests; zero changes to `crates/terminal-host` or
     `crates/agent-host`.
   - `R-1FQYB`, `R-KVBRQ`, `R-JTDBW`, `R-2KR14`, `R-2743Q`, `R-NR1D5`, `R-818J3`, `R-4EZSC`, `R-5QYXT`, `R-FCTN5`,
     `R-GP73S`, `R-HBM0E`, `R-12H9H`, `R-SAQ39`, `R-8MRC4`, `R-WKWRY`.
4. **Planner-proposed implementation choices (reusing existing mechanisms & eliminating duplication):**
   - Put `environment_suspension: Option<EnvironmentSuspension>` (`{ at: i64, cause: SuspendCause }`) directly on
     `HostRow`, deleting `TensorlakeBinding::suspended_at` and `ProviderHandle::suspended_at()`. On the wire
     (`HostStateView::Suspended`), carry `#[serde(default)] pub suspend_cause: SuspendCause` beside
     `suspended_by_farhelm_at: Option<i64>` to minimize unrelated fixture churn.
   - Consolidate `provision_lock_or_busy`, locked `HostRow` lookup, DB persistence, idempotent cause preservation
     (`R-VX6TW`, fixing the pre-existing `tensorlake/lifecycle.rs` `unwrap_or_else(now_ms)` external-suspension bug),
     and `HostState::Suspended` publication **once** into `environment::lifecycle` (with one
     `change_locked(..., &ProvisionLockGuard)` path called by both `change` and `auto_suspend`), replacing the
     per-provider `record` closure with `LifecycleOp::Resume | LifecycleOp::Suspend(SuspendCause)`. Both Tensorlake and
     Podman get identical attribution behavior automatically.
   - Combine in-flight session mutations and counted terminal input into one lightweight per-host `HostActivity` tracker
     (`Mutex<HashMap<HostId, { in_flight: usize, last_activity: Option<Instant> }>>`, pruned against
     `manager.snapshots()`):
     - Hook `attention::terminal_input` after `if !counts { return; }` (no `events().bump()` on keystrokes; leave
       `terminal.rs` untouched and keep separate from `ntfy::Alerts`'s short-horizon `Attention` map).
     - Wrap shared `sessions.rs` chokepoints (`do_create_session`, `do_stop_session`, `do_restart_session`,
       `do_replace_session`, `delete_session_teardown`, `open_tab`) plus outer `stop_then_suspend` and
       `stop_sessions_then_suspend` spans in `sessions/sandbox.rs` with an RAII `MutationGuard` held on the server-owned
       task that increments `in_flight` and stamps `last_activity` on entry, and decrements `in_flight` and re-stamps
       `last_activity` on drop (note `delete_environment_session` and `delete_whole_environment` already hold
       `provision_lock`).
   - Add `Approvals::has_pending_for_host(&self, host: HostId) -> bool` checking `entry.origin.host == host`.
   - Spawn `environment/auto_suspend.rs` beside `_automatic_updates` in `crates/farhelm-helm/src/lib.rs`, subscribing to
     `manager.events().subscribe()` + `tokio::time::sleep_until`. Spawn each expired host's `ListSessions` + suspend
     attempt onto its own per-host task (tracked in a `HashSet<HostId>`) so a slow host never stalls other hosts'
     timers. Recheck `in_flight == 0 && last_activity <= idle_since`, preference enabled, and pending approvals **both
     before and after** `ListSessions` returns (immediately before `hold_connection`).
   - In `farhelm-supervisor`, compute `TabInfo.has_running_children` during `ListSessions` using one `procs::snapshot()`
     only when any session has a live open `HostTab`, matching each tab's `HostTerminal::status().anchor()` (`pid`,
     `start`) against non-zombie child entries in `ProcessTable` (failing closed to `true` on any read/verification
     failure).
   - In the GUI (PR 3), have `hosts/identity/phase.rs::host_evidence` delegate `HostStateView::Suspended` to
     `ProviderUi` so Hosts details and the suspended session card share one exhaustive 4-cause wording home
     (`environment_ui.rs`), keeping `R-HBM0E`'s standalone explanation line intact.

### Stack shape (3 PRs)

1. **`plan/disposable-auto-suspend/01-provider-neutral-suspend-cause-and-pref`** (`feat:` or `refactor:` — user-visible
   persistence/API foundation; leave final user-facing fragment on PR 3 or start in PR 1 and amend in PR 3 per
   `AGENTS.md`, "Changelog fragments"):
   - `crates/farhelm-proto/src/lib.rs`, `environment.rs`, `ui_channel.rs`:
     - Bump `PROTOCOL_VERSION` 107 → 108 and add `#[serde(default)] pub has_running_children: bool` on `TabInfo` (with
       proto wire/golden tests updated).
     - Add `SuspendCause` (`User | StopAndSuspend | Idle | Unknown`), `suspend_cause` on `HostStateView::Suspended`, and
       `Preferences.idle_auto_suspend_minutes` + `IDLE_AUTO_SUSPEND_MINUTES_RANGE` (`5..=1440`, with `0` = Off).
   - `crates/farhelm-supervisor/src/service/listing.rs`, `crates/farhelm-supervisor/src/service/core/host_tabs.rs`,
     `crates/farhelm-supervisor/src/service/status.rs`, `crates/farhelm-supervisor/src/service/connection.rs` /
     `core.rs` (plus `crates/farhelm-supervisor/src/procs.rs` if adding a helper):
     - Compute `TabInfo.has_running_children` on demand inside async `ListSessions` (`list_all`) via one
       `procs::snapshot()` run on `tokio::task::spawn_blocking` only when at least one session has a live open host tab
       (keeping `entry_info` synchronous/I/O-free so terminal I/O is never stalled; single-session replies like
       `TabOpened` or `SessionRenamed` leave `has_running_children: false`). Match each live tab's
       `TerminalAnchor { pid, start }`, skip `Zombie` children via `procs::read_process` on matched children, and fail
       closed (`true`) on snapshot error, Linux `soft_errors` when no child already matched, missing/unverified anchor
       (including unavailable placeholders), or `Listed::Held` mid-restart rows' tabs. Add unit + integration tests
       covering idle shell tab, shell tab with running child process, zombie child, unavailable placeholder, and held
       row.
   - `crates/farhelm-helm/src/store.rs`, `store/podman.rs`, `store/config_bundle.rs`, `checkout_config.rs`:
     - Bump `SCHEMA_VERSION` 112 → 113: migrate `hosts.tensorlake_suspended_at` to `hosts.environment_suspended_at` +
       `hosts.environment_suspend_cause` (checking column presence for rewind tests; migrated legacy timestamps get
       `NULL` cause = `Unknown`; matching fresh-create DDL byte-for-byte per `R-XQSR9`), add
       `preferences.idle_auto_suspend_minutes INTEGER`, update `HostRow`
       (`environment_suspension: Option<EnvironmentSuspension>`), delete `TensorlakeBinding::suspended_at` and
       `ProviderHandle::suspended_at()`, update `config_bundle.rs` (`Carried` for `idle_auto_suspend_minutes`,
       validating the raw column value directly from `conn` in `decode_preferences` before/beside `read_preferences` so
       out-of-range bundle values are refused rather than silently cleared to `None`; `Reset("NULL")` for both new
       `hosts` columns), and update `checkout_config.rs`'s schema test and historical schema tests.
   - `crates/farhelm-helm/src/preferences.rs`:
     - Sparse patch + range validation (`0` or `5..=1440`, 400 on out-of-range, never clamped, invalid stored value
       reads back as `None` per `R-XNSEJ`), included in `run_owned` with `events().bump()`.
   - `crates/farhelm-helm/src/environment/mod.rs`, `lifecycle.rs`, `podman.rs`, `tensorlake/lifecycle.rs`, `manager.rs`,
     `sessions/sandbox.rs`, `hosts.rs`:
     - Consolidate `provision_lock_or_busy`, locked `HostRow` lookup, DB persistence, idempotent cause preservation
       (`R-VX6TW`, `R-64JQC`), and `HostState::Suspended` publication into `environment::lifecycle` (`change` +
       `change_locked`), threading `SuspendCause::User` from manual Suspend and `SuspendCause::StopAndSuspend` from
       single and grouped Stop and suspend; clear both columns together on Resume and
       `clear_suspend_attribution_before`.
     - Update `environment/mod.rs` provider map and `http-contract` fixtures as needed.
   - **Spec edits in PR 1:** `R-VX6TW` (`CONTRACT/environments-sandbox-sessions.md`), `R-6HA0W` & `R-EGQGR`
     (`CONTRACT/tensorlake-hosts.md`), `R-QSAZ4` (`CONTRACT/settings-and-preferences.md`), Podman cause-persistence &
     non-auto-suspend rule (`CONTRACT/environments-containers.md`), `R-XNSEJ` (summary + detail) + new preference-field
     rule + manifest deps (`crates/farhelm-helm/src/preferences/CONTRACT.md`), `R-7N8FT`, `R-EKMKD`, `R-GF62C`,
     `R-64JQC`, `R-A45XP`, `R-YYZ4M`, `R-2VHQK`, `R-J5KTT` (`tensorlake/CONTRACT.md` & `INTERNALS.md`), new
     provider-neutral cause-persistence rule (`crates/farhelm-helm/src/environment/CONTRACT.md`), `R-MQYER` + new
     `ListSessions` tab-sampling rule + `procs` manifest dep (`crates/farhelm-supervisor/src/service/CONTRACT.md`),
     `farhelm-proto` wire rule for `PROTOCOL_VERSION` 108 / `TabInfo.has_running_children`
     (`crates/farhelm-proto/CONTRACT.md`), and `spec-lore/` history entries for `PROTOCOL_VERSION` 108
     (`farhelm-proto/HISTORY.md`) and schema 113 (`tensorlake/HISTORY.md`, `environment/HISTORY.md`,
     `store/HISTORY.md`).

2. **`plan/disposable-auto-suspend/02-helm-idle-auto-suspend`**:
   - `crates/farhelm-proto/src/environment.rs`:
     - Add exhaustive `ProviderKind::auto_suspend_when_idle()` (`Tensorlake` eligible, `Podman` ineligible) alongside
       its first production consumer (`R-M46JE`).
   - `crates/farhelm-helm/src/attention.rs`, `approvals.rs`, `sessions.rs`, `sessions/sandbox.rs`:
     - Add unified per-host `HostActivity` tracker (`in_flight` RAII `MutationGuard` + `last_activity`) on `AppState` /
       `ConnectionManager`.
     - Hook `attention::terminal_input` after `if !counts { return; }` (`R-4DZA6`) to stamp `last_activity` (without
       bumping `FleetEvents`).
     - Guard shared `do_create_session`, `do_stop_session`, `do_restart_session`, `do_replace_session`,
       `delete_session_teardown`, `open_tab`, and outer `stop_then_suspend` / `stop_sessions_then_suspend` spans on
       server-owned tasks (`R-S6GA7`).
     - Add `Approvals::has_pending_for_host(&self, host: HostId) -> bool` matching `entry.origin.host == host`.
   - `crates/farhelm-helm/src/environment/auto_suspend.rs` (new) and `crates/farhelm-helm/src/lib.rs`:
     - Spawn the helm-owned idle auto-suspend task beside `_automatic_updates` (cancelled cleanly on helm shutdown
       without suspending hosts).
     - Track per-host `idle_since` (reset on helm start, connect/resume, counted terminal input, or any inhibitor
       clearing; pruned for removed hosts).
     - React to preference changes via `manager.events().subscribe()` (re-reading `store.preferences()` on wake and
       under `provision_lock`).
     - On expiry, spawn a per-host recheck+suspend task (tracked in a `HashSet<HostId>` so one slow host never stalls
       other hosts per `R-2N1JJ`/`R-CZJE4`): acquire `try_host_provision_lock`, recheck preference + in-helm inhibitors,
       issue fresh live `ListSessions` RPC inspecting raw supervisor statuses (`Running` / `Unknown` block; `Waiting` /
       `Idle` / `Exited` / `Error` / `Interrupted` do not; any `tab.has_running_children == true` blocks; idle open tabs
       do not; zero-session hosts with `RefreshHealth::Ok` and non-truncated listing are eligible), recheck in-helm
       inhibitors **again after** `ListSessions` returns (confirming `in_flight == 0`, `last_activity <= idle_since`, no
       pending asking-host approval, preference still enabled), cancel cleanly on any inhibitor or failed/truncated
       listing, otherwise call
       `environment::lifecycle::change_locked(..., LifecycleOp::Suspend(SuspendCause::Idle), &lock)`.
     - On provider suspend failure, log via `tracing` and back off cleanly without tight retries; never auto-resume
       (`R-4TF9J`).
   - Add thorough unit and integration tests: timer trigger, preference Off / lowered / raised, live `ListSessions`
     cancellation (stale cache vs newly running session, `blocked` + raw `Running`, `Waiting` allowed, open idle shell
     tab allowed vs shell tab with running child process blocked, in-flight grouped Stop-and-suspend, pending
     asking-host approval, counted terminal input vs passive focus frame, zero-session leftover host), slow host A not
     stalling host B, idempotent cause preservation, failure backoff, and clean shutdown.
   - **Spec edits in PR 2:** `R-QC2AG` (`CONTRACT/security.md`), `R-4MQ7F` (`CONTRACT/agent-integration.md`, summary +
     detail), `R-0AT2H` & `R-AM9XZ` (`CONTRACT/environments-sandbox-sessions.md`), `R-655AB`
     (`CONTRACT/tensorlake-hosts.md`), `R-X1JQC` (`CONTRACT/durability-and-upgrades.md`), new
     `ProviderKind::auto_suspend_when_idle` & helm auto-suspend rules
     (`crates/farhelm-helm/src/environment/CONTRACT.md`), manifest honesty fixes (`environment/CONTRACT.md`
     `implements_rules` for `R-QSAZ4`, `R-4MQ7F`, `R-X1JQC`; `preferences/CONTRACT.md` `implements_rules` for `R-AM9XZ`,
     `R-655AB`; `approvals/CONTRACT.md` `implements_rules` for `R-NQMYN`, `R-AM9XZ`, `R-655AB`;
     `session_list/CONTRACT.md` `implements_rules` for `R-AM9XZ`, `R-655AB` and `depends` on
     `crates/farhelm-helm/src/sessions`), and `spec-lore/HISTORY.md` `R-SMCM7` confirmation entries for `R-QC2AG`,
     `R-4MQ7F`, `R-0AT2H`, `R-AM9XZ`, and `R-655AB`.

3. **`plan/disposable-auto-suspend/03-gui-auto-suspend-settings-and-wording`**:
   - `crates/gui/farhelm-gui/src/settings/` (`choices.rs` / Hosts section, `search.rs`, `tensorlake.rs`, dialog
     close-wait / refusal-scroll / import-blocking):
     - Add the provider-neutral immediate-save preset picker in **Settings → Hosts** (`Off`, `15 minutes`, `30 minutes`,
       `1 hour`, `2 hours`, `4 hours`, showing any valid custom API value in `5..=1440`), saving sparse
       `PUT /api/preferences` under `OpKey::preferences()` with revert-on-error (`R-GP73S`).
     - Wire into Settings Search (`search.rs` with label, help text, and synonyms like
       `"idle suspend auto-suspend timeout billing"`, revealing the control per `R-JTDBW`/`R-2KR14`), close-wait
       (`R-NR1D5`/`R-4EZSC`), refusal scroll (`R-FCTN5`), and configuration-import refusal (`R-818J3`).
     - Update `USAGE_CREDITS_NOTE` in `settings/tensorlake.rs` to describe Farhelm's connected idle auto-suspend
       alongside Tensorlake's disconnected 24-hour (ordinary host) and 30-minute (session sandbox) timeouts.
   - `crates/gui/farhelm-gui/src/environment_ui.rs`, `hosts/identity/phase.rs`, `hosts/setup.rs`,
     `session_pane/unavailable.rs`, `launcher/launch/wake_state.rs`:
     - Update `ProviderUi::suspended_detail` (taking `is_session_owned` so external Tensorlake suspensions distinguish
       session sandboxes' 30-minute disconnected timeout from standalone sandboxes' 24-hour Usage Credits disconnected
       timeout per `R-NV79D`/`R-V9CHH`/`R-5NZCP`) for all 5 attribution states (`Idle`, `StopAndSuspend`, `User`,
       migrated `Unknown` with saved timestamp, externally observed `Unknown` without saved timestamp) across both
       Tensorlake and Podman; delegate `HostStateView::Suspended` from `hosts/identity/phase.rs::host_evidence` to
       `ProviderUi` (`R-48XTJ`), and route standalone suspended session cards in `session_pane/unavailable.rs` through
       `phase::host_evidence` / `ProviderUi::suspended_detail` (not `phase::evidence`) so standalone cards also display
       persisted causes while preserving `R-HBM0E`'s standalone explanation line.
     - Update `environment_ui.rs::creation_question` / `launch_help` (`R-1FQYB`) and
       `hosts/setup.rs::USAGE_CREDITS_NOTE` (`R-KVBRQ`, keeping it inside the single callout) to explain Farhelm's
       connected idle auto-suspend alongside Tensorlake's disconnected timeouts.
     - Update `launcher/launch/wake_state.rs` to compare `suspend_cause` alongside
       `(observed_at, suspended_by_farhelm_at)` when detecting re-suspension.
   - Add/update GUI tests (Settings Hosts preset save/revert/close-wait/refusal-scroll/import-blocking, Settings Search,
     5-state suspended cause wording for Tensorlake session-owned, Tensorlake standalone, and Podman,
     `creation_question`, `hosts/setup.rs`, `wake_state.rs`), updating desktop goldens
     (`scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish`) if any rendered golden scene changes
     intentionally.
   - **Spec edits in PR 3:** `R-V9CHH` & `R-HW2HV` (`CONTRACT/tensorlake-hosts.md`), `R-NV79D`
     (`CONTRACT/environments-sandbox-sessions.md`), `R-GP73S` (`CONTRACT/settings-and-preferences.md`), `R-FCTN5`
     (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`), and `settings/tensorlake/CONTRACT.md` manifest edges
     (`implements_rules` for `R-AM9XZ`, `R-NV79D`; `depends` for `crates/gui/farhelm-gui/src/store`).
   - Add `releasing/changelog.d/<mnemonic>.md` (`kind: added`), optionally drop a brief factual pointer note in
     `website/docs-notes.d/` if helpful for the next docs refresh, and remove the covered `TODO.md` entry.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, changing `terminal-host` or
`agent-host` protocols — which is strictly forbidden without blocking for the maintainer — adding cross-host
target-approval plumbing, adding a startup sweep, or introducing provider branches outside `ProviderKind` /
`ProviderUi`), run a fresh-context review at the executing session's own model and effort using this exact charter,
supplying the original request, decisions, outline, current diff, and proposed departure:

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

Repeated corrective reviews of the same component also require reassessing its necessity before another repair round.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Checkout and resume protocol

- **The checkout:** This goal runs inside the checkout the executing session runs in, identified by the GitHub
  repository `scode/farhelm` (confirmed by checking that any remote of the nearest Git worktree or jj workspace
  containing the working directory points to `scode/farhelm`, compared by host, owner, and name). Confirm that first; if
  the nearest checkout does not match `scode/farhelm`, stop before the resume protocol, write nothing, and report the
  mismatch. All repository paths in this goal file are relative to that checkout root.
- **Resume protocol:** After claiming the plan per `plans/.agents/executing.md`, resolve the plan's record directory
  with `cargo xtask records path plan/disposable-auto-suspend` and invoke the `agent-resumeable` skill with that
  directory's `log.md`. If `log.md` already exists, read it in full and resume where the previous session left off,
  cross-checking against GitHub and VCS state rather than starting over; if it does not exist, start fresh.

## Execution mode

- **No-workhorse mode (explicitly chosen):** Do not send any unit of the executing agent's own decomposition to a weaker
  model or lower effort than its own. Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` (if
  galaxy-brain is active when this run starts, stop it).
- Same-model sub-agents at the executing agent's own model and effort are permitted at the executing agent's judgment
  (using separate worktrees or jj workspaces if concurrent writers would conflict; the executing session owns the
  `jjstack` stack and every PR).
- **Exempt required sub-agents (`plans/AGENTS.md`, "Sub-agents this file requires"):** The resume check, cold reads of
  Blocked questions and reports, spec-compliance review (at the executing session's own model), the per-PR review gate
  below, and the single final holistic user-facing text review (step 11, pinned to `gemini-4-neon` at `high` effort via
  Antigravity) are mandatory and exempt from any delegation restriction.

## PR discipline and validation

- Follow `jjstack` and `plans/.agents/executing.md` ("Executing one plan"): base on `main@origin` (or the plan's own
  open PRs on resume, never another plan's PRs), stay on the step-6 base without rebasing onto `main@origin` mid-run or
  before delivery, name bookmarks `plan/disposable-auto-suspend/<nn>-<short-name>`, keep PRs as drafts (never mark
  ready, never merge), and restructure rather than stacking fixups on top.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "TODO.md and FLAKES.md"),
  `.agents/test-evidence.md`, `.agents/validation.md`, and `.agents/test-authoring.md`.
- Never edit `plans/`, `efforts/`, or user-facing docs under `website/src/content/docs/` during execution.

## Review gate

Before finishing any PR in the stack, delegate an independent review to a **single fresh-context Opus 5.5 agent at high
effort** (explicit demand for model and effort; launch natively or via `scode-harness-shellout`, never pasting a raw
shell command here). Supply the checkout root, commit range/bookmark, output findings file in the executor's scratch
directory, `.agents/test-authoring.md` verbatim whenever tests or fixtures change, and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before pushing or delivering.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved with `realpath`):

- **Status file:** `farhelm-plan-disposable-auto-suspend-watchdog.json` in the parent directory of the executing
  checkout (never inside the `plan/disposable-auto-suspend` record directory).
- **Watched paths (`--path`):** checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, the
  executing session's scratch directory, and any extra worktree/build filesystem created later.
- **Settings:** 60-second interval and default alert levels (filesystem under 5 GiB free or under 25% for <20 GiB or
  under 10% while <20 GiB; memory under 10% available while <4 GiB).
- **Verification, harness wiring, acting on alerts, and lifecycle:** Follow `scode-build-goal`'s "Resource watchdog"
  section (verify on throwaway status files with `--interval 5` first; run observer + sampler via the harness's monitor
  mechanism or plain background fallback if unavailable; check before launches and at natural boundaries; act on
  `ALERT`/`WORSE`/`STALE`/`ERROR` immediately; stop owned monitors at close).

## Decision logging and unattended fallback

- Log consequential design or implementation decisions in `plan/disposable-auto-suspend`'s `log.md` with a scannable
  `DECISION` label and the alternatives considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no harness
  question tool, no approval prompt, no optional closing questions or offers of follow-up work. Resolve routine
  implementation forks within the agreed scope and log them as `DECISION`. If remaining work hits a decision only the
  maintainer can make (a material scope change, any discovery that shell-tab process inspection would require touching
  `terminal-host` or `agent-host` protocols, a weakened guarantee, or an unlisted rule change that needs the
  maintainer), push consistent work and block per `plans/.agents/executing.md`, step 10. Put things the maintainer
  should know and possible follow-ups in the delivery report.

## Done criterion

The goal is achieved when all three draft PRs exist on GitHub, each has passed its Opus 5.5 high review gate and
required validation checks, the step-11 whole-stack spec-compliance review and holistic user-facing text review have
passed, and the latest `## Decisions` entry (if any) is satisfied. Delivering the report (including the Wave 1 effort
reassessment summary) is the executor's closing step (`plans/.agents/executing.md`, step 11), not part of the goal.

## Effort

`efforts/disposable-environments-and-tensorlake-v1.md`

## Spec compliance

### Must honor

- **`R-48XTJ`** (`INTERNALS.md`), **`R-0GR9Q`**, **`R-H9ZJQ`**, **`R-C2J4H`**, **`R-J4KHV`**, **`R-EF34G`**,
  **`R-M46JE`** (`crates/farhelm-helm/src/environment/CONTRACT.md`, `INTERNALS.md`): Decide auto-suspend eligibility on
  exhaustive `ProviderKind::auto_suspend_when_idle()` and suspension-cause wording in `ProviderUi` (`environment_ui.rs`,
  delegated from `hosts/identity/phase.rs`), updating `environment/mod.rs`'s map; never compare providers or use
  `place_host()` / host-kind proxies in shared code.
- **`R-4DZA6`** (`crates/farhelm-helm/src/sessions/CONTRACT.md`): Hook `crate::attention::terminal_input` after
  `if !counts { return; }` so passive `Focus`/pointer-motion/`Wheel`/resize/config frames never reset the idle clock and
  no terminal input payload is inspected.
- **`R-S6GA7`**, **`R-CWTPV`**, **`R-PKF9T`**, **`R-KT45S`**, **`R-7NVTN`**, **`R-RVEBF`**, **`R-YNDD0`**
  (`INTERNALS.md`): Run auto-suspend, `put_preferences` (`run_owned`), and in-flight mutation guards on server-owned
  tasks; keep policy in the owning helm and `farhelm-supervisor` provider-free; add no startup sweep or inter-process
  lock; update and clear `(environment_suspended_at, environment_suspend_cause)` together; log auto-suspend decisions
  and failures with `tracing`.
- **`R-2N1JJ`**, **`R-CZJE4`**, **`R-0GZCQ`** (`CONTRACT/global.md`), **`R-N7GHQ`**, **`R-1QVQG`**, **`R-AHFM9`**
  (`CONTRACT/host-operation-waits.md`): Spawn per-host recheck/suspend tasks so one slow host's `ListSessions` or
  60-second `Suspend` never stalls other hosts, `GET /api/sessions`, or terminal I/O.
- **`R-4TF9J`** (`CONTRACT/environments-sandbox-sessions.md`), **`R-JGN2F`** (`CONTRACT/tensorlake-hosts.md`),
  **`R-JXX48`** (`environment/CONTRACT.md`): Never resume any suspended environment automatically.
- **`R-G76VW`**, **`R-D7275`**, **`R-KGN2Y`**, **`R-ZCW1J`**, **`R-N6RSX`**, **`R-14BD4`**, **`R-39JPZ`**, **`R-PKRT6`**
  (`CONTRACT/environments-sandbox-sessions.md`), **`R-HBM0E`** (`CONTRACT/tensorlake-hosts.md`): Keep the 2-minute
  silence deadline and Tensorlake's disconnected timeout fallback, snapshot-storage billing disclosures, suspended card
  heading/Resume controls, and standalone suspended explanation line
  (`**<host> is suspended; this session continues when it resumes**`).
- **`R-CCZG5`**, **`R-N0VYH`**, **`R-5Y41Z`**, **`R-KND66`**, **`R-QNYE5`**, **`R-0QQ0X`**, **`R-G5ZC9`**,
  **`R-H0WDZ`**, **`R-KS7NC`**, **`R-YRP81`**: Inhibit auto-suspend while single or grouped `Stop` / `Stop and suspend`
  (or any session mutation) is in flight, reset `idle_since` on guard drop, and keep manual Suspend / Stop-and-suspend
  confirmation semantics intact.
- **`R-12H9H`** (`session_list/CONTRACT.md`), **`R-3N5WK`** (`CONTRACT/session-status-row.md`), **`R-PR742`**
  (`helm/session_list/CONTRACT.md`): Inspect raw supervisor `SessionInfo.status` from the fresh live `ListSessions` RPC
  (never cached carry-over or `effectively_waiting`), so a `blocked` session with raw `Running` status always blocks
  auto-suspend while `Waiting` counts as idle.
- **`R-3R5N9`**, **`R-A4G88`**, **`R-5BZGG`**, **`R-6J06Y`**, **`R-B4C16`**, **`R-DMR7M`**, **`R-Y79SG`**,
  **`R-QHKRK`**: Hold `try_host_provision_lock` across live `ListSessions` recheck and `change_locked` (so concurrent
  wakes still get `HOST_BUSY_HEADER` and retry), release holds on failure, and keep no polling while connected.
- **`R-XQSR9`**, **`R-YDKKK`**, **`R-YQD2C`**, **`R-3F6RH`**, **`R-92SCR`**, **`R-VDPNA`**, **`R-7D4YH`**,
  **`R-R87KW`**, **`R-DRTZS`**, **`R-CC2S1`**, **`R-7J8AC`**, **`R-W79B6`**, **`R-GTD84`**: Migrate `helm.db` 112 → 113
  cleanly without rebuilding `hosts` and with byte-for-byte fresh-vs-migrated DDL parity; carry
  `idle_auto_suspend_minutes` and reset both runtime suspend columns to `NULL` in config bundles; keep
  `tensorlake_sandbox` untouched.
- **`R-ZGAE8`**, **`R-0SDB4`**, **`R-ZV6NH`**, **`R-3FF5Q`**, **`R-Q2CWP`**, **`R-FFHBA`**: Store
  `idle_auto_suspend_minutes` in singleton `preferences` (not `tensorlake_account`), support sparse patch + `null`
  default reset, bump the data-free fleet feed on commit, and never count `auto_suspend`'s subscription as a GUI window.
- **`R-1FQYB`** (`CONTRACT/environments-sandbox-sessions.md`), **`R-KVBRQ`** (`gui/hosts/INTERNALS.md`): Update
  `environment_ui.rs::creation_question` / `launch_help` and `hosts/setup.rs::USAGE_CREDITS_NOTE` (within its single
  callout) to accurately describe connected idle auto-suspend alongside Tensorlake's disconnected timeouts.
- **`R-JTDBW`**, **`R-2KR14`**, **`R-2743Q`**, **`R-NR1D5`**, **`R-818J3`**, **`R-4EZSC`**, **`R-5QYXT`**,
  **`R-ZAXXN`**, **`R-FN7TM`**, **`R-EJJ1R`**, **`R-6R5W6`**, **`R-A39SS`**, **`R-AP3N5`**
  (`CONTRACT/settings-and-preferences.md`, `gui/settings/INTERNALS.md`): Index the Settings → Hosts preset picker in
  `settings/search.rs`, reveal it on selection, and wire it into close-wait, refusal-scroll, and config-import blocking.
- **`R-K8ZS0`**, **`R-9Z36J`**, **`R-1WSEW`**, **`R-0MWZD`**, **`R-NADRT`**, **`R-4EK5D`**, **`R-ETMN8`**,
  **`R-SAQ39`**, **`R-NJES0`**, **`R-8MRC4`**, **`R-C3KTG`**, **`R-07KG1`**, **`R-WKWRY`**: Keep auto-suspended hosts
  out of sidebar attention and out of the rail billing count once confirmed `Suspended`, keep `wake_state.rs`
  re-suspension detection accurate, format timestamps via `local_time::stamp`, keep all timers/clocks in the helm, and
  keep clippy green.
- **`R-BHMV9`**, **`R-62WE3`**, **`R-HECB1`**, **`R-5MTN3`**, **`R-GHG95`** (`crates/farhelm-proto/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`): Bump helm–supervisor `PROTOCOL_VERSION` (107 → 108) with golden tests and zero
  changes to `crates/terminal-host` or `crates/agent-host`.
- **`R-NGYDM`**, **`R-0H7FC`**, **`R-VW8GB`** (`helm/manager/CONTRACT.md`), **`R-YVY2M`** (`environment/CONTRACT.md`):
  Cancel `auto_suspend` cleanly on helm shutdown without suspending hosts, and keep `farhelm-supervisor` provider-free.

### Must change

#### Maintainer-confirmed rule changes (confirmed on the planning questions page; record in `spec-lore/HISTORY.md` per `R-SMCM7`)

1. **`R-QC2AG`** (`CONTRACT/security.md`, Category 1 — PR 2):
   - **Current summary:**
     `With a Tensorlake API key saved, the helm calls Tensorlake's REST API with it as bearer token, only for the Tensorlake actions the user takes (list in detail).`
   - **Planned summary:**
     `With a Tensorlake API key saved, the helm calls Tensorlake's REST API with it as bearer token for the Tensorlake actions the user takes, for status checks on registered sandboxes before dialing or while suspended/suspending, and for idle auto-suspend of covered billed sandboxes when enabled (list in detail).`
     _(Reconcile detail list with all current Tensorlake actions: Test, Add host/setup, build/prepare, session
     launch/delete, manual Suspend/Resume, leftover listing/deletion, status probes, and idle auto-suspend.)_
2. **`R-4MQ7F`** (`CONTRACT/agent-integration.md`, Category 3 — PR 2):
   - **Current summary:**
     `Wrong status must be cosmetic only: status detection never gates or delays the user's interaction with the terminal (one narrow exception: R-6Z7RJ).`
   - **Planned summary:**
     `Wrong status never gates or delays the user's own typing in the terminal; its non-cosmetic uses are limited to Restart/Suspend prompts (R-4ANQM, R-0AT2H), agent-requested prompt delivery (R-6Z7RJ), and idle auto-suspend of covered billed environments (R-AM9XZ).`
   - **Current detail:** `The one exception is agent-requested prompt delivery (R-6Z7RJ).`
   - **Planned detail:** Update alongside the summary to list Restart/Suspend prompts (`R-4ANQM`, `R-0AT2H`),
     agent-requested prompt delivery (`R-6Z7RJ`), and idle auto-suspend (`R-AM9XZ`), noting that active terminal input
     resets the idle clock so status detection never gates or delays user typing.
3. **`R-0AT2H`** (`CONTRACT/environments-sandbox-sessions.md`, Category 3 — PR 2):
   - **Current summary:**
     `Status decides whether Suspend asks about activity; a wrong reading can skip or add that question, and Suspend still preserves frozen processes.`
   - **Planned summary:**
     `Status decides manual Suspend's activity prompt and feeds idle auto-suspend's fresh live host check; a wrong reading can skip or add that prompt, or suspend an active session after the idle timeout, while Suspend still preserves frozen processes.`
     _(Detail records the fresh live `ListSessions` recheck and accepted heuristic-status gap, mitigated by
     terminal-input reset and lossless Resume.)_
4. **`R-AM9XZ`** (`CONTRACT/environments-sandbox-sessions.md`, Category 3 — PR 2):
   - **Current summary:**
     `An open supervisor connection counts as Tensorlake activity; Farhelm adds no idle timer and relies on Tensorlake's 30-minute idle timeout.`
   - **Planned summary:**
     `While connected, Farhelm automatically suspends an idle billed sandbox (session-owned or standalone) after the configured idle timeout (default 30 minutes; configurable or off in Preferences) once a fresh live host check confirms no blocking activity is present. After the helm disconnects, Tensorlake's own disconnected idle timeout remains the fallback (30 minutes for session sandboxes, R-KGN2Y; 24 hours on Usage Credits for standalone hosts, R-5NZCP/R-V9CHH).`
     _(Detail records the confirmed blocking signals: non-Connected/unhealthy/truncated listing, raw `Running`/`Unknown`
     sessions, extra shell tabs with running or unverifiable child processes, in-flight provisioning/session mutations,
     pending asking-host approvals, and counted terminal input resetting the clock; `Waiting` sessions, idle open shell
     tabs, and zero-session idle hosts are eligible; `R-G76VW` remains the disconnected fallback.)_
5. **`R-655AB`** (`CONTRACT/tensorlake-hosts.md`, Category 3 — PR 2):
   - **Current summary:** `Farhelm does not suspend a sandbox automatically.`
   - **Planned summary:**
     `Farhelm automatically suspends idle billed Tensorlake sandboxes (both standalone and session-owned) after the configured idle timeout in Preferences, unless turned off (blocking activity signals in R-AM9XZ).`

#### Routine spec edits (follow directly from settled behavior)

6. **`R-X1JQC`** (`CONTRACT/durability-and-upgrades.md`, PR 2):
   - **Current detail:** Cites `Beyond R-AM9XZ (an open supervisor connection counts as Tensorlake activity)` and only
     Tensorlake's disconnected 30-minute timeout.
   - **Planned detail:** Update the stale parenthetical and note Farhelm's connected idle auto-suspend for both
     session-owned and standalone billed sandboxes alongside Tensorlake's disconnected idle timeout fallback.
7. **`R-VX6TW`** (`CONTRACT/environments-sandbox-sessions.md`, PR 1):
   - **Current summary:**
     `Existing host wording covers suspend transitions and when suspension was noticed, without inventing who suspended it.`
   - **Planned summary:**
     `Host and suspended-card wording reports suspend transitions, suspension time, and persisted cause (user, Stop and suspend, idle auto-suspend, or unknown) without inventing a cause for migrated legacy rows or externally observed suspensions or overwriting a known cause on an idempotent request.`
8. **`R-6HA0W`** (`CONTRACT/tensorlake-hosts.md`, PR 1):
   - **Current summary:**
     `Farhelm's own Suspend shows **Suspending…** with a spinner and elapsed time until confirmation. An early failure shows its error and reconnects. For a suspension already underway, Farhelm shows when it noticed it without attributing the request.`
   - **Planned summary:**
     `Farhelm's own Suspend shows **Suspending…** with a spinner and elapsed time until confirmation, then **Suspended** with completion time and recorded cause. An interactive Suspend early failure shows its error and reconnects; an idle auto-suspend failure reconnects and logs only. For a suspension already underway, Farhelm shows when it noticed it without attributing the request.`
     _(Keep the 2026-12-20 observed-suspending wording verbatim in detail.)_
9. **`R-EGQGR`** (`CONTRACT/tensorlake-hosts.md`, PR 1):
   - **Current detail:** Distinguishes only Farhelm's own Suspend completion time vs noticed time.
   - **Planned detail:** Update attribution sentences to report recorded completion time and cause (`User`,
     `Stop and suspend`, `Idle`, or unattributed `Unknown` for migrated rows), or observation time without attribution
     for external suspensions (`R-VX6TW`).
10. **`R-V9CHH` & `R-HW2HV`** (`CONTRACT/tensorlake-hosts.md`, PR 3):
    - **Current `R-V9CHH` summary:**
      `The Tensorlake section notes that on the Usage Credits plan Tensorlake suspends an ordinary host sandbox after 24 hours without a Farhelm connection.`
    - **Planned `R-V9CHH` summary:**
      `The Tensorlake section notes Farhelm's configurable connected idle auto-suspend alongside Tensorlake's disconnected idle timeouts (24 hours on the Usage Credits plan for an ordinary host sandbox, 30 minutes for a session sandbox).`
    - **Current `R-HW2HV` detail:** Notes only the 24-hour disconnected Usage Credits timeout in the Add host sandbox
      confirmation callout.
    - **Planned `R-HW2HV` detail:** Update to note Farhelm's connected idle auto-suspend alongside Tensorlake's 24-hour
      disconnected Usage Credits timeout inside the single callout (`R-KVBRQ`).
11. **`R-NV79D`** (`CONTRACT/environments-sandbox-sessions.md`, PR 3):
    - **Current summary:**
      `Session sandboxes are always created with a fixed 30-minute idle timeout, which the creation switch's help explains.`
    - **Planned summary:**
      `Session sandboxes are always created with Tensorlake's fixed 30-minute disconnected idle timeout, which the creation switch's note explains alongside Farhelm's configurable connected idle auto-suspend.`
12. **`R-QSAZ4`** (`CONTRACT/settings-and-preferences.md`, PR 1):
    - **Current detail:** Roster of shared preferences omits idle auto-suspend duration.
    - **Planned detail:** Add the idle auto-suspend timeout for billed environments to the shared preferences roster.
13. **`R-GP73S`** (`CONTRACT/settings-and-preferences.md`, PR 3):
    - **Current summary:**
      `Failed newest saves of quick-launch naming, frame colors, link-click behavior, trust-hint visibility, host confirmations and opt-out-on revert and show an adjacent error (exceptions in detail).`
    - **Planned summary & detail:** Add `idle auto-suspend` to the list of immediate-save settings that revert and show
      an adjacent error on failure.
14. **`R-FCTN5`** (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`, PR 3):
    - **Current detail:** Lists switches and the Terminal link choice for close-refusal scroll.
    - **Planned detail:** Include the Hosts idle auto-suspend control alongside switches and the Terminal link choice.
15. **`R-XNSEJ`** + new preference-field rule (`crates/farhelm-helm/src/preferences/CONTRACT.md`, PR 1):
    - Widen `R-XNSEJ` (both summary and detail) to cover out-of-range `idle_auto_suspend_minutes` (refused with 400,
      never clamped; invalid stored value reads back as unset), and add a feature-field rule for nullable
      `idle_auto_suspend_minutes` (`None` = 30m default, `0` = Off, `5..=1440`, sparse patch, `Carried` in config
      bundles, commit bumps fleet feed).
16. **Podman non-auto-suspend & shared cause persistence** (`CONTRACT/environments-containers.md`, PR 1):
    - Add/update a rule stating explicitly that Farhelm does not auto-suspend Podman containers on idle while persisting
      their provider-neutral suspension timestamp and cause (`User`, `Stop and suspend`, `Unknown`).
17. **Tensorlake persistence/attribution module rules** (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`: `R-7N8FT`,
    `R-EKMKD`, `R-GF62C`; `crates/farhelm-helm/src/tensorlake/INTERNALS.md`: `R-64JQC`, `R-A45XP`, `R-YYZ4M`, `R-2VHQK`,
    `R-J5KTT` — PR 1):
    - Update all eight from timestamp-only Tensorlake attribution to provider-neutral
      `(environment_suspended_at, environment_suspend_cause)`, explicitly reversing `R-64JQC` so an idempotent Suspend
      (`transitioned == false`) preserves valid saved `(timestamp, cause)` and leaves externally observed suspensions
      `Unknown`.
18. **Provider-neutral environment rules** (`crates/farhelm-helm/src/environment/CONTRACT.md` — PR 1 & PR 2):
    - Add rules for (a) provider-neutral suspension timestamp & cause persistence across providers with idempotent
      non-overwrite and `Unknown` preservation (PR 1), (b) exhaustive `ProviderKind::auto_suspend_when_idle` (PR 2,
      alongside its first consumer per `R-M46JE`), and (c) helm-owned idle auto-suspend timer, per-host non-blocking
      execution, lock-held live `ListSessions` recheck with pre- and post-RPC in-helm inhibitor checks, cancel, failure
      backoff, and no auto-resume (PR 2).
19. **Wire protocol & supervisor `ListSessions` tab-sampling rules** (`crates/farhelm-proto/CONTRACT.md` and
    `crates/farhelm-supervisor/src/service/CONTRACT.md`, PR 1):
    - Document `PROTOCOL_VERSION` 108 adding `TabInfo.has_running_children: bool` in `crates/farhelm-proto/CONTRACT.md`
      (and `spec-lore/crates/farhelm-proto/HISTORY.md`).
    - Update `R-MQYER` in `crates/farhelm-supervisor/src/service/CONTRACT.md` with the explicit on-demand `ListSessions`
      exception, and add an explicit rule in `crates/farhelm-supervisor/src/service/CONTRACT.md` specifying on-demand
      `spawn_blocking` `procs::snapshot()` computation of `TabInfo.has_running_children` in `ListSessions` (only when
      live tabs exist, skipping zombies, failing closed on snapshot errors / Linux `soft_errors` / unavailable anchors /
      `Listed::Held` rows, single-session replies leaving `false`, and accepted gap for double-forked daemons).
20. **Manifest honesty updates** (PR 1 / PR 2 / PR 3):
    - `crates/farhelm-supervisor/src/service/CONTRACT.md` (PR 1): add `"crates/farhelm-supervisor/src/procs"` to
      `depends` (on whichever supervisor module imports `crate::procs::snapshot()`).
    - `crates/farhelm-helm/src/preferences/CONTRACT.md` (PR 1 / PR 2): add `implements_rules` for `R-AM9XZ`, `R-655AB`
      and `depends` on `crates/farhelm-proto` and `crates/farhelm-proto/src/launch`.
    - `crates/farhelm-helm/src/environment/CONTRACT.md` (PR 2): add `implements_rules` for `R-QSAZ4`, `R-4MQ7F`,
      `R-X1JQC` (not `R-QC2AG`, since `"security"` is already in `implements`; add `depends` on
      `crates/farhelm-helm/src/preferences` if imported).
    - `crates/farhelm-helm/src/approvals/CONTRACT.md` (PR 2): add `implements_rules` for `R-NQMYN`, `R-AM9XZ`,
      `R-655AB`.
    - `crates/farhelm-helm/src/session_list/CONTRACT.md` (PR 2): add `implements_rules` for `R-AM9XZ`, `R-655AB` and
      `depends` on `crates/farhelm-helm/src/sessions`.
    - `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` (PR 3): add `implements_rules` for `R-AM9XZ`,
      `R-NV79D` and `depends` on `crates/gui/farhelm-gui/src/store`.

### Concern checklist answers

- **`R-3BX7G`** (helm–supervisor wire messages/protocol): **Yes** — opened `crates/farhelm-proto/CONTRACT.md`
  (`R-BHMV9`, `R-62WE3`, `R-5MTN3`) and `CONTRACT/durability-and-upgrades.md` (`R-HECB1`).
  `TabInfo.has_running_children` bumps helm–supervisor `PROTOCOL_VERSION` 107 → 108.
- **`R-6D400`** (`terminal-host` / `agent-host` protocols, client tags, hello negotiation, adoption/replay, snapshots):
  **No** — zero changes to `crates/terminal-host` or `crates/agent-host`; shell-tab child detection uses the
  supervisor's existing `HostTerminal::status().anchor()` and `procs::snapshot()`.
- **`R-RDJKN`** (`get.farhelm.io` / `farhelm.io` / feedback): **No**.
- **`R-ZM4W8`** (restart durability, schemas, stored data, defaults): **Yes** — opened
  `CONTRACT/durability-and-upgrades.md` (`R-CC2S1`, `R-W79B6`, `R-7J8AC`, `R-14F9Q`, `R-X1JQC`),
  `crates/farhelm-helm/src/store/CONTRACT.md` (`R-XQSR9`, `R-92SCR`, `R-YDKKK`, `R-YQD2C`),
  `crates/farhelm-helm/src/preferences/CONTRACT.md` (`R-XNSEJ`), and `crates/farhelm-helm/src/tensorlake/INTERNALS.md`
  (`R-A45XP`). Schema 112 → 113 migrates `hosts.tensorlake_suspended_at` to `environment_suspended_at` +
  `environment_suspend_cause` (`Unknown` for migrated rows) and adds portable `preferences.idle_auto_suspend_minutes`.
- **`R-QMPWJ`** (older farhelm session / resumed conversation / moved or deleted path): **No**.
- **`R-C5698`** (installer / updater / uninstall / release site): **No**.
- **Path-independent concerns:**
  - Wire/schema/fixtures: **Yes** (helm–supervisor `PROTOCOL_VERSION` 108, `helm.db` schema 113,
    `HostStateView::Suspended`, `Preferences`, `checkout_config.rs` schema test; contracts opened above).
  - Restart durability: **Yes** (`CONTRACT/durability-and-upgrades.md` `R-X1JQC`, `R-4TF9J`, `R-S5M76`: idle clocks
    reset fresh on helm start; suspended sandboxes stay suspended).
  - Installer/updater/Mac bundle/release site: **No**.
  - Agent CLI/terminal surface: **No**.
  - Outbound connection / credential flow / trust / destructive: **Yes** (`CONTRACT/security.md` `R-QC2AG`,
    `CONTRACT/global.md` `R-X654M`: background bearer-authenticated Tensorlake Suspend API call when idle auto-suspend
    is enabled; maintainer-confirmed above; non-destructive).
  - Per-harness / per-provider branches outside mapped homes: **No** (exhaustive
    `ProviderKind::auto_suspend_when_idle()` and `ProviderUi`).

### Execution-time compliance review

Run the execution-time spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change discovered during
execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step
10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
runtime checks.

## Release note

No release note needed.
