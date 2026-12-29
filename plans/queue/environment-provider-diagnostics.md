# Clarify container host and base checks, preparation name clashes, and Tensorlake capacity waits

**Executor effort:** Medium — two focused PRs covering Podman base-image and host-probe diagnostics, and shared
Tensorlake preparation name-clash and sandbox create/start wait wording across host creation, snapshot builds, snapshot
preparations, Settings, and the launcher.

## Dependencies

This plan runs `(after container-recipe-diagnostics.md, sandbox-environment-errors.md)`. Wait for both plans to land on
`main` first:

- `container-recipe-diagnostics.md` modifies `crates/farhelm-helm/src/environment/podman.rs`,
  `crates/farhelm-helm/src/environment/podman/build.rs`, `crates/farhelm-helm/src/environment/podman_probe.rs`,
  `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-Q0BDK`, `R-QZZZ4`), and `CONTRACT/environments-recipes.md`
  (`R-XSY62`).
- `sandbox-environment-errors.md` modifies `crates/farhelm-helm/src/tensorlake/build.rs` (`join_or_build_missing` and
  `ensure_prepared_snapshot_inner` step labels), `crates/farhelm-helm/src/tensorlake/hosts.rs`,
  `crates/gui/farhelm-gui/src/settings/recipes.rs`, and `crates/gui/farhelm-gui/src/settings/recipes/prepared.rs`, and
  transitively waits on `host-ssh-error-clarity.md` (which also touches `podman_probe.rs`).

`container-and-sandbox-settings-ux.md` runs after this plan and edits `R-1927H` and `R-P2A7C` as this plan leaves them.

## Project identity and checkout check

This plan targets the GitHub repository `scode/farhelm`. Run it from the nearest Git worktree or Jujutsu workspace
containing your working directory (a `.git` file counts as well as a `.git` directory; never fall back to an enclosing
checkout). Before doing anything else — and before creating or opening any log — confirm that at least one remote of
that nearest checkout points to `scode/farhelm` (comparing host, owner, and repository name across SSH or HTTPS URLs,
with or without `.git`). If it does not, stop immediately, write nothing, and report that this goal must be started from
a checkout of `scode/farhelm`.

Every repository path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Immediately after confirming the checkout identity and claiming the plan per `plans/.agents/executing.md`, "Executing
one plan", load and follow the `agent-resumeable` skill using the plan's working log: `log.md` in the directory printed
by `cargo xtask records path plan/environment-provider-diagnostics` (never create a log file beside the checkout, per
`plans/.agents/outside-files.md`, "Files outside the repository").

