# Sandbox and container build errors

## Dependencies

This plan runs `(after container-recipe-diagnostics.md, host-ssh-error-clarity.md)`. Wait for both plans to land on
`main` first:

- `container-recipe-diagnostics.md` modifies container recipe build diagnostics, `settings/recipes/places.rs`, and
  `settings/containers.rs`.
- `host-ssh-error-clarity.md` modifies `crates/farhelm-helm/src/manager.rs` (`peer_text` and diagnostics),
  `crates/gui/farhelm-gui/src/hosts/progress.rs` (multi-line step and run messages),
  `crates/gui/farhelm-gui/src/hosts/progress/card.rs`, `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, and
  `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (and may also use its multi-line helper in
  `crates/gui/farhelm-gui/src/hosts/add.rs` or `crates/gui/farhelm-gui/src/hosts/settings.rs`). When PR 2 runs, replace
  the multi-line helper that `host-ssh-error-clarity.md` added with `HostSentence::host_lines` and switch every caller
  it has (`phase::failure_line`, `hosts/progress.rs`, `hosts/progress/card.rs`, `session_pane/unavailable.rs`, and
  `hosts/add.rs` or `hosts/settings.rs` if they use it), keeping their previews (`R-1JGF5`) and behavior, so that one
  implementation remains (`R-1CA9Z`).

## Project identity and checkout check

This goal targets the GitHub repository `scode/farhelm`.

Before doing anything else — and before starting the resume protocol or writing any file — confirm that the nearest Git
worktree or jj workspace containing the executing session's working directory (including a `.git` file, never falling
back to an enclosing checkout) has a remote pointing at `scode/farhelm` on GitHub (comparing host, owner, and repository
name; SSH and HTTPS URLs with or without `.git` all match). If it does not, stop immediately, write nothing (not even
the working log), and report that the goal must be started inside a checkout of `scode/farhelm`.

Every repository path in this goal is relative to the root of the checkout the executing session runs in.

## Goal and acceptance criteria

Improve error and build-progress clarity for Tensorlake sandboxes and rootless Podman containers across four verified
user-experience findings from the User experience tweaks effort:

1. **Multi-line build, Podman, and host-setup errors (`host-errors-show-line-break-codes.md`):** The helm already
   preserves line breaks in multi-line recipe build and Podman failure output
   (`crates/farhelm-helm/src/tensorlake/shell.rs`, `crates/farhelm-helm/src/environment/podman_probe.rs`,
   `crates/farhelm-helm/src/environment/podman.rs`), while the GUI passes those strings through `.host(...)`, displaying
   `<U+000A>` visually and in accessible names. Add one `HostSentence` builder method
   (`HostSentence::host_lines(&HostText)`) in `crates/gui/farhelm-gui/src/host_text.rs` that splits `raw()` on `'\n'`,
   appends each line as its own escaped, direction-isolated `.host(&HostText::from_host(line))`, and inserts the app's
   own `.text("\n")` between lines. Keep it one `HostSentence` (one element ID per `R-SAMRN`, one accessible name, one
   live-region announcement per `R-Q8HQG` and `R-AMCX3`), and ensure a single-line message appends exactly one
   `Part::Host` so every caller — including standalone RTL values through `label_element()` (`R-V21EK`) — renders
   identically to today. Wire `host_lines` across:
   - `crates/gui/farhelm-gui/src/settings/recipes.rs` (`Line::sentence`, for failure text only: the failed snapshot
     build's message, the failed preparation's message in `settings/recipes/prepared.rs`, and the unavailable reason in
     `settings/recipes/build.rs`, for example through a separate `Words` variant). The other host values it draws — such
     as a recipe's image, snapshot ID, login user, and agent versions — are one-line values and keep `.host(...)`
     (`R-BHA03`);
   - `crates/gui/farhelm-gui/src/settings/recipes/places.rs` (`place.reason` in `image_line`);
   - `crates/gui/farhelm-gui/src/settings/containers.rs` (`failure_line`, covering host, leftover-list, and
     leftover-delete failures);
   - `crates/gui/farhelm-gui/src/launcher/view/placement.rs` (`row.reason` in `place_note_words`);
   - `crates/gui/farhelm-gui/src/launcher/view.rs` (the `.host(words)` calls building the launcher refusal, keeping
     `refusal_alert`'s signature and single live announcement intact);
   - `crates/gui/farhelm-gui/src/launcher/launch/wake.rs` (`refusal`, the reason after the provider's lead when a launch
     could not start or resume its host, for both the immediate refusal and the late tagged failure; `R-ESEV3`,
     `R-Q8HQG`, `R-KJ5VF`);
   - `crates/gui/farhelm-gui/src/notices.rs` (`WaitingLaunch::sentence`, `detail`, so uncertain environment launch
     banners match the launcher alert per `R-Q8HQG` and `R-V5WP6`);
   - `crates/gui/farhelm-gui/src/hosts/progress.rs` (`step_row` and the failed run message in `run_section`) and every
     caller of the multi-line helper `host-ssh-error-clarity.md` added (`phase::failure_line`, `hosts/progress/card.rs`,
     `session_pane/unavailable.rs`, and `hosts/add.rs` or `hosts/settings.rs` if used), keeping whole-line tail previews
     (`R-1JGF5`) so one implementation remains (`R-1CA9Z`);
   - `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`: the start-failure reason in `stopped_line`; the
     delete-failure reason in both `host_evidence` (used by Hosts) and `evidence` (used by the session unavailable
     card); and `last_error` in `evidence`'s `Connecting` and `Unreachable` arms, which Hosts, the progress card, and
     the session card share (`R-27AG8`, `R-HH78C`, `R-08DR0`, `R-PJQMQ`);
   - `crates/gui/farhelm-gui/src/session_list/attention.rs`: the failed-delete reason in the row (through
     `label_element()` so a one-line RTL reason keeps its direction per `R-V21EK`), its hover help, and its accessible
     name (`R-4S0RT`, `R-EQYJ5`);
   - The reason in a refused host or session action, which can carry Podman's output:
     `crates/gui/farhelm-gui/src/hosts.rs` (the refusal lines under a Hosts row),
     `crates/gui/farhelm-gui/src/hosts/remove.rs` (`refused_line`), `crates/gui/farhelm-gui/src/hosts/refusal.rs` (the
     reason), and `crates/gui/farhelm-gui/src/session_list/outcome.rs` (`sentence`: `line.message`, and `line.detail` of
     a Stop and suspend outcome (`Work::StopAndSuspend`), which can be the provider's error), keeping a missing agent
     registration's ID (`Work::Restart` detail), names, destinations, and titles beside it on `.host(...)` (`R-XTYXT`,
     `R-BHA03`);
   - `crates/gui/farhelm-gui/src/rail_notices.rs` (`late_entry`, for failed agent environment launches, late
     whole-environment Delete failures, and late session problems). A Delete or Replace cleanup notice
     (`NoticeContent::LateDelete` with `problem: None`, chosen at the `LateDelete` arm in `entry()` rather than from
     `late_entry`'s `problem` argument, since agent launch failures and late environment Deletes also pass `None`) keeps
     `.host(...)`: it is one sentence that names a path (`R-74JV4`, `R-BBMQG`, `R-W9SPS`). Bare carriage returns (`\r`),
     tabs, direction controls, invisible characters, and literal `<U+` sequences on every line must remain visibly
     escaped in both painted text and accessible names (`R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-SAH7V`, `R-QBDF0`,
     `R-99X1Y`). Update `R-BHA03` in `crates/gui/farhelm-gui/src/components/CONTRACT.md` in the same PR to record when
     callers may keep line breaks.

2. **Container host machine named on status timeout (`container-error-hides-offline-host-machine.md`):** When a
   container's pre-dial status check (`BeforeDial::CheckingStatus`) hits the 20-second attempt timeout in
   `crates/farhelm-helm/src/manager.rs`, the failure currently says
   `"the connection attempt did not complete within 20s: checking host status"`, which hides which machine runs the
   container. Route `BeforeDial::CheckingStatus` timeout detail through an exhaustive provider helper
   `status_timeout_detail` in `crates/farhelm-helm/src/environment/mod.rs` (`R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`), reading
   the container host's display name and state from `ConnectionManager::snapshots()` (which already applies
   `HostRow::display_name()` per `R-SD8RV` and `sealed_state`, without adding a new manager lookup method or blocking on
   another host per `R-AHFM9`, `R-1QVQG`):
   - For a host-backed environment (Podman container), always name the failed step (the container status check,
     `R-FNM4N`) and the container host by its current display name (alias when set, never its raw SSH destination behind
     an alias):
     - If the container host is a remote host and is **not** `HostState::Connected { .. }`:
       `"<display name>, which runs this container, did not answer the container status check (<plain state words>)"`
       (for example,
       `"Build machine, which runs this container, did not answer the container status check (unreachable)"`), using
       exhaustive plain display words for the state (never `HostState::phase()`'s kebab-case codes) as context without
       claiming the host connection is the proven cause (`R-3B3G0`).
     - If the container host is `HostState::Connected { .. }` or is the local host (`HostKind::Local`, display name
       `"this machine"`, `R-DA25B`): `"the container status check on <display name> did not finish"`, so Farhelm never
       falsely tells the user a connected machine or their own computer "did not answer" (`R-0GZCQ`, `R-FNM4N`).
     - If the manager no longer has that container host: keep `"checking host status"`.
   - For Tensorlake: keep `"checking host status"` unchanged. Update `R-6Y9YG` in
     `crates/farhelm-helm/src/manager/INTERNALS.md` in the same PR.

3. **Environment launch attach timeout includes the last connection error
   (`environment-launch-timeout-hides-cause.md`):** When a new sandbox or container session launch times out waiting 30
   seconds for its supervisor to connect (`crates/farhelm-helm/src/provisioning/service.rs`, `wait_for_supervisor`,
   called from `crates/farhelm-helm/src/provisioning/tensorlake_add.rs`, `environment_session_steps`), cleanup deletes
   the fresh environment and its Hosts entry, leaving only
   `"Not launched. timed out waiting for the supervisor to connect"`.
   - Mark the attach timeout `BackendFailure` in `wait_for_supervisor`
     (`crates/farhelm-helm/src/provisioning/service.rs` and `crates/farhelm-helm/src/provisioning/backend.rs`) with
     `timed_out: true` while keeping its existing message text so Setup, Update, and standalone Add host stay unchanged
     (`R-SWJ9D`).
   - In `environment_session_steps` (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs`), read
     `let setup_state = self.manager.state(host);` immediately before `self.manager.release_hold(host, true)` (checking
     whether the existing `setup_state` capture for `finish_session_launch` already serves here). When
     `self.attach_supervisor(host, &target).await` returns `Err(failure) if failure.is_timeout()`, read the host's
     current manager state once: if it differs from `setup_state` (excluding the pre-attach setup placeholder) and still
     shows `HostState::Connecting { last_error: Some(_), .. }` or `HostState::Unreachable { last_error, .. }`, take that
     public connection diagnosis (never `connection_failure.detail` or `connection_failure.sign_in` per `R-9AFPY`,
     `R-H3RQE`, `R-XTWEW`, `R-7WGKD`, `R-F96FM`, `R-Q0BDK`; no destination redactor is needed since `R-SD8RV` permits
     SSH's own error text to name the address).
   - Leave out advice or promises about a host that stays, such as `Delete this host`, `Update`, a supervisor start
     command, `Farhelm connects once it is running`, or Tensorlake's save-its-key-or-delete-this-host step
     (`out_of_sight`), and keep the diagnosis (for example, when the new container or sandbox disappears or is changing
     state during Attach, when a failed dial carries `out_of_sight`, or when SSH exits 75). Decide this where that text
     is composed (in `crates/farhelm-helm/src/environment/podman.rs` and `crates/farhelm-helm/src/tensorlake/hosts.rs`,
     carried helm-internally through `crates/farhelm-helm/src/manager.rs` rather than on `HostStateView`, keeping
     provider-specific decisions in exhaustive helpers per `R-48XTJ`), never by matching the finished text (`R-0GZCQ`,
     `R-DS5H8`, `R-0NTQR`). Hosts keeps its full text (`R-BPR6W`, `R-K6QAM`, `R-NH767`, `R-V5KSH`, `R-08DR0`). Because
     `host-ssh-error-clarity.md` already leaves the start command and `Update` advice out of `last_error` for entries
     Update accepts (which includes every new sandbox; containers never reach that arm), do not change
     `manager.rs::ssh_failure_detail` for them.
   - Format the timeout sentence via an exhaustive provider helper `launch_attach_timeout` in
     `crates/farhelm-helm/src/environment/mod.rs`:
     - with a post-attach diagnosis:
       `"Farhelm could not connect to the new <sandbox|container> within 30 seconds: <diagnosis>. Launch again."`
       (joining without doubling a trailing period — handling both plain trailing `.` and quoted trailing `."` cleanly);
     - without a post-attach diagnosis:
       `"Farhelm could not connect to the new <sandbox|container> within 30 seconds. Launch again."` Add a new rule
       after `R-0NTQR` in `crates/farhelm-helm/src/environment/CONTRACT.md` in the same PR (minting the ID with
       `python3 -B scripts/spec-for new-id`).

4. **Plain build step labels and failing step names during Add host (`add-host-shows-raw-build-steps.md`):** In
   `crates/farhelm-helm/src/tensorlake/build.rs`:
   - `join_or_build_missing` (called by `ensure_snapshot`) currently publishes `format!("Snapshot build: {step:?}")`,
     exposing raw Rust enum variant names without a step count. Publish `"Building snapshot: {} (step {} of {})"` using
     `BuildStep::label()`, `BuildStep::number()`, and `BuildStep::COUNT` (matching `settings/recipes.rs` and
     `ensure_prepared_snapshot_inner`).
   - `join_or_build_missing` and `ensure_prepared_snapshot_inner` currently bail with only `failure.message`, dropping
     which step failed. Include the failing step's plain label and step count in the returned error while keeping the
     stored `failure.message` bare (`R-8YH0K`, `R-WNNMX`, `R-DKE2D`, `R-K9DPW`):
     - `"Snapshot build failed while {} (step {} of {}): {}"` (`failure.step.label()`, `failure.step.number()`,
       `BuildStep::COUNT`, `failure.message`);
     - `"Snapshot preparation failed while {} (step {} of {}): {}"` (`failure.step.label()`, `failure.step.number()`,
       `PrepareStep::COUNT`, `failure.message`).

**Excluded as already fixed on `main`:** `rejected-key-message-omits-settings.md` was resolved in PR #7008
(`crates/farhelm-helm/src/tensorlake/api.rs`, approved 2026-12-28). Do not re-edit `TensorlakeError::Auth`.

**Effort bookkeeping and TODO removal:**

- Remove each kept finding's report file under `efforts/user-experience-tweaks/` and its bullet from
  `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
  - PR 1: `add-host-shows-raw-build-steps.md`, `container-error-hides-offline-host-machine.md`, and
    `environment-launch-timeout-hides-cause.md`.
  - PR 2: `host-errors-show-line-break-codes.md`.
- Remove this plan's entry from `TODO.md` in the last code PR (PR 2), and run `python3 -B scripts/todo-picker.py check`.
- Leave `efforts/user-experience-tweaks.md` untouched (this is an ordinary code plan — do not edit `Status:`, direction,
  existing decisions, `## Review of ...`, or add new TODOs; reassess the effort and recommend next steps in the delivery
  report).
- Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"). Leave a brief factual note in `website/docs-notes.d/` only if a non-obvious
  gotcha would otherwise be missed.

## Decisions already made

- **Scope:** Keep changes strictly focused on the four verified findings above, following Product Council principles
  (clear product wording, concrete recovery cues, minimal shared abstractions).
- **Execution mode:** No-workhorse mode (the executing agent works at its own model and effort; same-model sub-agents
  allowed; `scode-galaxy-brain` and `scode-model-routing` forbidden).
- **Review gate:** Single fresh-context reviewer on `opus` at `high` effort with the general review charter before
  finishing each PR (Option 1 default).
- **Multi-line host text helper (`HostSentence::host_lines`):** Add one builder method
  `HostSentence::host_lines(&HostText)` in `crates/gui/farhelm-gui/src/host_text.rs` that splits `raw()` on `'\n'`,
  appends each line via `.host(&HostText::from_host(line))`, and puts `.text("\n")` between them (keeping bare `'\r'`
  visibly escaped as `<U+000D>`). It stays a single `HostSentence` with one ID, one accessible name, and one
  announcement, and appends one `Part::Host` when there is no `'\n'` so single-line callers (including `label_element()`
  in `rail_notices.rs`) behave identically to today. Keep Delete or Replace cleanup notices (`NoticeContent::LateDelete`
  with `problem: None`) in `rail_notices.rs` on `.host(...)` (`R-74JV4`, `R-BBMQG`). Leave `sign_in_form.rs`,
  `approvals/card.rs`, and `direct_agent/view.rs` (`draft_body`) untouched (they have distinct box or tab/CRLF layout
  contracts). Do not edit `hosts/progress/card.rs` except to switch a helper that `host-ssh-error-clarity.md` added
  there (preserving whole-line tail previews under `R-1JGF5`).
- **Exhaustive provider dispatch:** Keep both new provider wording helpers (`status_timeout_detail`,
  `launch_attach_timeout`) in exhaustive functions in `crates/farhelm-helm/src/environment/mod.rs` with
  `#[warn(clippy::wildcard_enum_match_arm)]` and list them in that module's provider map doc comment (`R-48XTJ`,
  `R-0GR9Q`, `R-H9ZJQ`). `manager.rs` and `provisioning/` never branch on individual providers.
- **Container status timeout placement:** Keep the timeout in `manager.rs` (`BeforeDial::CheckingStatus`) using existing
  `ConnectionManager::snapshots()` rather than adding a shorter inner timeout in `Podman::status`, because `Podman`
  cannot distinguish a connected or local container host from an unreachable one (`R-0GZCQ`, `R-DA25B`, `R-FNM4N`) and a
  shorter inner timeout would shrink the 20-second attempt budget (`R-D77PC`).
- **Attach-timeout lookup and safety:** Mark the attach timeout `BackendFailure` with `timed_out: true` and read the
  host's manager state once at timeout in `environment_session_steps` (comparing against `setup_state` read just before
  `release_hold`). Surface only `HostState::Connecting` / `HostState::Unreachable` public `last_error`, never
  `connection_failure.detail` or `connection_failure.sign_in` (`R-9AFPY`, `R-H3RQE`), and do not add a destination
  redactor (`R-SD8RV` permits SSH's own error text to name the address). Leave out advice or promises about a host that
  stays, such as `Delete this host`, `Update`, a supervisor start command, `Farhelm connects once it is running`, or
  Tensorlake's save-its-key-or-delete-this-host step (`out_of_sight`), and keep the diagnosis — deciding this where that
  text is composed (in `podman.rs` and `tensorlake/hosts.rs`, carried helm-internally through `manager.rs`, without
  changing `ssh_failure_detail` since `host-ssh-error-clarity.md` already leaves the start command and `Update` advice
  out for entries Update accepts), never by matching the finished text (`R-0GZCQ`), while Hosts keeps its full text
  (`R-BPR6W`, `R-K6QAM`, `R-NH767`, `R-V5KSH`).

## Implementation outline and requirement sources

### Requirement sources

1. **User requirements and settled decisions:**
   - The four verified findings from `efforts/user-experience-tweaks/` (`host-errors-show-line-break-codes.md`,
     `container-error-hides-offline-host-machine.md`, `environment-launch-timeout-hides-cause.md`,
     `add-host-shows-raw-build-steps.md`).
   - Triage and planning decisions recorded in "Decisions already made": focused scope, no-workhorse mode, Opus High
     per-PR review gate, effort finding cleanup per PR, and `TODO.md` entry removal in the final code PR.
2. **Binding repository constraints:**
   - Every rule listed under `## Spec compliance` (`### Must honor` and `### Must change`) below.
   - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "TODO.md and FLAKES.md";
     `website/AGENTS.md`, "Regular changes do not edit docs pages"; `plans/AGENTS.md` and `plans/.agents/executing.md`.
3. **Planner-proposed implementation choices:**
   - **Existing mechanisms to reuse/generalize:**
     - `BuildStep::label()`, `BuildStep::number()`, `BuildStep::COUNT` and `PrepareStep::label()`,
       `PrepareStep::number()`, `PrepareStep::COUNT` in `crates/farhelm-proto/src/recipes.rs`.
     - `ProviderHandle::launch_target().place()` (`farhelm_proto::Place::host()`) and existing
       `ConnectionManager::snapshots()` (`HostSnapshot::display_name()`, `kind`, and `state` with `sealed_state`
       applied) for non-blocking lookup of a container host's name and connection state on status timeout.
     - `BackendFailure::is_timeout()` (`crates/farhelm-helm/src/provisioning/backend.rs`) and `self.manager.state(host)`
       (or helm-internal `HostStatus` carrying the advice-free diagnosis beside `HostState` for one coherent read,
       leaving `HostStateView` unchanged so no wire change occurs) for mapping session-launch attach timeouts without
       duplicating `wait_for_supervisor`, plus separating diagnosis from stay-host advice and promises where composed
       (reusing `tensorlake/hosts.rs::gone`, the matching Podman missing diagnosis, the changing-state diagnoses in
       `podman.rs` `status` and `tensorlake/hosts.rs` `environment_status` without
       `"Farhelm connects once it is running"`, and the reason in `tensorlake/hosts.rs::out_of_sight` without
       `SAVE_ITS_KEY`, which `manager.rs` adds to a failed dial). Hosts keeps showing the full text with its advice
       (`R-BPR6W`, `R-K6QAM`, `R-NH767`, `R-V5KSH`, `R-08DR0`), and `manager.rs::ssh_failure_detail` needs no change for
       exit 75 after `host-ssh-error-clarity.md`.
     - `farhelm_proto::text::sentence_gap` (plus quote-aware period check if the error ends in `."`) for joining
       sentences without doubled periods.
     - `HostSentence` in `crates/gui/farhelm-gui/src/host_text.rs`, extended with one `host_lines(&HostText)` builder
       method (optionally reusing it in `settings/checkout_field.rs` `comparison_line` only if monospace styling fits
       cleanly without extra abstraction).
   - **PR slicing (2 PRs):**
     - **PR 1 (`plan/sandbox-environment-errors/01-helm-build-and-timeout-errors`)**:
       1. Update `crates/farhelm-helm/src/tensorlake/build.rs` (`join_or_build_missing` progress + failure and
          `ensure_prepared_snapshot_inner` failure) to emit plain step labels and step counts while leaving stored
          `failure.message` bare; update/add tests in `crates/farhelm-helm/src/tensorlake/build_tests.rs` and
          `crates/farhelm-helm/src/tensorlake/prepared_tests.rs` (including asserting stored `last_failure.message`
          stays bare).
       2. Add exhaustive `status_timeout_detail` (with exhaustive plain display words for `HostState`, never
          `HostState::phase()`) and `launch_attach_timeout` helpers in `crates/farhelm-helm/src/environment/mod.rs` and
          document them in its provider map.
       3. In `crates/farhelm-helm/src/manager.rs`, call `environment::status_timeout_detail` on
          `BeforeDial::CheckingStatus` timeout using `self.manager.upgrade()` and `snapshots()` (without holding the
          actor's own status borrow across the lookup per `R-AHFM9`, `R-1QVQG`). Add manager unit tests covering a
          Podman container whose remote container host is unreachable/connecting (verifying alias display name, step
          name, and plain state words), a connected remote container host, a local container host (`this machine`), a
          missing container host, and Tensorlake keeping `"checking host status"`.
       4. Mark the attach timeout in `ProvisioningService::wait_for_supervisor`
          (`crates/farhelm-helm/src/provisioning/service.rs`, `crates/farhelm-helm/src/provisioning/backend.rs`) with
          `timed_out: true` (keeping its text unchanged for Setup, Update, and standalone Add host). Separate diagnosis
          from stay-host advice and promises where composed (`crates/farhelm-helm/src/environment/podman.rs` and
          `crates/farhelm-helm/src/tensorlake/hosts.rs`, carried helm-internally through
          `crates/farhelm-helm/src/manager.rs` rather than on `HostStateView`, never by matching the finished text, and
          without changing `manager.rs::ssh_failure_detail` since `host-ssh-error-clarity.md` already leaves the start
          command and `Update` advice out of `last_error` for entries Update accepts) so launch-timeout failures omit
          advice or promises meant for a host that stays (`Delete this host`, `Update`, a supervisor start command,
          `Farhelm connects once it is running`, or Tensorlake's `out_of_sight` `SAVE_ITS_KEY` step) while keeping the
          diagnosis and leaving Hosts' full text unchanged (`R-BPR6W`, `R-K6QAM`, `R-NH767`, `R-V5KSH`, `R-08DR0`). In
          `environment_session_steps` (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs`), capture `setup_state`
          before `release_hold(host, true)` (checking whether the existing `setup_state` capture for
          `finish_session_launch` already serves) and map timeout failures through `environment::launch_attach_timeout`
          using a single coherent manager read. Add tests in `crates/farhelm-helm/src/provisioning.rs` and/or
          `crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs` covering: timeout with a post-attach
          error (including an error ending in `.` or `."` so periods do not double, and with a distinct
          `connection_failure.detail` asserted absent from run message, agent error, and saved notice), timeout without
          an error, timeout with only the pre-attach setup placeholder, timeout where the container stops after a failed
          dial during Attach (asserting the plain `"within 30 seconds. Launch again."` wording), timeout where the
          environment disappears during Attach (diagnosis present, `"Delete this host"` advice absent), timeout where a
          failed dial carries the reason that the saved key can't see the sandbox (reason present, `"delete this host"`
          absent, Hosts text unchanged), timeout while the container is changing state (diagnosis present,
          `"Farhelm connects once it is running"` absent), and timeout on SSH exit 75 (verifying the prerequisite's
          wording reaches the launch with diagnosis present and start-command / `Update` advice absent).
       5. Update specs in the same PR:
          - Edit `R-6Y9YG` in `crates/farhelm-helm/src/manager/INTERNALS.md` (summary + `enforced_by`).
          - Mint a new rule ID with `python3 -B scripts/spec-for new-id` and add the new rule after `R-0NTQR` in
            `crates/farhelm-helm/src/environment/CONTRACT.md` (summary, detail, and `enforced_by`).
       6. Remove `add-host-shows-raw-build-steps.md`, `container-error-hides-offline-host-machine.md`, and
          `environment-launch-timeout-hides-cause.md` from `efforts/user-experience-tweaks/` and their bullets from
          `efforts/user-experience-tweaks/INDEX.md`, and add a changelog fragment under `releasing/changelog.d/`.
     - **PR 2 (`plan/sandbox-environment-errors/02-gui-multiline-host-errors`)**:
       1. Add `HostSentence::host_lines(&HostText)` in `crates/gui/farhelm-gui/src/host_text.rs` (citing `R-BHA03` and
          `R-07RYQ` in its docstring and explaining locally why it splits before escaping). Add unit tests in
          `host_text.rs` verifying:
          - a message without `'\n'` produces identical parts, accessible name, and drawing to `.host()`, including a
            right-to-left value through `label_element()` (`R-V21EK`);
          - multi-line messages (including empty lines and the existing spoofing corpus run as separate lines of one
            message — bare `\r`, tabs, bidi overrides, invisible characters, literal `<U+`) produce each line's escaped
            form with no raw control character except the app's own `\n`.
       2. Wire `.host_lines(...)` into:
          - `crates/gui/farhelm-gui/src/settings/recipes.rs` (`Line::sentence`, for the failed build and preparation
            messages and the unavailable reason in `settings/recipes/build.rs` only, keeping `.host(...)` for the image,
            snapshot ID, login user, and agent versions);
          - `crates/gui/farhelm-gui/src/settings/recipes/places.rs` (`place.reason` in `image_line`);
          - `crates/gui/farhelm-gui/src/settings/containers.rs` (`failure_line`);
          - `crates/gui/farhelm-gui/src/launcher/view/placement.rs` (`row.reason` in `place_note_words`);
          - `crates/gui/farhelm-gui/src/launcher/view.rs` (the `.host(words)` calls building the launcher refusal);
          - `crates/gui/farhelm-gui/src/launcher/launch/wake.rs` (`refusal`, the reason after the provider's lead when a
            launch could not start or resume its host, for both immediate refusals and late tagged failures);
          - `crates/gui/farhelm-gui/src/notices.rs` (`WaitingLaunch::sentence`, `detail`);
          - `crates/gui/farhelm-gui/src/hosts/progress.rs` (`step_row` and the failed run message in `run_section`) and
            every other caller of the helper `host-ssh-error-clarity.md` added (`phase::failure_line`,
            `hosts/progress/card.rs`, `session_pane/unavailable.rs`, and `hosts/add.rs` or `hosts/settings.rs` if used),
            replacing that helper so one implementation remains (`R-1CA9Z`, keeping whole-line tail previews per
            `R-1JGF5`);
          - `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`: the start-failure reason in `stopped_line`; the
            delete-failure reason in both `host_evidence` (used by Hosts) and `evidence` (used by the session
            unavailable card); and `last_error` in `evidence`'s `Connecting` and `Unreachable` arms, which Hosts, the
            progress card, and the session card share (`R-27AG8`, `R-HH78C`, `R-08DR0`, `R-PJQMQ`);
          - `crates/gui/farhelm-gui/src/session_list/attention.rs`: the failed-delete reason in the row (through
            `label_element()` so a one-line RTL reason keeps its direction per `R-V21EK`), its hover help, and its
            accessible name (`R-4S0RT`, `R-EQYJ5`);
          - The reason in a refused host or session action: `crates/gui/farhelm-gui/src/hosts.rs` (refusal lines under a
            Hosts row), `crates/gui/farhelm-gui/src/hosts/remove.rs` (`refused_line`),
            `crates/gui/farhelm-gui/src/hosts/refusal.rs` (the reason), and
            `crates/gui/farhelm-gui/src/session_list/outcome.rs` (`sentence`: `line.message`, and `line.detail` of a
            Stop and suspend outcome (`Work::StopAndSuspend`), which can be the provider's error), keeping a missing
            agent registration's ID (`Work::Restart` detail), names, destinations, and titles beside it on `.host(...)`
            (`R-XTYXT`, `R-BHA03`);
          - `crates/gui/farhelm-gui/src/rail_notices.rs` (`late_entry`, for failed agent environment launches, late
            whole-environment Delete failures, and late session problems, keeping `NoticeContent::LateDelete` with
            `problem: None` on `.host(...)` by choosing at the `LateDelete` arm in `entry()` rather than from
            `late_entry`'s `problem` argument per `R-74JV4`, `R-BBMQG`, and updating the stale paragraph-direction
            comment on `late_entry`).
       3. Add focused view tests (one two-line case per distinct route: Recipes failure plus a recipe summary whose
          container login user contains a line feed still showing `<U+000A>`, Containers, launcher note, launcher
          refusal, launcher wake refusal in `launcher/wake_tests.rs` for a stopped container whose start fails with two
          lines, uncertain-launch banner in `notices.rs`, Hosts `step_row` + `run_section` + `phase.rs` start/delete
          failure + Hosts refusal line, session unavailable card two-line delete failure and two-line `last_error` in
          `session_pane/unavailable_tests.rs`, attention row two-line delete failure in
          `session_list/attention/tests.rs`, session outcome line in `session_list/outcome.rs` tests for a grouped Stop
          and suspend whose Suspend failed with two lines in `detail` plus a missing registration's ID still on
          `.host(...)`, and `rail_notices.rs` covering both a multi-line failure notice and a `LateDelete` cleanup
          notice whose path contains a line feed still showing `<U+000A>`) verifying separate lines without `<U+000A>`
          in painted text or accessible names. Do not repeat the full escaping matrix at each site. Any test depending
          on line counts or heights must use the real text system (`R-VE9DD`); check vertical alignment of `status_line`
          / `image_line` dots and buttons beside tall messages and update any changed GUI goldens (`R-ZXHK1`).
       4. Update `R-BHA03` in `crates/gui/farhelm-gui/src/components/CONTRACT.md` (summary, detail, and adding the new
          `host_text.rs` multi-line spoofing-corpus test to `enforced_by`).
       5. Remove `host-errors-show-line-break-codes.md` from `efforts/user-experience-tweaks/` and its bullet from
          `efforts/user-experience-tweaks/INDEX.md`, remove this plan's entry from `TODO.md`, and update the changelog
          fragment under `releasing/changelog.d/`.
   - **Validation:** Follow `.agents/test-evidence.md` and `.agents/validation.md` (use
     `python3 scripts/record-test-run.py` for all runtime tests; run slow builds/tests on boats or the SSH worker when
     the maintainer's settings provide them). Run targeted unit/GUI tests for each touched crate/module (`farhelm-helm`
     tensorlake/environment/manager/provisioning tests for PR 1; `farhelm-gui`
     host_text/settings/launcher/notices/hosts/session_list/session_pane/rail_notices tests for PR 2), check
     `python -B scripts/check-test-sleeps.py` per `docs/test-sleep-check.md` when touching Rust tests, verify GUI
     goldens if any rendered golden scene changes, and run `python3 -B scripts/todo-picker.py check`,
     `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, and `dprint check` on changed
     Markdown files.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this exact charter (supplying the original request, decisions, outline, current
diff, and proposed departure: what changed, why it is necessary, and which simpler alternative was ruled out):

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

A new parser, installation registry, recovery protocol, compatibility layer, a new mechanism doing an existing one's
job, or an unplanned generalization can signal such a departure. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. A close reuse-versus-duplication call that planning did
not foresee is a routine fork when every option stays within the agreed scope: decide it after reassessment and log it
as `DECISION`. Keep any same-model sub-agents within bounded units inside the outline; unapproved new mechanisms are
outside their task and must be reported back honestly rather than built to satisfy completion.

## Resume protocol

Right after confirming the checkout and claiming the plan per `plans/.agents/executing.md`, find the plan's record
directory with `cargo xtask records path plan/sandbox-environment-errors` (`plans/.agents/outside-files.md`, "Files
outside the repository"). Invoke the `agent-resumeable` skill with the absolute path of `log.md` inside that record
directory (never beside the checkout).

- If `log.md` does not exist yet, this is a fresh start.
- If `log.md` already exists, read it in full and reconcile it against reality (GitHub open
  `plan/sandbox-environment-errors/*` PRs, local VCS state, and any `## Decisions` section in this plan) per
  `plans/.agents/executing.md`, steps 5–7, rather than starting over.

## Execution mode

**No-workhorse mode.** Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point; this explicit choice is the
user's instruction to stop `scode-galaxy-brain` if it is already active.

Same-model, same-effort sub-agents are allowed when they can finish independent research or implementation faster
without losing quality (use separate worktrees or jj workspaces for concurrent writers and integrate their results
yourself; you own the stack and every PR). Use native sub-agents where supported, and `$scode-harness-shellout` when a
needed model is not available natively.

The required sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check,
blocked-question and report cold reads, the step 11 whole-stack spec-compliance review, and the step 11 holistic
user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — plus the per-PR review gate below and any
scope reassessment review are explicitly exempt from no-delegation constraints and keep their own required models and
efforts.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill.
- Name bookmarks `plan/sandbox-environment-errors/<nn>-<short-name>` (for example,
  `plan/sandbox-environment-errors/01-helm-build-and-timeout-errors`,
  `plan/sandbox-environment-errors/02-gui-multiline-host-errors`).
- Base the stack on `main@origin`, or on this plan's own open `plan/sandbox-environment-errors/*` PRs on resume
  (`plans/.agents/executing.md`, step 6). Never stack on another plan's PRs and never rebase onto `main@origin` mid-run
  between PRs or before delivery.
- Restructure a PR in place rather than stacking a fixup PR on top, including PRs from an earlier run of this plan.
- PRs stay drafts: never mark a PR ready and never merge.
- Never edit anything under `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for every PR.

## Review gate

Before finishing each PR, run a single fresh-context reviewer explicitly demanded on **`opus` at `high` effort** (via
native sub-agent when available, otherwise `$scode-harness-shellout`). Supply the reviewer with the checkout root
(filled in at run time), the commit range or bookmark to review, the goal acceptance criteria for that PR, a private
output file path in your scratch directory, and this complete review charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named output file, most
> severe first, with the file path, quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address every valid finding before moving on to the next PR.

Do **not** run a spec-compliance review or user-facing text review per PR at step 8. Instead, once the stack is complete
at `plans/.agents/executing.md`, step 11:

1. Run the whole-stack spec-compliance review once over `<stack-base>..<stack-tip>` (with shards if routed), following
   `.agents/spec-compliance-review.md`.
2. Because this plan changes user-visible in-app wording, run one holistic user-facing text review over
   `<stack-base>..<stack-tip>` per `.agents/user-facing-text-review.md` on `gemini-4-neon` at `high` effort via
   Antigravity, folding accepted fixes into their owning PRs.

## Resource watchdog

Start the `scode-build-goal` resource watchdog immediately after the resume protocol and before any delegation, and keep
it running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the installed `scode-build-goal` skill directory with
  `realpath` at run time. Put the status file at `farhelm-plan-sandbox-environment-errors-watchdog.json` in the parent
  directory of the executing checkout (never inside the plan's record directory).
- **Watched paths and thresholds:** Pass `--status <file>` and `--interval 60`, with a separate `--path` for: the root
  of the checkout the executing session runs in, the home directory, `/tmp`, the directory holding the status file, your
  session's scratch directory, and any worktree or build directory you create on another filesystem (restart the sampler
  to add it). Keep the script's default thresholds (disk under 5 GiB free, or under a quarter for volumes smaller than
  20 GiB, or under both 10% and 20 GiB; memory including cgroup limits under both 10% and 4 GiB).
- **Verification (every session before starting real monitors):** Prove delivery on fresh throwaway status files in your
  scratch directory with `--interval 5` using the same mechanism as the real monitors: `--synthetic-alert` delivers an
  `ALERT`, killing the test sampler via the `pid` in its status file reports an exit, and `--stall-after 2` watched by
  an observer armed first produces `STALE` within two sample intervals of the missed sample. Stop all throwaway runs
  afterward.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: when either expires or restarts, stop the other, re-arm observer first then sampler, and run
  `check`. Treat a monitor exit as a monitoring failure.
- **Codex:** Load `skillette` and arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample`,
  as two separate runs through `skillette-codex-wake-on-exit`, then run `check`. On an observer exit 10 callback,
  acknowledge it, re-arm a fresh observer, and on `STALE` also stop the hung sampler via `wake-on-exit stop`, act on any
  alert in its `stdout.log`, re-arm a new sampler, and run `check`. Ignore callbacks from runs this session did not arm.
- **Acting on alerts and failures:** On `ALERT`, `WORSE`, or a failing `check`, stop launching new delegates, free owned
  gated worktrees and build caches, wait for or stop the responsible owned delegate, and resume only once `check` passes
  again. On `STALE`, `ERROR`, or a dead monitor, pause new launches until monitoring is restored (stopping any hung
  sampler before restarting so two never write the same status file) and `check` passes. Log an unrecoverable shortage,
  repeated pre-sample death, or persistent unreadable source as a blocker and retry only at a natural boundary.
  `RECOVERED` or `FRESH` needs only `check`. Run `watchdog check --status <file>` before every new workload launch and
  at natural boundaries.
- **Fallback:** If the harness has neither mechanism or verification fails (including non-interactive `codex exec`), log
  it, run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at
  boundaries (never poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and
  launches pause until `deno` is available.
- **Lifecycle:** Log monitor handles, run directories, delivery method, status/watched paths, and running state for
  handoff. On resume, if the status file's heartbeat is still fresh, stop the prior session's monitors (via logged
  handles or the `pid` in the status file) before starting yours, and run `check` before the first launch. Stop all
  owned monitors when closing the plan.

## Decision logging and unattended fallback

Log every non-trivial implementation choice and its alternatives in `log.md` with a scannable `DECISION` label.

Follow `plans/AGENTS.md`, "Unattended means no questions", and `plans/.agents/executing.md`, step 10 (Blocking):

- Never ask the maintainer anything in conversation (no direct questions, no harness question tools, no offers of
  optional follow-ups).
- Resolve routine implementation forks within the agreed scope, log them as `DECISION`, and carry on. Remove unnecessary
  planner-proposed machinery if a smaller design satisfies every requirement and repository constraint.
- If work hits a material scope expansion, a weakened guarantee, an omitted required behavior, or an unlisted spec rule
  change that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), continue any
  independent authorized work, push what is consistent, and block per `plans/.agents/executing.md`, step 10.
- Put things the maintainer should know, effort reassessment, and optional follow-ups in the delivery report.

## Done criterion

The goal is complete when:

- Every PR in the linear draft stack exists on GitHub and has passed its `opus` (`high`) review gate and required
  validation checks (including `python3 -B scripts/spec-for check`);
- All four kept findings (`add-host-shows-raw-build-steps.md`, `container-error-hides-offline-host-machine.md`,
  `environment-launch-timeout-hides-cause.md`, `host-errors-show-line-break-codes.md`) are resolved and removed from
  `efforts/user-experience-tweaks/` and `efforts/user-experience-tweaks/INDEX.md`;
- The three spec updates listed in `### Must change` (`R-6Y9YG`, the new rule after `R-0NTQR`, and `R-BHA03`) are
  applied in their owning PRs;
- This plan's `TODO.md` entry is removed in the last code PR and `python3 -B scripts/todo-picker.py check` passes;
- Any latest `## Decisions` entry on this plan is satisfied.

Whole-stack spec-compliance review, user-facing text review, report delivery, and closing follow under
`plans/.agents/executing.md`, steps 11–12.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- **Security and GUI host text:** `CONTRACT/security.md` (`R-07RYQ`),
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-7KPFS`, `R-3K9DF`, `R-V21EK`, `R-N9C6S`, `R-95RYK`,
  `R-ZXHK1`), `crates/gui/farhelm-gui/src/components/INTERNALS.md` (`R-SAH7V`, `R-QBDF0`, `R-99X1Y`),
  `crates/gui/farhelm-gui/INTERNALS.md` (`R-SAMRN`, `R-VE9DD`), and `crates/gui/INTERNALS.md` (`R-1CA9Z`): host-supplied
  text stays wrapped in `HostText`, new multi-line drawing splits raw text only inside `host_text.rs`, never saved
  escaped, and combined with app words only in one `HostSentence` (no line-index element IDs). Every line gets its own
  isolate and keeps every hidden/bidi/control character (including bare `\r`) and literal `<U+` escaped in both painted
  text and accessible names. A single-line standalone value keeps today's paragraph direction through `label_element()`.
  Layout-dependent tests use the real text system, and changed scenes update their goldens.
- **Exhaustive provider dispatch and shared vocabulary:** `INTERNALS.md` (`R-48XTJ`),
  `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-0GR9Q`, `R-H9ZJQ`),
  `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-M46JE`), and `crates/farhelm-proto/CONTRACT.md` (`R-MV2BV`,
  `R-WVPRC`): keep provider wording in exhaustive helpers in `environment/mod.rs` listed in its provider map; reuse
  recipe step labels and projections from `farhelm-proto`.
- **Actionable errors, host display names, and privacy boundaries:** `CONTRACT/global.md` (`R-0GZCQ`, `R-BN9KY`,
  `R-CZJE4`, `R-2N1JJ`, `R-KJ5VF`, `R-DA25B`), `CONTRACT/hosts-connection.md` (`R-FNM4N`, `R-SD8RV`, `R-9AFPY`,
  `R-H3RQE`, `R-XTWEW`), `crates/farhelm-helm/src/manager/CONTRACT.md` (`R-PBV73`, `R-FP9RZ`, `R-SKZ9H`, `R-VDBMV`,
  `R-NH767`), `crates/farhelm-helm/src/client/CONTRACT.md` (`R-GZX6D`, `R-SGMFC`, `R-V5KSH`, `R-18MN3`, `R-3WMEJ`),
  `CONTRACT/host-operation-waits.md` (`R-AHFM9`, `R-1QVQG`), `crates/farhelm-helm/src/provisioning/CONTRACT.md`
  (`R-7WGKD`), and `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-F96FM`, `R-Q0BDK`): every failed connection
  names its failed step and says nothing about SSH on a status timeout without command evidence; hosts are named by
  their display name from coherent, non-blocking manager snapshots without waiting on another host; only public
  `last_error` may enter a launch failure (never `connection_failure.detail`, `connection_failure.sign_in`, or startup
  output, since agents, logs, and saved notices receive it); remote text stays untrusted, bounded, and escaped; Hosts
  keeps its full SSH exit-75 start-command/Update behavior per `R-NH767` and `R-V5KSH`.
- **Connection attempt budget, status gate, and retries:** `crates/farhelm-helm/src/manager/INTERNALS.md` (`R-D77PC`,
  `R-542A7`, `R-Z4DX3`, `R-PGBW2`), `crates/farhelm-helm/src/client/CONTRACT.md` (`R-WAPH7`),
  `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-3RFY3`, `R-JXX48`, `R-K6QAM`),
  `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (`R-Z8CBT`, `R-YZ5FS`), `CONTRACT/tensorlake-hosts.md` (`R-MB905`,
  `R-B2292`, `R-BPR6W`), and `CONTRACT/environments-containers.md` (`R-3B3G0`): preserve the 20-second attempt budget,
  retry ladder, re-probe cadence, stages, stdout diagnosis, single automatic start, Hosts missing/out-of-sight advice,
  and unanswered-status policy (`DialAnyway` for Tensorlake, `RetryLater` for Podman); wording for container status
  timeouts must remain true for both local and remote SSH container hosts and treat host connection state as context
  rather than proven cause.
- **Provisioning attach, launch failures, notices, and agent CLI:** `crates/farhelm-helm/src/provisioning/CONTRACT.md`
  (`R-SWJ9D`), `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-0NTQR`, `R-74FT7`, `R-4WPC7`, `R-S8H3A`,
  `R-HMWNP`), `CONTRACT/environments-sandbox-sessions.md` (`R-DS5H8`, `R-XVXMX`, `R-4S0RT`, `R-XTYXT`),
  `CONTRACT/agent-cli-environments.md` (`R-6Y7V6`, `R-J2P84`), `CONTRACT/notifications-notices.md` (`R-W070H`,
  `R-W9SPS`), `CONTRACT/sessions-delete.md` (`R-74JV4`, `R-BBMQG`, `R-CP3RF`),
  `crates/farhelm-helm/src/notices/CONTRACT.md` (`R-PWMJ4`), `CONTRACT/hosts-provisioning.md` (`R-ZCG2R`, `R-ADE27`),
  and `crates/farhelm-helm/src/ui_channel/CONTRACT.md` (`R-ZE775`): preserve attach timing, sign-in handling, ordinary
  Setup/Update/Add host timeout wording, `"Not launched."`, uncertain-outcome rules, cleanup-before-reporting, refused
  key remedies, unwaited agent failure notices, failed run disclosure, single-copy saved warnings, readable deletion
  failure reasons across Hosts/sidebar/replies, and recognizable escaped paths in checkout-left-behind cleanup notices.
- **Tensorlake build and preparation state:** `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (`R-8YH0K`, `R-DKE2D`,
  `R-K9DPW`) and `crates/farhelm-helm/src/tensorlake/CONTRACT.md` (`R-WNNMX`, `R-38S1R`): recorded build and preparation
  failures keep their bare message and step; only the waiting setup's returned error and build progress gain step labels
  and counts.
- **GUI surfaces and announcements:** `CONTRACT/environments-recipes.md` (`R-1927H`, `R-P2A7C`, `R-S3PE0`, `R-ZT96Z`,
  `R-VY8PB`, `R-7Y32C`), `CONTRACT/environments-containers.md` (`R-DNXMR`, `R-TV9YX`, `R-CWJ7Q`, `R-778KG`, `R-RQ73C`,
  `R-S1AE1`, `R-27AG8`, `R-HH78C`, `R-ESEV3`), `CONTRACT/launcher-flow.md` (`R-2D97P`, `R-1ZYR9`),
  `CONTRACT/launcher-composer.md` (`R-QXVGM`, `R-169ME`), `CONTRACT/session-creation.md` (`R-Q8HQG`),
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-V5WP6`), `CONTRACT/hosts-ui.md` (`R-CM77P`, `R-1JGF5`, `R-J21MP`,
  `R-S21X7`, `R-R0M7T`, `R-3YMM2`), `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` (`R-PJQMQ`),
  `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (`R-EZSBF`), `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`
  (`R-EQYJ5`), `CONTRACT/session-view.md` (`R-08DR0`), and `CONTRACT/keyboard-focus.md` (`R-AMCX3`): preserve
  recipe/container semantics, launcher note order and ink, single live announcement of alerts and banners, matching full
  warnings on uncertain-launch banners, local dial failure evidence beside its remedy, attention-row failed-delete
  reasons (with hover help and accessible names), launcher wake-start refusal wording, and start/delete failure
  visibility on Hosts and session cards.

### Must change

All three edits below are routine spec updates authorized by the request and do not require maintainer sign-off under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer":

1. **`R-6Y9YG`** (`crates/farhelm-helm/src/manager/INTERNALS.md`, PR 1):
   - **Current summary:** "An expired ordinary attempt names the last observed connection stage or the pre-hello stdout
     diagnosis on an SSH route (R-WAPH7). The ladder and re-probe cadence carry on as for any failure."
   - **Proposed summary:** "An expired ordinary attempt names the last observed connection stage, the step still pending
     before the dial, or the pre-hello stdout diagnosis on an SSH route (R-WAPH7). For a container's status check it
     also names the container host, with that host's connection state if it is a remote host that is not connected. The
     ladder and re-probe cadence carry on as for any failure."
   - **Detail:** Add the new manager test to `enforced_by`. No history entry needed.
2. **New rule after `R-0NTQR`** (`crates/farhelm-helm/src/environment/CONTRACT.md`, "Launching an environment session",
   PR 1; mint ID via `python3 -B scripts/spec-for new-id`):
   - **Proposed summary:** "If a new environment's supervisor does not connect in time, the failed launch includes the
     public connection error its host still shows from after Attach began, if any, without advice or promises that need
     the removed machine or Hosts entry. Other runs keep the plain timeout."
   - **Proposed detail (titled "A new environment that never connects"):**
     > Cleanup removes the Hosts entry that would otherwise show the error. Setup, Update and Add host keep their entry,
     > so they do not repeat it. The message can reach an agent, the log and a saved notice, so it never uses the setup
     > placeholder or the app-only diagnostic (R-9AFPY, R-H3RQE).
     >
     > That error can end with advice or a promise about a host that stays, such as Delete this host, Update, a start
     > command or that Farhelm connects later. Leave that part out. If cleanup fails, its own message says what to do in
     > Hosts (R-0NTQR).
     >
     > enforced_by: test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::<new test>, review
3. **`R-BHA03`** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`, PR 2):
   - **Summary addition:** Append
     `"Text drawn with its line breaks kept has each line escaped and isolated on its own (which text, in detail)."`
   - **Detail addition (before "Exception: terminal grid content"):**
     > A line feed is spelled out like any other control character unless the caller asks to keep line breaks. Callers
     > ask only for text that is meant to have lines, such as a failure's output, a sign-in question (R-D1FSJ), a saved
     > post-clone command or an approval card's long text. Each line then goes through the same table and its own
     > isolate, and everything else, a lone carriage return included, stays spelled out. A name, path or other one-line
     > value shown on its own never keeps a line break, and neither does a notice that is one sentence naming a path,
     > since the rest could pose as a line of the app's own. A value quoted inside a failure's output follows that
     > output.
   - Add the new multi-line spoofing-corpus test in `host_text.rs` to `enforced_by`.

### Concern checklist

Root `INTERNALS.md` concern triggers:

- `R-3BX7G` (supervisor wire): **no** — no wire message, framing, hello, grid/direct-agent stream, or stored launch
  changes.
- `R-6D400` (terminal and agent host wire): **no** — terminal hosts and agent hosts are untouched.
- `R-RDJKN` (release site and web): **no** — no changes to `get.farhelm.io`, `farhelm.io`, or feedback endpoints.
- `R-ZM4W8` (persisted state): **no** — no schema, file format, state-directory layout, or stored-data meaning changes
  (existing `last_failure` / `last_prepare_failure` strings and the failed agent launch notice's `reason` column in
  `helm.db` already store free-form bounded text; progress strings are in-memory only).
- `R-QMPWJ` (running sessions): **no** — running sessions and resumed conversations are unaffected.
- `R-C5698` (installer and updater layout): **no** — installer, updater, Mac bundle, and release artifacts are
  untouched.

Path-independent concerns:

- Wire/protocol/persisted format or default compatibility: **no**.
- Restart survival or running-session upgrade needs: **no**.
- Installer/updater layout, Mac bundle, or release site: **no**.
- CLI surface agents are taught or terminal output: **yes** (narrow) — a timed-out or build-failed
  `farhelm agent create --recipe` launch returns the improved timeout wording or failing snapshot step wording inside
  the existing `"Not launched. ..."` error envelope, respecting `R-6Y7V6`, `R-0NTQR`, `R-9AFPY`, `R-H3RQE`, and
  `R-SD8RV`. No CLI flags, commands, or parsed fields change.
- New outbound connection, credential flow, trust decision, or destructive action: **no**.
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **no** — all provider-specific wording lives in
  exhaustive functions in `crates/farhelm-helm/src/environment/mod.rs` (`R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`).

Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):

- **Not applicable (no new or changed UI operations):** This plan only changes how existing error/progress strings are
  formatted and drawn on screen; it adds or modifies no interactive user action, async command, or overlap behavior.

### Execution-time review

Run the whole-stack spec-compliance review once before delivery under `plans/.agents/executing.md`, "Executing one
plan", step 11 (never per PR), and govern any follow-up passes by `.agents/spec-compliance-review.md`, "Repeating a
review". Any rule change not listed in `### Must change` that qualifies under `.agents/spec-compliance-review.md`,
"Rules that need the maintainer", is a block (`plans/.agents/executing.md`, step 10). Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