If that `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
`plan/environment-provider-diagnostics/*` PRs on GitHub, and any `## Decisions` section added to this plan) before
resuming where the previous session left off. If it does not exist, treat this as a fresh start.

## Execution mode

No-workhorse mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own. The reviews demanded
  below are not units of that decomposition: the per-PR review gate keeps its explicitly demanded model and effort
  (`gpt-6.3-astra` at `medium` reasoning effort), scope reassessment and the step-11 whole-stack spec-compliance review
  run at your own model and effort, and the step-11 holistic user-facing text review runs on `gemini-4-neon` at `high`
  effort.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this session starts, treat this explicit no-workhorse selection as the instruction to stop it.
- Same-model sub-agents at your own effort are allowed when they help finish sooner without losing quality (using
  separate worktrees or Jujutsu workspaces if concurrent writers would otherwise collide, while you remain the sole
  owner of the `jjstack` stack and every PR).
- The required sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of a
  Blocked question or report, whole-stack spec-compliance review, and holistic user-facing text review) are exempt from
  any delegation ban, as are the per-PR review gate and scope reassessment review demanded below.
- Whenever a demanded model is unavailable as a native sub-agent type, launch it via `$scode-harness-shellout`.

## Goal and acceptance criteria

Make container host and base-image refusals actionable and make Tensorlake preparation name clashes and capacity waits
visible and readable across four verified findings from the `user-experience-tweaks` effort:

1. **Custom container images missing systemd fail clearly, and container readiness checks say "container" instead of
   "sandbox"** (`efforts/user-experience-tweaks/unsuitable-base-image-fails-unclearly.md`):
   - In `crates/farhelm-helm/src/tensorlake/build_script.rs`, introduce
     `pub(crate) enum ReadinessSubject { Sandbox, Container }` with an exhaustive `noun(self) -> &'static str` returning
     `"sandbox"` or `"container"`. Parameterize `ready(subject: ReadinessSubject)` and internal
     `readiness_script(pid1, os_release, subject)` so the two refusal lines read:
     - `the {noun}'s init process is ${pid1:-unknown}, not systemd`
     - `the {noun} user cannot use sudo without a password` Call `build_script::ready(ReadinessSubject::Sandbox)` from
       `crates/farhelm-helm/src/tensorlake/build.rs` and `build_script::ready(ReadinessSubject::Container)` from
       `crates/farhelm-helm/src/environment/podman/build.rs`. Leave every other readiness refusal line unchanged (they
       already say `systemd` or `the base`), keeping Tensorlake's wording and existing Settings golden fixtures
       untouched.
   - In `crates/farhelm-helm/src/environment/podman.rs` (`Podman::run`), keep the existing `bootstrap: bool` parameter
     (`--entrypoint /sbin/init` is passed exactly when `!bootstrap`). Inside the existing `if output.code != Some(0)`
     block, when
     `!bootstrap && output.code == Some(127) && output.signal.is_none() && output.stderr.contains("/sbin/init")`:
     - Record a comment right at the translation site explaining the cross-layer reasoning (`R-R73TB`):
       `VERIFY_PLACE_AND_EXEC` exits 125 and `accept_verified` rejects missing proof first; SSH transport loss exits
       255; `podman run` exits 125 for Podman errors and 126 when an existing entrypoint cannot be invoked; a missing
       `systemd-run` would name `systemd-run` rather than `/sbin/init` and `systemd-run` already passed
       `PodmanPlaces::fresh`; `podman-run(1)` exits 127 when the contained entrypoint cannot be found, and `/sbin/init`
       in stderr identifies our `--entrypoint /sbin/init`.
     - Preserve Podman's exit status and masked stderr (`R-Q0BDK`, `R-BN9KY`) by passing the plain diagnosis to the
       existing formatter:
       `command_failure("This image does not contain systemd (/sbin/init was not found). Choose an image that boots systemd", &output)`
       still wrapped in `CreateRefused { reason }` via the existing `if definite_refusal(&output)` check (which already
       accepts exit 127 with no signal).
     - Keep `CreateRefused` so `Podman::helper` runs its follow-up container existence check
       (`self.exists(target, "container", &reserved)`), clearing the helper record immediately when no container was
       created and retaining it for the next cleanup if Podman left a created container behind (`R-S1AE1`, `R-XAA0M`).
       Every other exit code (including 125, 126, 255), signal, stderr without `/sbin/init`, or `bootstrap == true`
       failure keeps `command_failure("the container could not start", &output)`.

2. **Container host check failures include actionable next steps**
   (`efforts/user-experience-tweaks/container-host-check-omits-fix.md`):
   - In `crates/farhelm-helm/src/environment/podman_probe.rs`:
     - Keep `run(...)` unchanged (so callers and `failed_probe_and_place_command_quote_only_status_and_stderr` remain
       intact) and add an optional remedy parameter on `prerequisite` (with a thin wrapper such as `run_with_remedy`)
       that attaches a remedy **only** when the command itself completed with a nonzero exit status other than 255 and
       no signal (`observation.value.signal.is_none() && observation.value.code != Some(255)`). Timeouts, local spawn
       failures, remote shell startup-output failures, signals, and SSH's exit 255 must keep today's `reason` without
       the new advice (`R-0GZCQ`, `R-F96FM`). When attached, format the public message as `"{reason}. {remedy}"` and the
       local inline message as `"{} — {remedy}"` around
       `command_failure(reason, &observation.value).replace('\n', " ")`, keeping status and masked stderr clean and
       readable (`R-Q0BDK`).
     - Use that guarded remedy on:
       - `command -v podman` (`probe_inner`):
         `"Install Podman 4.9.3 or later and make sure podman is on PATH for non-interactive commands (for example in /usr/bin)."`
       - `systemd-run --user` (`probe_inner`): `"Make sure this account has a running systemd user session."`
     - Pass `route: &BaseRoute` into `validate_info(&text, route)` (which only runs after `podman info` succeeded) so
       each configuration check gives a concrete, accurate next step while keeping the clear leading diagnosis:
       - `rootless != true`: for `BaseRoute::Ssh { .. }`,
         `"Podman is not rootless. Farhelm needs rootless Podman. Add this host with an ordinary non-root account instead of root."`;
         for `BaseRoute::Local`,
         `"Podman is not rootless. Farhelm needs rootless Podman. Run Farhelm under an ordinary non-root account instead of root."`.
       - `cgroupVersion != "v2"`:
         `"Podman requires cgroup v2. Enable unified cgroup v2 on this Linux host and reboot."`.
       - `cgroupManager != "systemd"`:
         `"Podman requires the systemd cgroup manager. Make sure this account has a running systemd user session and that containers.conf does not set cgroup_manager to another value."`
         (because `validate_info` runs before `systemd-run --user`, and Podman falls back to `cgroupfs` when there is no
         systemd user session even with default `containers.conf`).
       - `parsed < 4.9.3`: `"Podman {version} is too old; upgrade Podman to version 4.9.3 or later on this host."`.

3. **Preparation name clash names the blocking sandbox**
   (`efforts/user-experience-tweaks/preparation-name-clash-names-no-sandbox.md`):
   - In `crates/farhelm-helm/src/tensorlake/build.rs` (`prepare_steps`), name `ctx.sandbox` in the preparation
     name-clash error, matching `clean_leftovers`:
     `"a sandbox named {} still occupies the recipe's preparation name. Wait for it to finish or remove it in Tensorlake, then retry"`.

4. **Tensorlake capacity waits and start/termination failures explain the wait and preserve Tensorlake's reasons across
   all three paths** (`efforts/user-experience-tweaks/sandbox-capacity-wait-hides-reason.md`):
   - Add one shared set of wait-message helpers in `crates/farhelm-helm/src/tensorlake/api.rs` next to `SandboxInfo`
     (relying on `HttpTensorlake::get_sandbox`'s existing `clean_message` redaction, control-character stripping, and
     length cap per `R-CMWQX`, trimming whitespace and treating blank strings as absent):
     - `CREATE_BUSY_WAIT_NOTE`:
       `"Asking Tensorlake for a sandbox. This can take several minutes when Tensorlake is busy."`
     - `format_pending_reason(reason: &str) -> Option<String>`: translates known capacity codes
       (`no_resources_available`, `no_capacity`, case-insensitively) to `"waiting for Tensorlake capacity"`, and returns
       any other non-empty trimmed value as Tensorlake sent it (returning `None` if blank).
     - `format_termination_reason(code: Option<&str>, details: Option<&str>) -> String`: translates known capacity codes
       (`no_capacity`, `no_resources_available`, case-insensitively) to `"Tensorlake had no capacity available"`, keeps
       any other non-empty trimmed code as Tensorlake sent it (no translation for `ImageNotFound` or unknown codes),
       preserves distinct non-empty `error_details` alongside the code (`"{mapped}: {details}"`, avoiding duplication
       when both trim to the same text) so Tensorlake's fuller explanation is never dropped behind a bare code, and
       falls back to `"no reason given"` when both are absent or blank.
     - Record an inline `R-R73TB` comment right at `format_pending_reason` and `format_termination_reason` explaining
       why `no_resources_available` and `no_capacity` mean Tensorlake capacity exhaustion across all three sandbox
       sources and waits (host/session from prepared snapshot, builder from managed Ubuntu / image / snapshot, preparer
       from built snapshot), and that unknown codes are shown verbatim as Tensorlake sent them.
     - `format_start_timeout(subject: &str, timeout: Duration, last_pending: Option<&str>, poll_failure_note: &str) -> String`:
       shared timeout sentence across host/session sandbox (`"the sandbox"`), build sandbox (`"the build sandbox"`), and
       preparation sandbox (`"the preparation sandbox"`), formatting
       `"Tensorlake did not start {subject} within {} minutes"` using `timeout.as_secs() / 60`, appending
       `" ({pending})"` when `last_pending` is present, and appending `poll_failure_note` (`R-1T7K3`).
   - Add one shared static wait note on `BuildStep` and `PrepareStep` in `crates/farhelm-proto/src/recipes.rs` (no
     wire-format change):
     - Add `pub fn wait_note(self) -> Option<&'static str>` beside `label(self)` on both `BuildStep` and `PrepareStep`,
       returning `Some("This can take several minutes when Tensorlake is busy.")` for `Creating` and `Starting`, and
       `None` for all other steps. Do not put the note in `label()` (which also completes `"failed while ..."`).
   - Wire all three Tensorlake wait paths and UI views through those shared helpers:
     - **Host and session sandbox create** (`crates/farhelm-helm/src/tensorlake/hosts.rs`, `create_recorded`):
       - Publish `CREATE_BUSY_WAIT_NOTE` via `progress.step(...)` right before calling `self.api().create_sandbox(...)`.
       - Once the create request has returned (or an existing sandbox was adopted via `find_recorded`), replace the step
         message with `"Waiting for the sandbox to start."` before entering the 15-minute start poll loop.
       - During the start poll loop: a successful read with a non-empty `pending_reason` formats it via
         `format_pending_reason`, updates `last_pending`, and publishes it via `progress.step(...)`; a successful read
         without a pending reason (or blank) clears `last_pending` and restores `"Waiting for the sandbox to start."`; a
         failed status read (`polls.settle` returns `Ok(None)`) changes neither `last_pending` nor the displayed step
         message (`R-1T7K3`).
       - Format `SandboxStatus::Terminated` via
         `format_termination_reason(info.termination_reason.as_deref(), info.error_details.as_deref())` (keeping
         `FailedWithNextStep`), and format timeout via
         `format_start_timeout("the sandbox", Duration::from_secs(900), last_pending.as_deref(), &polls.failure_note())`
         (keeping `FailedWithNextStep`).
       - Once the sandbox reports `Running`, if
         `self.0.store.tensorlake_prepared_install(binding.host).await?.is_some()`, publish
         `"Connecting to the sandbox."` via `progress.step(...)` right before calling `wait_tensorlake_ssh`, so no
         capacity or start-wait note outlives the wait.
     - **Snapshot build** (`crates/farhelm-helm/src/tensorlake/build.rs`):
       - In `wait_running`, keep `last_pending: Option<String>` across transient poll failures (`R-1T7K3`), update it
         via `format_pending_reason` on a successful read with a pending reason, clear it on a successful read without a
         pending reason, format `Terminated` via `format_termination_reason(...)`, and format timeout via
         `format_start_timeout("the build sandbox", self.snapshots.timings.start, last_pending.as_deref(), &polls.failure_note())`.
       - In `join_or_build_missing`, when `step.wait_note()` is `Some(note)`, append `" — {note}"` to the step progress
         line introduced by `sandbox-environment-errors.md`.
     - **Snapshot preparation** (`crates/farhelm-helm/src/tensorlake/build.rs`):
       - In `prepare_steps` (`PrepareStep::Starting`), track `last_pending: Option<String>` with the same poll semantics
         as `wait_running` (retain across failed reads per `R-1T7K3`, update via `format_pending_reason`, clear on a
         successful read without a pending reason), format `Terminated` via `format_termination_reason(...)`
         (`"Tensorlake ended the preparation sandbox ({reason})"`), and format timeout via
         `format_start_timeout("the preparation sandbox", self.snapshots.timings.start, last_pending.as_deref(), &polls.failure_note())`.
       - In `ensure_prepared_snapshot_inner`, when `step.wait_note()` is `Some(note)`, append `" — {note}"` to the step
         progress line.
     - **Settings → Recipes and launcher New sandbox** (`crates/gui/farhelm-gui/src/settings/recipes.rs` and
       `crates/gui/farhelm-gui/src/settings/recipes/prepared.rs`):
       - In `snapshot_status` (`BuildView::Building`, which also drives the launcher's New sandbox build view via
         `settings/recipes/build.rs` per `R-BVTTT` / `R-B0KFE`) and `prepared_status` (`PrepareView::Preparing`), when
         `step.wait_note()` is `Some(note)`, append `" · {note}"` as app text (`Words::App` / `Line::app`).

5. **Bookkeeping, specs, and effort cleanup**:
   - In each PR that resolves a finding, delete that finding's file under `efforts/user-experience-tweaks/`, remove its
     bullet from `efforts/user-experience-tweaks/INDEX.md`, and update the area count in `INDEX.md`:
     - PR 1: `unsuitable-base-image-fails-unclearly.md`, `container-host-check-omits-fix.md`.
     - PR 2: `preparation-name-clash-names-no-sandbox.md`, `sandbox-capacity-wait-hides-reason.md`.
   - In the final code PR (PR 2), remove the `TODO.md` entry assigned to
     `plans/queue/environment-provider-diagnostics.md` and verify with `python3 -B scripts/todo-picker.py check`.
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan: do not edit `Status:`, direction, existing
     decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per
     `plans/.agents/planning.md`, "Planning: "plan to implement <TODO items>"").
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages"). Leave an optional factual pointer note in `website/docs-notes.d/` only
     if a non-obvious gotcha would otherwise be missed.

## Decisions already made

- **Scope:** Address exactly the four verified findings above. Do not alter Podman probe commands, check timeouts, or
  Tensorlake polling intervals (`R-1T7K3`, `R-B0VDK`, `R-7TNT4`).
- **Execution mode:** No-workhorse mode.
- **Per-PR review gate:** Option 4 — a single fresh-context agent with the general review charter below on
  `gpt-6.3-astra` at `medium` reasoning effort (no skill), before finishing each PR.
- **Narrow missing-`/sbin/init` translation keeping Podman evidence (`R-R73TB`, `R-Q0BDK`):** Keep `Podman::run`'s
  `bootstrap: bool` (since `--entrypoint /sbin/init` is passed iff `!bootstrap`), translate
  `!bootstrap && output.code == Some(127) && output.signal.is_none() && output.stderr.contains("/sbin/init")` by passing
  the missing-systemd diagnosis into `command_failure(..., &output)` so Podman's exit status and masked stderr remain
  visible (honoring `R-Q0BDK`'s 2026-12-19 maintainer confirmation), keep `CreateRefused` so `Podman::helper` runs its
  absence lookup, and leave every other exit status, signal, or bootstrap start on `"the container could not start"`.
- **Guarded host-check remedies (`R-0GZCQ`, `R-F96FM`):** Attach missing-Podman and `systemd-run --user` remedies in
  `podman_probe.rs` only on completed nonzero exits other than 255 with no signal, so timeouts, spawn errors, startup
  noise, and SSH exit 255 never show misleading setup advice. In `validate_info`, advise checking both a running systemd
  user session and `containers.conf` when `cgroupManager != "systemd"`.
- **Provider-specific readiness noun without shared branching (`R-48XTJ`, `R-ZK4YA`):** Keep
  `ReadinessSubject { Sandbox, Container }` supplied directly by the Tensorlake and Podman builders rather than
  replacing "sandbox" with a neutral word: it honors the finding's explicit request to say "container" for containers,
  keeps Tensorlake's wording unchanged, avoids golden churn in `crates/gui/farhelm-gui/src/goldens/settings.rs`, avoids
  provider branching in shared code, and adds nothing to `ProviderKind` (`R-M46JE`).
- **Static step wait note instead of a new wire field:** Add `BuildStep::wait_note()` and `PrepareStep::wait_note()` in
  `crates/farhelm-proto/src/recipes.rs` rendered as app text in Settings, the launcher, and build/preparation progress
  forwarding, rather than adding a live `detail` wire field to `BuildView::Building` / `PrepareView::Preparing`. The
  long wait is the 10-minute `create_sandbox` call (where Tensorlake sends no reason), `Starting` already carries the
  busy wait note and keeps any formatted `pending_reason` for the timeout message, and host/session creation continues
  showing live formatted `pending_reason` (with explicit lifecycle transitions) through `progress.step(...)`. This
  avoids wire changes, `Progress` `Clone` churn, and drawing Farhelm's own static text as `Words::Host`.
- **Trimmed Tensorlake wait formatters (`R-R73TB`, `R-CMWQX`):** Translate only known capacity codes
  (`no_resources_available`, `no_capacity`, case-insensitively) with recorded `R-R73TB` reasoning, keeping
  `ImageNotFound` and all unknown codes verbatim alongside distinct `error_details`; rely on
  `HttpTensorlake::get_sandbox`'s `clean_message` rather than re-running `shell::shown`; format timeout minutes via
  `timeout.as_secs() / 60`.

## Implementation outline and requirement sources

### Requirement sources

1. **User requirements and settled decisions:**
   - The four verified findings from `efforts/user-experience-tweaks/` (`unsuitable-base-image-fails-unclearly.md`,
     `container-host-check-omits-fix.md`, `preparation-name-clash-names-no-sandbox.md`,
     `sandbox-capacity-wait-hides-reason.md`).
   - Settled planning decisions recorded under "Decisions already made" (focused scope, no-workhorse mode, Option 4
     `gpt-6.3-astra` `medium` per-PR review gate, per-PR effort cleanup, final-PR `TODO.md` removal).
2. **Binding repository constraints:**
   - Every rule listed under `## Spec compliance` (`### Must honor` and `### Must change`) below.
   - `AGENTS.md`, "Code rules", "Conventional Commits", "Changelog fragments", "Tests and validation", and "TODO.md and
     FLAKES.md"; `website/AGENTS.md`, "Regular changes do not edit docs pages"; `plans/AGENTS.md` and
     `plans/.agents/executing.md`.
3. **Planner-proposed implementation choices:**
   - **Existing mechanisms to reuse:**
     - `Podman::run`, `definite_refusal`, `command_failure`, and `CreateRefused` in
       `crates/farhelm-helm/src/environment/podman.rs` (keeping `bootstrap: bool`).
     - `build_script::readiness_script` in `crates/farhelm-helm/src/tensorlake/build_script.rs` (adding
       `ReadinessSubject` rather than duplicating the script for Podman).
     - `prerequisite`, `command_failure`, and `validate_info` in `crates/farhelm-helm/src/environment/podman_probe.rs`
       (adding an optional guarded remedy on `prerequisite` rather than a parallel diagnostic layer).
     - `StatusPolls::failure_note()` and `HttpTensorlake::get_sandbox`'s `clean_message` across `hosts.rs` and
       `build.rs`.
     - `BuildStep` and `PrepareStep` helper methods in `crates/farhelm-proto/src/recipes.rs` (adding `wait_note()`
       beside `label()`), consumed by `settings/recipes.rs` (`snapshot_status`, also used by
       `launcher/view/recipe_build.rs`), `settings/recipes/prepared.rs` (`prepared_status`), and `tensorlake/build.rs`.

### Planned PR stack (2 PRs)

1. **PR 1 (`plan/environment-provider-diagnostics/01-container-base-and-host-checks`):**
   - In `crates/farhelm-helm/src/tensorlake/build_script.rs`, add
     `pub(crate) enum ReadinessSubject { Sandbox, Container }` with `noun(self) -> &'static str`, update
     `ready(subject)` / `readiness_script` so PID 1 and passwordless-sudo messages say `"container"` for Podman and
     `"sandbox"` for Tensorlake, update callers in `crates/farhelm-helm/src/tensorlake/build.rs` and
     `crates/farhelm-helm/src/environment/podman/build.rs`, and add readiness tests covering both subjects.
   - In `crates/farhelm-helm/src/environment/podman.rs` (`Podman::run`), keep `bootstrap: bool` and translate
     `!bootstrap && output.code == Some(127) && output.signal.is_none() && output.stderr.contains("/sbin/init")` via
     `command_failure("This image does not contain systemd (/sbin/init was not found). Choose an image that boots systemd", &output)`
     (with the `R-R73TB` comment on site), still wrapped in `CreateRefused` via `definite_refusal(&output)`. Keep every
     other failure on `command_failure("the container could not start", &output)`. Add tests in
     `crates/farhelm-helm/src/environment/podman/tests.rs` / `failure_tests.rs` covering:
     - custom-base missing `/sbin/init` preserving exit status 127 and masked stderr, both when follow-up `exists`
       confirms absence (clears helper record) and when a created container remains (retains helper record per
       `R-S1AE1`),
     - exit 127 without `/sbin/init`,
     - exit 125, 126, and 255 with `/sbin/init`.
   - In `crates/farhelm-helm/src/environment/podman_probe.rs`:
     - Add an optional guarded remedy parameter to `prerequisite` (and wrapper `run_with_remedy`), keeping `run(...)`
       unchanged; attach the remedy only when
       `observation.value.signal.is_none() && observation.value.code != Some(255)` (never on timeouts, spawn errors,
       startup noise, signals, or exit 255), formatting inline cleanly with `command_failure(...)` followed by
       ` — {remedy}` and public as `"{reason}. {remedy}"`.
     - Wire the guarded remedies onto `command -v podman` and `systemd-run --user` in `probe_inner`.
     - Pass `route: &BaseRoute` into `validate_info(&text, route)` with the concrete next steps for rootless (SSH vs
       Local), cgroup v2, systemd cgroup manager (mentioning both systemd user session and `containers.conf`), and
       version floor.
     - Update/add unit tests in `podman_probe.rs` covering SSH vs Local `validate_info` messages, completed nonzero
       failure remedies, and verifying that exit 255 and timeouts on `command -v podman` / `systemd-run --user` do
       **not** attach the new remedies.
   - Update `CONTRACT/environments-recipes.md` (`R-XSY62`), `crates/farhelm-helm/src/environment/INTERNALS.md`
     (`R-Q0BDK`, `R-QZZZ4`, `R-N5E9X`), and `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (`R-6VAHC` `enforced_by`)
     using the exact texts in `## Spec compliance`, `### Must change`.
   - Remove `efforts/user-experience-tweaks/unsuitable-base-image-fails-unclearly.md`,
     `efforts/user-experience-tweaks/container-host-check-omits-fix.md`, and their `INDEX.md` bullets (updating the area
     count); add a changelog fragment under `releasing/changelog.d/`.

2. **PR 2 (`plan/environment-provider-diagnostics/02-tensorlake-wait-and-clash-messages`):**
   - In `crates/farhelm-helm/src/tensorlake/build.rs` (`prepare_steps`), name `ctx.sandbox` in the preparation
     name-clash error, matching `clean_leftovers`.
   - In `crates/farhelm-helm/src/tensorlake/api.rs`, add `CREATE_BUSY_WAIT_NOTE`, `format_pending_reason`,
     `format_termination_reason`, and `format_start_timeout` (with the `R-R73TB` comment on site, translating only
     `no_resources_available` / `no_capacity`, keeping `ImageNotFound` and unknown codes verbatim alongside distinct
     `error_details`, and formatting timeout minutes via `timeout.as_secs() / 60`), with unit tests covering known
     capacity codes (mixed case), unknown codes, distinct vs duplicate `error_details`, blank values, and timeout
     formatting.
   - In `crates/farhelm-proto/src/recipes.rs`, add `pub fn wait_note(self) -> Option<&'static str>` to `BuildStep` and
     `PrepareStep` returning `Some("This can take several minutes when Tensorlake is busy.")` for `Creating` and
     `Starting` (and `None` otherwise), with unit tests in `crates/farhelm-proto/src/tensorlake/recipes_tests.rs`.
   - Wire the shared helpers and wait note into:
     - `crates/farhelm-helm/src/tensorlake/hosts.rs` (`create_recorded`): publish `CREATE_BUSY_WAIT_NOTE` before
       `create_sandbox`, replace with `"Waiting for the sandbox to start."` after create returns or adoption, publish
       formatted `pending_reason` when present and restore `"Waiting for the sandbox to start."` + clear `last_pending`
       on a successful poll without a pending reason, preserve both on failed polls (`R-1T7K3`), format `Terminated` and
       15-minute timeout with the shared helpers (keeping `FailedWithNextStep`), and publish
       `"Connecting to the sandbox."` before `wait_tensorlake_ssh` once `Running`.
     - `crates/farhelm-helm/src/tensorlake/build.rs` (`wait_running`, `prepare_steps`, `join_or_build_missing`,
       `ensure_prepared_snapshot_inner`): share `last_pending` tracking (retain on failed reads, clear on successful
       reads without a pending reason), shared `format_termination_reason`, and shared `format_start_timeout` in both
       `wait_running` and `prepare_steps`; append `" — {note}"` when `step.wait_note()` is `Some(note)` in
       `join_or_build_missing` and `ensure_prepared_snapshot_inner`.
     - `crates/gui/farhelm-gui/src/settings/recipes.rs` (`snapshot_status`, shared with the launcher's New sandbox) and
       `crates/gui/farhelm-gui/src/settings/recipes/prepared.rs` (`prepared_status`): append `" · {note}"` as app text
       when `step.wait_note()` is `Some(note)`.
   - Add/update tests in:
     - `crates/farhelm-helm/src/tensorlake/hosts_tests.rs` (busy note before create, Pending without reason replacing
       busy note with `"Waiting for the sandbox to start."`, formatted pending reason, Running after a capacity reason
       publishing `"Connecting to the sandbox."` before SSH wait, timeout retaining `last_pending` across transient poll
       errors, and combined `termination_reason` + `error_details`),
     - `crates/farhelm-helm/src/tensorlake/build_tests.rs` (updating
       `a_failed_last_read_keeps_the_reason_the_builder_is_pending` and timeout assertions to the shared wording,
       verifying `termination_reason` + `error_details` and `join_or_build_missing` wait note),
     - `crates/farhelm-helm/src/tensorlake/prepared_tests.rs` (preparation name clash naming `ctx.sandbox`,
       `termination_reason` + `error_details`, timeout retaining `last_pending` across poll errors, and
       `ensure_prepared_snapshot_inner` wait note),
     - `crates/gui/farhelm-gui/src/settings/recipe_tests.rs`,
       `crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs`, and
       `crates/gui/farhelm-gui/src/launcher/recipe_build_tests.rs` (verifying `wait_note()` appears on `Creating` and
       `Starting` and is omitted on later steps).
   - Update `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (`R-B0VDK`), `CONTRACT/environments-sandbox-sessions.md`
     (`R-XVXMX`), `CONTRACT/tensorlake-hosts.md` (`R-198J4`), and `CONTRACT/environments-recipes.md` (`R-1927H`,
     `R-P2A7C`) using the exact texts in `## Spec compliance`, `### Must change`.
   - Remove `efforts/user-experience-tweaks/preparation-name-clash-names-no-sandbox.md`,
     `efforts/user-experience-tweaks/sandbox-capacity-wait-hides-reason.md`, their `INDEX.md` bullets (updating the area
     count), and the `TODO.md` entry assigned to this plan; update the changelog fragment under
     `releasing/changelog.d/`.

### Validation approach

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `.agents/validation.md` (`## Finishing work`
and only the applicable check entries) — run targeted checks that add real evidence rather than mechanically running the
full suite, and use boats or the SSH test worker for slow builds/tests when the maintainer's settings provide them:

- Targeted unit/GUI tests in `farhelm-proto` (`tensorlake::recipes_tests`), `farhelm-helm` (`environment::podman`,
  `environment::podman_probe`, `tensorlake::build_script`, `tensorlake::build_tests`, `tensorlake::prepared_tests`,
  `tensorlake::hosts_tests`, `tensorlake::tests`, `tensorlake::api`), and `farhelm-gui` (`settings::recipe_tests`,
  `settings::recipe_place_tests`, `launcher::recipe_build_tests`) through `python3 scripts/record-test-run.py`.
- `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, `dprint check` on changed Markdown files, and
  `python -B scripts/check-test-sleeps.py` per `docs/test-sleep-check.md` when touching Rust tests. Check GUI goldens
  only if any golden fixture is affected (existing scenes use `BuildStep::Packages` and `PrepareStep::Installing`, which
  omit `wait_note()`).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new wire field, adding a new
probe command, changing Tensorlake polling intervals or retry policy, adding a new database column, or generalizing a
mechanism the outline did not plan), run a fresh-context review at your own model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, proposed departure, and the simpler alternative
ruled out. Repeated corrective reviews on the same component also trigger reassessment before another repair round. Any
same-model sub-agent you launch receives bounded units within this outline and reports discovered out-of-outline
dependencies at its return rather than inventing them.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill on top of the step-6 base (`main@origin`, or this plan's
  own open PRs when resuming; never stack on another plan's PRs and never rebase onto `main@origin` mid-stack or before
  delivery, per `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/environment-provider-diagnostics/01-container-base-and-host-checks` and
  `plan/environment-provider-diagnostics/02-tensorlake-wait-and-clash-messages`.
- Keep every PR a draft; never mark a PR ready and never merge.
- Restructure an earlier PR in this stack rather than stacking a fixup PR on top, including PRs from an earlier run of
  this plan.
- Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for every PR.

## Review gate

- **Per-PR code review (explicit demand — Option 4):** Before finishing each PR, launch a single fresh-context agent
  with the general review charter below on `gpt-6.3-astra` at `medium` reasoning effort, with no skill (natively if
  available, otherwise via `$scode-harness-shellout`; never embed shell launch commands). Supply the checkout root
  (filled in at run time), the commit range or bookmark to review, the goal acceptance criteria for that PR, a private
  findings file in your scratch directory, `.agents/test-authoring.md` verbatim when tests or fixtures changed, and this
  complete charter:
  - Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
    this goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and
    whether a simpler shape would), and idiomatic Rust/GPUI code.
  - Report findings to the named file, most severe first, with file path, quoted code, what is wrong, and the smallest
    fix. Edit nothing and touch no VCS state.
  - Address every valid finding in the owning PR before moving on.
- **Whole-stack spec-compliance review (step 11):** Never commission a spec-compliance review per PR at step 8. Once the
  whole stack meets the done criterion, run one whole-stack spec-compliance review over `<stack-base>..<stack-tip>` per
  `plans/.agents/executing.md`, "Executing one plan", step 11.
- **Holistic user-facing text review (step 11):** Because this stack adds and modifies user-visible in-app wording
  (Podman base and host-check errors, preparation name-clash errors, Tensorlake busy-wait and capacity/termination
  wording, and Settings/launcher running build/preparation lines), run one holistic user-facing text review over
  `<stack-base>..<stack-tip>` right after the step-11 spec-compliance review per `.agents/user-facing-text-review.md`
  (hard-coded to `gemini-4-neon` at `high` effort via Antigravity; never per PR at step 8), folding accepted fixes into
  their owning PRs.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run (never write a custom watchdog):

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-environment-provider-diagnostics-watchdog.json` in the parent
  directory of the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the
  `plan/environment-provider-diagnostics` record directory, per `plans/.agents/outside-files.md`, "Files outside the
  repository").
- **Watched paths and thresholds:** Pass `--status <file>` and `--interval 60`, with a separate `--path` for: the root
  of the checkout the executing session runs in (added at run time), the user's home directory, the system temporary
  directory, the directory holding the status file, your session's scratch directory (added at run time), and any
  worktree or build directory created on another filesystem (restart the sampler with it added). Keep the script's
  default alert thresholds.
- **Verification first:** Once per session before starting the real monitors, prove delivery on fresh throwaway status
  files in your scratch directory with `--interval 5` using the same mechanism as the real monitors (`--synthetic-alert`
  delivers `ALERT`, killing the sampler via its status-file `pid` reports an exit, and `--stall-after 2` watched by an
  observer armed first delivers `STALE` within two intervals), then stop all throwaway runs.
- **Harness wiring:**
  - **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
    `watchdog sample --status <file> --path <dir>...` under a second Monitor (both at the 30-minute maximum timeout),
    observer first, keeping both in step whenever either expires or restarts, then run `watchdog check --status <file>`.
  - **Codex:** Load `skillette` and arm `watchdog observe --status <file> --exit-on-event` first and then
    `watchdog sample ...` as two separate runs via `skillette-codex-wake-on-exit`, then run
    `watchdog check --status <file>`. On an observer exit 10 callback, acknowledge it and arm a fresh observer; on
    `STALE`, also stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and re-arm both.
  - **Fallback:** If the harness has neither mechanism or verification fails, log that fact, run `watchdog sample` as a
    plain background process, and run `watchdog check --status <file>` before every new workload launch and at natural
    boundaries (never poll on a timer or lengthen the interval). Missing `deno` pauses launches until it is available.
- **Acting and lifecycle:** On `ALERT`, `WORSE`, or a failing `check`, pause new launches until owned worktrees/caches
  or the responsible delegate are cleaned up and `check` passes again (or log a blocker if nothing owned can free
  enough). On `STALE`, `ERROR`, or a dead monitor, pause new launches until monitoring is restored (stopping any hung
  sampler first) and `check` passes. Record handles, paths, and mechanism in `log.md`, reconcile any fresh existing
  heartbeat on resume before starting new monitors, and stop all owned monitors when closing the plan.

## Decision logging and unattended fallback

Log every non-trivial implementation choice and its alternatives in `log.md` with a scannable `DECISION` label.

Follow `plans/AGENTS.md`, "Unattended means no questions", and `plans/.agents/executing.md`, "Executing one plan", step
10: never ask the maintainer anything in conversation — no direct questions, no harness question tool prompts, no
optional next-step menus, no waiting for confirmation. Settle routine implementation forks within this plan's scope, log
them as `DECISION`, and carry on. If you encounter a genuine product decision, material scope expansion, weakened
guarantee, or an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need
the maintainer", push consistent work and block via `queue block`. Record things to know, effort reassessment, and
optional follow-ups in the delivery report.

## Done criterion

The goal is complete when:

- Every PR in the two-PR linear draft stack exists on GitHub and has passed its `gpt-6.3-astra` (`medium`) per-PR review
  gate and targeted validation checks (including `python3 -B scripts/spec-for check`,
  `python3 -B scripts/todo-picker.py check`, `python3 releasing/check-changelog.py format`, `dprint check`, and
  `check-test-sleeps.py`).
- All four kept findings (`unsuitable-base-image-fails-unclearly.md`, `container-host-check-omits-fix.md`,
  `preparation-name-clash-names-no-sandbox.md`, `sandbox-capacity-wait-hides-reason.md`) are resolved and removed from
  `efforts/user-experience-tweaks/` and `efforts/user-experience-tweaks/INDEX.md` (with updated area count), and the
  `TODO.md` entry for this plan is removed in the final code PR.
- Every spec edit listed under `## Spec compliance`, `### Must change` is applied in its owning PR.
- Any `## Decisions` entries added to this plan are satisfied.

Whole-stack spec-compliance review, holistic user-facing text review, report delivery, and closing follow under
`plans/.agents/executing.md`, "Executing one plan", steps 11–12.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- `python3 -B scripts/spec-for crates/farhelm-helm/src/environment/podman.rs crates/farhelm-helm/src/environment/podman/build.rs crates/farhelm-helm/src/environment/podman_probe.rs crates/farhelm-helm/src/tensorlake/api.rs crates/farhelm-helm/src/tensorlake/build.rs crates/farhelm-helm/src/tensorlake/build_script.rs crates/farhelm-helm/src/tensorlake/hosts.rs crates/farhelm-proto/src/recipes.rs crates/gui/farhelm-gui/src/settings/recipes.rs crates/gui/farhelm-gui/src/settings/recipes/prepared.rs CONTRACT/environments-recipes.md CONTRACT/environments-sandbox-sessions.md CONTRACT/tensorlake-hosts.md crates/farhelm-helm/src/environment/INTERNALS.md crates/farhelm-helm/src/tensorlake/INTERNALS.md`
- `python3 -B scripts/spec-for --part environments-containers`
- `python3 -B scripts/spec-for --part environments-recipes`
- `python3 -B scripts/spec-for --part tensorlake-hosts`
- `python3 -B scripts/spec-for --part environments-sandbox-sessions`

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-BN9KY`, `R-KJ5VF`: Every failed operation surfaces a concrete, actionable error
  fitting the failure it is attached to; remote/provider text stays untrusted, bounded, escaped, and secret-free while
  ordinary error evidence is kept; Settings and the launcher keep the same build status wording.
- `INTERNALS.md` `R-R73TB`, `R-F64VS`: Record case-by-case cross-layer reasoning on site both at `Podman::run`'s
  exit-127 translation and at Tensorlake's `format_pending_reason` / `format_termination_reason` capacity-code
  translations; preserve `R-Q0BDK`'s 2026-12-19 maintainer confirmation to show Podman's command diagnosis.
- `INTERNALS.md` `R-48XTJ`, `crates/farhelm-helm/src/environment/CONTRACT.md` `R-0GR9Q`, `R-H9ZJQ`, and
  `crates/farhelm-helm/src/environment/INTERNALS.md` `R-M46JE`: No provider branches or wildcard arms in shared code,
  and no unused static methods added to `ProviderKind`.
- `CONTRACT/security.md` `R-07RYQ`, `CONTRACT/keyboard-focus.md` `R-R6TZG`, `CONTRACT/launcher-flow.md` `R-E733N`,
  `R-B0KFE`, `CONTRACT/environments-recipes.md` `R-BVTTT`, `CONTRACT/launcher-composer.md` `R-QXVGM`,
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-BHA03`, `R-7KPFS`, `R-V21EK`, `R-N9C6S`, `R-95RYK`: Keep
  Tensorlake-supplied wait text escaped and direction-isolated on step messages (named for assistive technology, never
  announced on the launch pill), render static `wait_note()` as app text in Settings and the launcher keeping ordinary
  text color on running lines, and keep the status regions' accessible labels complete.
- `crates/farhelm-proto/CONTRACT.md` `R-5MTN3`, `R-NKEZ1`, `R-MV2BV`, `R-WVPRC`: Keep `wait_note()` once in
  `farhelm-proto` without changing wire serialization, recipe save shapes, or staleness.
- `CONTRACT/environments-containers.md` `R-8A4M7`, `R-CNTV1`, `R-CWJ7Q`, `R-S1AE1`, `R-6ECXQ`, `R-778KG`, `R-APDPJ`,
  `R-YQE0R` and `crates/farhelm-helm/src/environment/INTERNALS.md` `R-7TNT4`, `R-F96FM`, `R-Q0BDK`, `R-M94MJ`,
  `R-PZCF1`, `R-5AQEC`, `R-N5E9X`, `R-QZZZ4`, `R-XAA0M`: Keep Podman probe requirements, cached fields, SSH exit-255 and
  startup-banner precedence, place-proof checks before interpreting exit status, manager-environment privacy, proxy
  credential masking, helper cleanup only on confirmed absence (leaving an unanswered create or remaining container
  pending), and fixed container launch-progress step names intact.
- `CONTRACT/environments-recipes.md` `R-XSY62`, `R-1927H`, `R-P2A7C`, `R-EVWJS`, `R-YTTP7`, `R-JDKE0`, `R-ZK4YA`,
  `R-B3VGA`, `R-VSMGA`, `R-B47CD` and `CONTRACT/environments-sandbox-sessions.md` `R-XVXMX`, `R-DS5H8`: Keep custom-base
  requirement checking first, leave unrelated same-name sandboxes untouched while naming the occupying preparation
  sandbox, keep fixed sandbox launch step names (`Creating a <recipe> sandbox…`) while updating only `step.message`, and
  preserve existing build/preparation/cleanup invariants.
- `crates/farhelm-helm/src/tensorlake/INTERNALS.md` `R-1T7K3`, `R-7JSGJ`, `R-1XNN0`, `R-7VB51`, `R-301NF`, `R-HEJ53`,
  `R-CMWQX`, `R-5327A`, `R-B0VDK`, `R-6VAHC`, `R-DKE2D`, `R-K9DPW`, `crates/farhelm-helm/src/tensorlake/CONTRACT.md`
  `R-WNNMX`, `R-38S1R`, `R-37D2V`, `crates/farhelm-helm/INTERNALS.md` `R-3FF5Q`, `CONTRACT/tensorlake-hosts.md`
  `R-B2292`, and `crates/farhelm-helm/src/environment/CONTRACT.md` `R-0NTQR`: Keep Tensorlake timeouts (30 s calls, 10
  min creates, 15 min start polls), no retries/redirects, transient poll-failure tolerance with retained `last_pending`
  and `StatusPolls::failure_note()`, key redaction/message cleaning, `FailedWithNextStep` envelopes on host failures,
  and bare stored `last_failure.message` / `last_prepare_failure.message`.
- `CONTRACT/agent-cli-environments.md` `R-VZRF9`, `R-J2P84`, `R-6Y7V6` and `CONTRACT/notifications-notices.md`
  `R-W070H`: A failed agent launch still answers the waiting command or posts the failed-launch notice, which names why
  it failed.

### Must change

All edits below follow directly from the four kept findings and settled behavior; none meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security-critical boundary change, no
fundamental cross-cutting principle change, and no genuine product ambiguity):

1. **`R-XSY62`** (`CONTRACT/environments-recipes.md`, PR 1) — _follows directly from
   `unsuitable-base-image-fails-unclearly` (building on `container-recipe-diagnostics.md`'s update)_:
   - Current summary (after `container-recipe-diagnostics.md`):
     `A custom base must run systemd as init, allow passwordless sudo, be Ubuntu or Debian with apt, include bash, curl and git, and (for a custom container image) already contain the configured login user; the build checks these first.`
     (unchanged).
   - Current detail (after `container-recipe-diagnostics.md`): ends with
     `For a missing login user it names the account and points to **Container login user** in the recipe.`
   - Proposed detail addition (appended after that sentence):
     > A custom container image without `/sbin/init` cannot start, so the build reports that failure as missing systemd.
   - Add the new missing-`/sbin/init` and container-subject readiness tests to `enforced_by`.
2. **`R-Q0BDK`** (`crates/farhelm-helm/src/environment/INTERNALS.md`, PR 1) — _follows directly from
   `unsuitable-base-image-fails-unclearly`; preserves `R-Q0BDK`'s 2026-12-19 confirmation and every privacy and masking
   boundary_:
   - Current summary: unchanged.
   - Current detail (after `container-recipe-diagnostics.md`): ends with
     `When the login lookup finds no such account (getent exits 2 with no error output), the message names the missing account instead of the status.`
   - Proposed detail addition (appended after that sentence):
     > When starting a container with `--entrypoint /sbin/init` fails with exit status 127 and stderr naming
     > `/sbin/init`, the message names missing systemd before the status and stderr.
   - Add the new missing-`/sbin/init` test to `enforced_by` on `R-Q0BDK` and `R-QZZZ4`, and add the container-subject
     readiness test to `enforced_by` on `R-N5E9X` (and `R-6VAHC` in `crates/farhelm-helm/src/tensorlake/INTERNALS.md`).
3. **`R-B0VDK`** (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`, PR 2) — _follows directly from
   `sandbox-capacity-wait-hides-reason`_:
   - Current summary:
     `A snapshot build runs fixed steps with fixed bounds: cleaning, creating, starting, connecting, packages, agents, snapshotting, finishing (list in detail).`
     (unchanged).
   - Current detail bullets:
     - ``- **creating**: the recipe's image or snapshot base, with Tensorlake Ubuntu resolved through the one `tensorlake/ubuntu-systemd` constant; the recipe's CPUs, memory and disk; a 900-second idle timeout; `auto_resume` off;``
     - `- **starting**: poll every 2 s for up to 15 minutes; terminated fails with Tensorlake's reason;`
   - Proposed detail bullets:
     - ``- **creating**: the recipe's image or snapshot base, with Tensorlake Ubuntu resolved through the one `tensorlake/ubuntu-systemd` constant; the recipe's CPUs, memory and disk; a 900-second idle timeout; `auto_resume` off; progress says meanwhile that Tensorlake may take several minutes when busy;``
     - `- **starting**: poll every 2 s for up to 15 minutes, noting that the wait can take several minutes when busy and keeping any pending reason for the timeout message alongside any last poll error (R-1T7K3); terminated fails with Tensorlake's reason and any separate error details. Known capacity codes appear in plain words. Snapshot preparation uses the same wait wording; the creation of a host's or session's sandbox words the pending reason, termination reason and timeout the same way (R-XVXMX says what a launch shows meanwhile);`
   - Add the new wait-reason tests in `build_tests.rs`, `prepared_tests.rs`, and `hosts_tests.rs` to `enforced_by`.
4. **`R-XVXMX`** (`CONTRACT/environments-sandbox-sessions.md`, PR 2) — _follows directly from
   `sandbox-capacity-wait-hides-reason`_:
   - Current summary:
     `Sandbox launch progress names Preparing, Creating a sandbox, Starting Farhelm in the sandbox, then session launch, each with elapsed time; no placeholder session is shown. The active preparation step shows its message and reason accessibly even without a place host.`
   - Proposed summary:
     `Sandbox launch progress names Preparing, Creating a sandbox, Starting Farhelm in the sandbox, then session launch, each with elapsed time; no placeholder session is shown. The active preparation step shows its message and reason accessibly even without a place host. Until Tensorlake has started the sandbox, the creating step's message says what Farhelm is waiting for: while the create request is out, that it can take several minutes when Tensorlake is busy, and after that Tensorlake's reason for the wait, or that the sandbox has yet to start if it gives none.`
   - Current detail item 2: `2. **Creating a <recipe> sandbox…**;`
   - Proposed detail item 2:
     `2. **Creating a <recipe> sandbox…**, with an escaped message until Tensorlake has started the sandbox: while the create request is out, that it can take several minutes when Tensorlake is busy; after that, any reason Tensorlake gives (known capacity codes in plain words), or else that Farhelm is waiting for the sandbox to start;`
   - Add the new `hosts_tests.rs` wait tests to `enforced_by`.
5. **`R-198J4`** (`CONTRACT/tensorlake-hosts.md`, PR 2) — _follows directly from `sandbox-capacity-wait-hides-reason`_:
   - Current summary: unchanged.
   - Current detail: `Its details show the sandbox name, recipe, CPU and memory.`
   - Proposed detail:
     `Its details show the sandbox name, recipe, CPU and memory. Its sandbox creation step carries the same wait message as a session launch (R-XVXMX).`
6. **`R-1927H`** (`CONTRACT/environments-recipes.md`, PR 2) — _follows directly from
   `sandbox-capacity-wait-hides-reason`_:
   - Current summary:
     `While a build runs the recipe row names its step ("step 5 of 9"); afterwards it shows build time and agent versions, or the failed step and reason with Retry.`
   - Proposed summary:
     `While a build runs the recipe row names its step ("step 5 of 9") and, while the builder sandbox is being created or started, notes that this can take several minutes when Tensorlake is busy; afterwards it shows build time and agent versions, or the failed step and reason with Retry.`
   - Detail: unchanged (remains empty).
   - Add the new `recipe_tests.rs` wait-note test to `enforced_by`.
7. **`R-P2A7C`** (`CONTRACT/environments-recipes.md`, PR 2) — _follows directly from
   `sandbox-capacity-wait-hides-reason`_:
   - Current summary: unchanged.
   - Current detail second bullet: `- a pulsing current phase and step count while preparing;`
   - Proposed detail second bullet:
     `- a pulsing current phase and step count while preparing, noting while creating or starting the preparer sandbox that the wait can take several minutes when Tensorlake is busy;`
   - Add the new `recipe_place_tests.rs` wait-note test to `enforced_by`.

### Concern checklist

Root `INTERNALS.md` concern triggers:

- **`R-3BX7G` (supervisor wire):** No — no helm–supervisor message or `PROTOCOL_VERSION` changes.
- **`R-6D400` (terminal and agent host wire):** No — neither `terminal-host` nor `agent-host` is touched.
- **`R-RDJKN` (release site and web):** No — nothing fetched from `get.farhelm.io` or `farhelm.io`, and no feedback
  endpoint change.
- **`R-ZM4W8` (persisted state):** No — no database schema, table, `state_json` layout, or stored default changes.
- **`R-QMPWJ` (running sessions):** No — running sessions and resumed conversations are unaffected.
- **`R-C5698` (installer and updater layout):** No — installer, updater, Mac bundle, and release site are untouched.

Path-independent concerns:

- **Older/newer component compatibility:** No — opened `crates/farhelm-proto/CONTRACT.md` (`R-5MTN3`, `R-NKEZ1`,
  `R-MV2BV`). Adding pure helper methods `wait_note()` to `BuildStep` and `PrepareStep` changes no wire field, serde
  encoding, persisted row, or snapshot fixture.
- **Restart survival / running session after update:** No — live build, preparation, and sandbox creation progress is
  already in-memory only; interrupted builds keep their persisted start marker.
- **Installer/updater/Mac bundle/release site:** No.
- **Agent CLI surface / terminal visibility:** Yes (narrow) — a failed `farhelm agent create --recipe` launch returns
  the improved Tensorlake wait/clash or Podman check/base error inside the existing error envelope; no CLI commands,
  flags, or parsed formats change. Opened `CONTRACT/agent-cli-environments.md` (`R-VZRF9`, `R-J2P84`, `R-6Y7V6`) and
  `CONTRACT/notifications-notices.md` (`R-W070H`): what the command waits for, prints, and reports as unknown is
  unchanged, and the new reason text can also appear in the saved failed-launch notice.
- **Outbound connection, credential flow, trust decision, or destructive action:** No — no new network calls,
  credentials, trust boundaries, or destructive paths are added; all provider/host text remains sanitized and escaped
  (`R-07RYQ`, `R-CMWQX`, `R-Q0BDK`).
- **Per-harness or per-provider branch outside `AGENTS.md`, "Code rules" homes:** No — `build_script::ready` takes a
  `ReadinessSubject` directly from each provider's own builder, and `Podman::run` / `podman_probe.rs` / `tensorlake/`
  live inside their own provider modules.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Not applicable — no new or
  changed UI action or overlap behavior is introduced; container builds, snapshot builds, snapshot preparations, and
  sandbox creations are already long-running (minutes) asynchronous operations, and Settings / launcher display only
  renders pushed progress and failure text.

### Execution-time spec review

Run the single whole-stack spec-compliance review once after the stack meets the done criterion per
`plans/.agents/executing.md`, "Executing one plan", step 11 (never per PR at step 8), and apply
`.agents/spec-compliance-review.md`, "Repeating a review" to any follow-up edits. Any unlisted rule change discovered
during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block
(`plans/.agents/executing.md`, "Executing one plan", step 10). Verified local text and spec corrections do not restart
ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
