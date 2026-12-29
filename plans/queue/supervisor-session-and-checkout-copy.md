# Clarify supervisor checkout, shell, cleanup, reporter, and Grok diagnostics

Replace raw internal errors and misnamed agent/archive wording across checkout refusals, vanished-checkout restarts,
delete checkout notices, shell startup and stop/delete/restart refusals, systemd cleanup failures, Pi/OMP reporter setup
and mismatch notifications, Grok version checks, and undeclared-command Restart help with plain, actionable
explanations.

**Executor effort:** Medium — nine localized wording, error-cause, and manifest fixes across supervisor, proto, and GUI
files, split cleanly into three draft PRs with targeted unit, GUI, and e2e test updates and no schema migrations or
breaking wire changes.

## Checkout

This goal runs inside a checkout of `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace containing
the executing session's working directory (a `.git` file counts as well as a `.git` or `.jj` directory). That is the
innermost checkout; never fall back to an enclosing checkout if the nearest one fails.

Before doing anything else, verify that at least one remote of that nearest checkout points to `scode/farhelm`,
comparing host, owner, and repository name (SSH and HTTPS URLs match, with or without `.git`). If not, stop before the
resume protocol, write nothing (the working log included), and report that this goal must start from a checkout of
`scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in.

## Dependencies

Wait for `supervisor-launch-errors.md` and `session-errors-and-retry.md` to land on `main` before starting this plan
(`(after supervisor-launch-errors.md, session-errors-and-retry.md)`):

- `supervisor-launch-errors.md` introduces `format_exec_failure` in `crates/farhelm-supervisor/src/launch.rs`, which PR
  3 reuses directly for Grok version-check `NotFound`/`PermissionDenied` failures.
- `session-errors-and-retry.md` rewrites Restart refusal wrappers in `crates/farhelm-supervisor/src/service/core.rs`
  (directly adjacent to `SessionSnapshot::unavailable_reason`) and
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs`, and updates
  `crates/farhelm-supervisor/src/service/notifications.rs` and `crates/gui/farhelm-gui/src/session_list/status.rs`.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/supervisor-session-and-checkout-copy` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"): `log.md` in the directory that command prints is the
working log (never beside the checkout), and `notes/` beside it holds artifacts for later claimers.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path. If `log.md` already exists or open
`plan/supervisor-session-and-checkout-copy/*` PRs exist on GitHub, read the entire log, the open PRs, and any
`## Decisions` entries on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative for what was
pushed), and resume from where the earlier run left off per `plans/.agents/executing.md`, "Executing one plan", step 7.
If neither `log.md` nor open plan PRs exist, this is a fresh start. Push records before every GitHub-mutating step per
`plans/.agents/outside-files.md`, "When records are pushed", and `plans/.agents/executing.md`, "Executing one plan",
step 9.

## Execution mode

This plan runs in explicit **no-workhorse mode**:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the maintainer's instruction to stop it
  immediately before continuing.
- Sub-agents at your own model and effort are allowed and worth considering when independent work can finish sooner
  without costing quality, at your judgment. Concurrent writers that might conflict may run in separate Git worktrees or
  jj workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents
  with explicit model and effort where supported, and use `$scode-harness-shellout` when a required model is not
  available natively.
- Exempt reviews and required sub-agents: the per-PR review gate keeps the exact model, effort, and charter demanded
  under `## Review gate`; scope reassessment runs at your own model and effort; and every sub-agent listed in
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of a Blocked question or report, the
  whole-stack spec-compliance review at step 11, and the step 11 holistic user-facing text review) is exempt from any
  delegation ban and never routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` resource watchdog immediately after the resume protocol and before any delegation, and keep
it running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-supervisor-session-and-checkout-copy-watchdog.json` in the parent
  directory of the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the
  outermost `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take
  its parent directory) — never inside the `plan/supervisor-session-and-checkout-copy` record directory
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the executing checkout root, the user's home
  directory, the system temporary directory, the directory holding the watchdog status file, your session's scratch
  directory (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created on another filesystem
  (restart the sampler with it added; a removed path is measured at its nearest existing parent). Use the 60-second
  interval and default alert levels (a filesystem under 5 GiB free or under a quarter of its size for filesystems
  smaller than 20 GiB, or under 10% free while also under 20 GiB; memory, including any cgroup limit, under 10%
  available while also under 4 GiB).
- **Verification:** In each session, before starting the real monitors, prove the delivery mechanism on new throwaway
  status files in your scratch directory with `--interval 5`: a sampler run with `--synthetic-alert` delivers `ALERT`, a
  sampler killed through the `pid` in its status file reports an exit, and a sampler run with `--stall-after 2`, watched
  by its own observer armed first, delivers `STALE` within two sample intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and
  run `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then
  `watchdog sample --status <file> --path <dir>...` as two separate `skillette-codex-wake-on-exit` runs (load
  `skillette` and follow that entry), then run `watchdog check --status <file>`. On exit 10, acknowledge and arm a fresh
  observer; after `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`,
  and arm a new sampler; then run `watchdog check --status <file>` and act. Stop this session's own runs only through
  their handles. (`codex exec` uses the fallback below.)
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop launching
  new delegates, remove gated worktrees and build caches this run owns, wait for or kill the delegate most likely
  responsible, and resume launches only once `check` passes again. If nothing the run owns can free enough, log the
  shortage as a blocker and keep launches paused (unclaiming per `plans/.agents/executing.md` if disk cannot be
  cleared). On `STALE`, `ERROR`, a monitor exit, or a failed heartbeat or unreadable source check: pause launches until
  monitoring is restored and `check` passes, killing any hung sampler first so two never write the same status file. A
  sampler that dies again before writing a sample, or a source that stays unreadable after a restart, is logged as a
  blocker and kept paused. `RECOVERED` or `FRESH` needs only `check`. Run `watchdog check --status <file>` before every
  new workload launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither delivery mechanism or verification fails, log that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and launches pause
  until `deno` is available. Record monitor handles, status and watched paths, and delivery mechanism in `log.md` and
  handoff notes. If the status file's heartbeat is still fresh when a session starts, stop the earlier session's
  monitors (via recorded handles or the status file's `pid`) before starting yours, and run `check` before the first
  launch on resume. Stop owned monitors when the plan closes (`plans/.agents/executing.md`, "Executing one plan", step
  12).

## Goal and acceptance criteria

### Goal

Resolve nine verified UX findings from `efforts/user-experience-tweaks/` across three focused draft PRs in one linear
stack:

1. **`missing-checkout-restart-error-unnamed.md`:** Apply the Restart-specific checkout wording at Restart's
   `origin_working_copy` guard in `crates/farhelm-supervisor/src/service/core.rs` — never by injecting Restart wording
   into `recover_checkout_destination`, which also serves retries of interrupted creates where the folder may still be
   `Planned` and never existed (`R-QE606`, `R-RAZTM`, `R-VX57K`):
   - Before calling `recover_checkout_destination`, check `origin.canonical_path` on disk (via `symlink_metadata`). When
     that lookup returns `ErrorKind::NotFound` (which covers a vanished checkout folder, a vanished checkout root, and
     an unplugged external drive whose mount point remains as an empty folder), refuse immediately with:
     `"The checkout folder {path} no longer exists. If you moved it, move it back, or use Clone in the app to start in a new checkout."`
     - Always qualify **Clone** with `"in the app"` because `farhelm agent restart` receives the same text (`R-6DFVM`),
       while `farhelm agent clone` defaults to the existing folder on ordinary hosts (`R-06X43`, `R-MA7AJ`) and is
       refused inside sandboxes/containers (`R-YJGVF`).
     - Say `"If you moved it, move it back"` rather than `"Put it back"` because Restart validates recorded directory
       identity (`R-FRD6K`, `R-469DZ`), so re-cloning or copying to the same path is refused. Never point to Replace,
       which targets the same recorded path (`R-2S528`).
   - Reword Restart's incomplete/unready preparation refusal so it names the checkout folder path and says Restart will
     not repeat checkout setup and to use **Clone in the app** to start in a new checkout (`R-9MZ90`). Check
     `PreparationState::Ready` in Restart's `origin_working_copy` block (preserving any `read_preparation_state`
     I/O/parse error and keeping existing identity/root/snapshot guards in `recover_checkout_destination` intact — if an
     existing test requires identity mismatch to win over non-Ready when both apply, run `verify_identity` before the
     non-Ready refusal). Keep `recover_checkout_destination` neutral (without mentioning Restart and without claiming a
     `Planned` folder `"no longer exists"`) so create-retry callers remain truthful (`R-0GZCQ`, `R-VX57K`, `R-R3VHH`).
   - Keep `IdentityStatus::DifferentObject` and `IdentityStatus::DeviceChangedUnconfirmed` guards intact (`R-FRD6K`).

2. **`checkout-refusals-omit-path-and-setting.md`:** Unify checkout-folder and preview refusal wording in
   `crates/farhelm-supervisor/src/service/core.rs` (`resolve_checkout_root`, `github_checkout_preview`,
   `checkout_path_too_long`, `fresh_root_constraint_error`) using a single module-level `CHANGE_THE_FOLDER` constant
   (`"Change this host's Checkout folder in its settings, or the Default checkout folder in Settings → Checkouts."`):
   - Replace internal terms (`"checkout root"`, `"title"`) with `"checkout folder"` and `"name"`, and end every
     root-caused refusal with `CHANGE_THE_FOLDER`.
   - Name the full folder path on refusals where printing it is safe and accurate (not absolute, not a directory,
     unusable/dangling link, missing parent components, `fresh_root_constraint_error`, occupied checkout path, and
     wrapped directory-listing / metadata OS errors in `github_checkout_preview`).
   - In `resolve_checkout_root`, expand `~` with `expand_tilde_path("checkout folder", ...)` instead of
     `expand_tilde_cwd` (so a missing `HOME` never produces `"working directory ..."`), and append `CHANGE_THE_FOLDER`
     to its refusals while keeping each refusal's `ErrorKind`. Send `tokio::fs::metadata(&canonical).await` errors
     through the same `"not usable"` refusal, naming the path and appending `CHANGE_THE_FOLDER`.
   - For the three exceptional refusals:
     - **Path over 4096 bytes (`resolve_checkout_root`):** do not echo 4+ KB into the refusal; change `"checkout root"`
       to `"checkout folder"` and append `CHANGE_THE_FOLDER`.
     - **Non-UTF-8 canonical path (`resolve_checkout_root`, `R-039HR`):** check the resolved path's byte length
       (`canonical.as_os_str().len() > 4096`) before UTF-8 validity so an over-long non-UTF-8 path takes the 4096-byte
       refusal and is not echoed here; otherwise name both the configured folder and where it leads, as
       `canonical_cwd_text` (`core.rs:4133-4146`) does for working directories:
       `"The checkout folder {root} resolves to {resolved}, which is not valid UTF-8. Farhelm does not support such paths. {CHANGE_THE_FOLDER}"`.
       `{resolved}` is `Path::display()` output, used only in the message and never as a path.
     - **Checkout path too long to move to the trash later (`checkout_path_too_long`, `R-K7H20`):** do not echo the path
       (which exceeds 4,030 bytes on Linux and would push advice past the agent CLI's 4,096-character cap, `R-6DFVM`).
       Say
       `"The checkout path would be longer than {limit} bytes, which leaves no room to move it to the trash later. Choose a shorter name. {CHANGE_THE_FOLDER}"`.
   - **Backward-compatible `NameError::Occupied` wording (`R-AF6SM`, `R-BHMV9`, `R-0776A`, `R-JS9B1`, `R-M7QSN`,
     `R-YVWZJ`):** Capture the conflicting candidate path in `github_checkout_preview`'s occupancy closure (do not
     change `NameError::Occupied` in `farhelm-proto`) and keep the exact legacy substring
     `"a directory with that checkout name already exists"` inside the new sentence:
     `"a directory with that checkout name already exists at {path}. Choose another name."`
     - Leave `crates/gui/farhelm-gui/src/launcher/view/checkout.rs` (`OCCUPIED`) untouched so BOTH older shipped apps
       with a newer supervisor AND newer apps with an older supervisor continue recognizing occupied names and advancing
       default/template base names on the same protocol version. Add a comment beside the supervisor sentence pinning
       that exact substring (`R-AF6SM`, `R-BHMV9`).
   - Keep `ErrorKind::Conflict` exclusively for `NameError::Occupied` in `github_checkout_preview` (`R-PM10G`,
     `R-WYPWZ`, `R-2G3Q7`) — wrapped directory-listing / metadata OS errors must never use `ErrorKind::Conflict`. Keep
     checkout refusals free of the `"working directory ..."` prefix (`R-6F1W6`).

3. **`not-archived-notice-avoids-word-trash.md`:** Replace `"was not archived"` and `"its root's archive folder"` in
   `crates/farhelm-supervisor/src/service/teardown.rs` with accurate trash vs permanent-deletion wording driven by
   `CheckoutDisposition` (`R-SGBA8`, `R-74JV4`) AND whether Farhelm confirmed the folder is this session's own checkout
   (`R-QTFBG`, `R-WW17C`, `R-469DZ`, `R-0GZCQ`):
   - Distinguish on `ArchiveSkipped` whether the failure was (a) a failed move/delete of a confirmed checkout folder,
     (b) an overlapping checkout record, (c) an unverified/replaced/mismatched folder, or (d) a checkout folder that is
     not there at all (`verified_root` failing with `ErrorKind::NotFound`). Classify by the `WorkingCopyError` variant
     and `IdentityStatus` — never by which step failed — because `archive_move_working_copy` and
     `reconcile_working_copy_archive` perform their own identity checks:
     - **Confirmed checkout, move/delete failed — `CheckoutDisposition::Archive` (ordinary hosts):**
       - When `may_have_moved` is `None`:
         `"The checkout at {path} could not be moved to the trash and stays where it is. Farhelm will not remove it, so delete it yourself when you no longer need it. Reason: {reason}"`.
       - When `may_have_moved` is `Some(...)`:
         `"Farhelm could not finish moving the checkout at {path} to the trash; it {whereabouts}. Farhelm will not remove it, so delete it yourself when you no longer need it. Reason: {reason}"`
         (replacing `"in its root's archive folder"` with `"in its checkout folder's trash folder"`).
     - **Confirmed checkout, move/delete failed — `CheckoutDisposition::Discard` (disposable sandboxes/containers where
       deleting the last session destroys the environment and every file in it per `R-21Z2X`, `R-CGF1W`, `R-313KE`):**
       - Never claim `"Farhelm will not remove it"`. Say instead:
         `"The checkout at {path} could not be deleted and {whereabouts}. Farhelm will not try again. Delete it yourself, or it will be deleted when the sandbox or container is deleted. Reason: {reason}"`
         (and
         `"Farhelm could not finish deleting the checkout at {path}; it {whereabouts}. Farhelm will not try again. Delete it yourself, or it will be deleted when the sandbox or container is deleted. Reason: {reason}"`
         when `may_have_moved` is `Some(...)`).
     - **Overlapping checkout** (both the pre-check overlap and `WorkingCopyError::OverlappingRecord`): Never give blind
       `"delete it yourself"` advice and never tell the user to check the session Delete just removed. Say:
       `"Farhelm left the folder at {path} alone because another session's checkout overlaps that path. Farhelm no longer manages this one. Check what the folder contains, and which sessions still use it, before deleting anything."`
       (keeping the `may_have_moved` whereabouts if the row was `ArchivePending`, `R-74JV4`).
     - **Unverified, replaced, or mismatched folder (`R-QTFBG`, `R-WW17C`, `R-469DZ`)** (`DifferentObject`,
       non-`NotFound` root mismatch while something exists at the checkout path, missing captured identity, unreadable
       identity, and
       `WorkingCopyError::{IdentityMismatch, DeviceChangedUnconfirmed, CreationTimeUnconfirmed, SourceIsArchiveRoot, WrongState}`
       — even when `verify_identity` returned `Matches`; do not group `CreationTimeUnconfirmed` with `RenameRefused`
       into class (a)): Never call it `"the checkout"` or give blind delete advice. Say:
       `"Farhelm left the folder at {path} alone because {reason}. Farhelm no longer manages it. Check what it contains, and that no other session uses it, before deleting it."`
     - **Interrupted earlier move (`ArchivePending` recovery via `reconcile_working_copy_archive`):** Use class (a) with
       `may_have_moved: None` **only** for `WorkingCopyError::RenameRefused`, which is raised after the identity check
       and moved nothing. `OverlappingRecord` uses the overlap wording with `may_have_moved` kept (`R-74JV4`). Missing
       root uses the missing-folder wording below with `may_have_moved` kept. For every other recovery error (including
       `IdentityMismatch`, `DeviceChangedUnconfirmed`, `CreationTimeUnconfirmed`, `SourceIsArchiveRoot`, `WrongState`,
       or an I/O error before identity confirmation), never give blind delete advice and always keep the journaled
       destination (`R-74JV4`):
       `"Farhelm could not finish moving the checkout at {path} to the trash; it {whereabouts}. Farhelm no longer manages it. Check what is at either place, and that no other session uses it, before deleting anything. Reason: {reason}"`
       (`"could not finish deleting the checkout at {path}"` for `Discard`). Whenever `may_have_moved` is `Some(...)`,
       every class keeps the whereabouts (`R-74JV4`).
     - **Checkout folder not there at all (`verified_root` fails with `ErrorKind::NotFound`):**
       `"The checkout folder {root} is not there now, so nothing was moved. If it is on a disk that is not connected, the checkout at {path} may still be on that disk. Farhelm no longer manages it."`
       (Using `"so nothing was deleted"` for `Discard`; for a row that was `ArchivePending`, replace
       `"nothing was moved"` / `"nothing was deleted"` with `"Farhelm could not finish moving the checkout"` /
       `"Farhelm could not finish deleting the checkout"` and add the journaled destination when known, `R-74JV4`.) This
       also resolves `review_feedback_queue/removed-checkout-root-said-to-stay.md`.
     - **Root present but not the recorded one, and nothing at the checkout path (for example an unplugged disk whose
       empty mount point remains):** when `verified_root` fails for any other reason, `may_have_moved` is `None`, and
       `symlink_metadata` of the checkout path returns `ErrorKind::NotFound`, say:
       `"The checkout at {path} is not there now, so nothing was moved. If it is on a disk that is not connected, it may still be on that disk. Farhelm no longer manages it."`
       (`"so nothing was deleted"` for `Discard`). The checkout is still released without claiming that it is gone.
     - **`late_released` reappeared-folder notice (applies to BOTH `Archive` and `Discard`, since no move was ever
       tried):**
       `"The checkout at {path} was missing when Farhelm deleted the session, but Farhelm couldn't confirm that it was still gone. Farhelm left whatever is at that path now and no longer manages it. Check what it contains before deleting it. Reason: its folder changed or could not be checked while the session was being deleted"`
       (keeping `late.reason` in the existing `warn!` log line so `store.rs` needs no edit and raw `WorkingCopyError`
       text never reaches the user).
   - Give every reason in plain words (no `"inconsistent ownership evidence"`, `"checkout root"`, `"archive"`, `"row"`,
     or `"record {id}"`, and no raw Rust `{status:?}`). Because `{e:#}` passes `WorkingCopyError`'s own `Display` text
     through from `working_copies.rs`, translate the typed `WorkingCopyError` in one exhaustive helper in `teardown.rs`
     and leave its `Display` text for logs (for example, `RenameRefused` ->
     `"the filesystem refused to move it: {cause}"`, `CreationTimeUnconfirmed` ->
     `"its filesystem records no creation time, so Farhelm can't confirm it is the folder it created"`,
     `IdentityMismatch` -> `"the folder there is not the one Farhelm recorded"`, `SourceIsArchiveRoot` ->
     `"the checkout overlaps its checkout folder's trash folder"`, and `ArchiveRoot*` variants speak of
     `"the trash folder"`, preserving operating-system causes).
   - For deferred discard-queue failure notices (`teardown.rs`), replace `"at the next start of Farhelm here"` with
     `"when this host's Farhelm supervisor next starts"` (or `"at the next start of Farhelm on this host"`).
   - Add `"R-TA5D5"` to `implements_rules` in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (since
     `teardown.rs` writes and tests the unresolved-checkout notice), and correct `finish_teardown`'s stale doc comment
     in `teardown.rs` so it matches `R-0H21T`.

4. **`shell-startup-errors-mention-agent.md`:** Make startup-failure and stopped-before-start wording program-neutral
   for shells and custom commands (`R-6PA0Z`):
   - In `crates/farhelm-supervisor/src/service/launch_artifacts.rs` (`wrapper_failure_detail`), replace all three
     `"the agent was never started: ..."` / `"before starting the agent"` strings with program-neutral wording
     (`"the session's program never started: ..."`, `"before starting the session's program"`).
   - In `crates/farhelm-proto/src/lib.rs`, change `STOP_BEFORE_START_ANNOTATION` from
     `"stopped before the agent finished starting"` to `"stopped before it finished starting"` and add
     `pub const LEGACY_STOP_BEFORE_START_ANNOTATION: &str = "stopped before the agent finished starting";` (updating
     `STOP_BEFORE_START_ANNOTATION`'s doc comment accordingly).
   - In `crates/gui/farhelm-gui/src/session_list/status.rs` (`EndedGlyph::of`), recognize
     `STOP_ANNOTATION | STOP_BEFORE_START_ANNOTATION | LEGACY_STOP_BEFORE_START_ANNOTATION` so rows persisted by older
     versions or sent by older supervisors still show the Stopped glyph (`R-VJNMX`, `R-ZKTPS`), and update
     `EndedGlyph`'s doc comment.
   - Add `"R-6PA0Z"` to `implements_rules` in `crates/farhelm-proto/CONTRACT.md` so the protocol crate declares the
     shell-wording rule that its stop annotation and Restart refusal strings govern.

5. **`shell-session-refusals-say-agent.md`:** Finish removing `"agent"` misnaming for Bash/Zsh shells (`R-6PA0Z`) across
   the remaining reachable sites:
   - Use one small helper (`"shell"` when `launch.is_shell()`, else `"agent"`) for:
     - **Stop's ended-agent guard refusal (`crates/farhelm-supervisor/src/service/handlers.rs`):** branch on
       `is_shell()` and replace the clunky `"Stop was requested from a display with an ended agent"` clause with
       `"this window still showed it as ended, so nothing was stopped. Check the session and try again"`.
     - **Delete's liveness refusals (`still_alive_for_delete` in `crates/farhelm-supervisor/src/service/core.rs`):**
       branch on `is_shell()` for running-program and unreadable-probe refusals.
   - Use program-neutral `"program"` (no branch needed) for:
     - **Stop's unconfirmed-launch refusal (`UNCONFIRMED_LAUNCH_STOP_REFUSAL` in `handlers.rs`):** replace
       `"The agent may still be starting or running."` with `"The session's program may still be starting or running."`
     - **Kept-failed-create checks** across Stop (`handlers.rs`), Delete (`teardown.rs` around line 560), and Restart
       (`core.rs` around line 14825): `"the failed session's program"`.
     - **Failed-create unwind cleanup messages (`core.rs` around lines 13844, 13865, 13903, 13921, 13925):** replace
       `"the new agent's process tree"` / `"the agent may still be running"` with program-neutral `"program"` (or the
       shell/agent helper).
   - **Restart unavailable reason (`RestartOffer::unavailable_reason` in `crates/farhelm-proto/src/lib.rs`):** Shells
     (`AgentKind::Generic` with `LaunchKind::Agent`) reach `NoConversationReporting` (which currently says
     `"Farhelm has no conversation reporting for its agent"`), and `NoResumeCommand` also says
     `"This agent launch has no stored resume command"`. Carry `is_shell: bool` on `SessionSnapshot` in `core.rs` and
     pass it into `RestartOffer::unavailable_reason`, returning
     `"This shell has no conversation to resume; Replace in the app starts a fresh shell"` for shells on any
     non-`Resume` offer (checked right after `RestartOffer::Resume => return None`, matching `session_list/restart.rs`
     while qualifying `"in the app"` for `R-6DFVM`/`R-RAFEN`).
   - Do **not** change `TeardownError::AgentShutdown` (`handlers.rs`), which only directly integrated agent hosts raise
     and shells can never reach.

6. **`cleanup-failures-speak-in-internals.md`:** Stop surfacing raw systemd-scope jargon
   (`"the process-tree sweep found no survivors, but the named cgroup scope(s) could not be confirmed gone..."`,
   `"not relaunching: ..."`, `"reaping the prior run's leftover descendants before relaunching: ..."`,
   `"killing process tree: ..."`, `"could not enumerate this session's systemd scopes..."`) on Stop, Restart (both
   terminal and directly integrated agents), Delete, and recorded-scope tab close:
   - In `crates/farhelm-supervisor/src/service/sweep.rs`, preserve structured scope-cleanup failure context through
     `reap_process_tree` instead of discarding `Err(NoManager)` with `scopes.reprobe().await.is_ok()` and flattening
     everything to a string, while keeping `OutOfReach` and `ReapError` (Podman cleanup notices) completely intact so
     Delete's foreign-survivor recovery (`R-TMNM3`) and Podman warnings (`R-1E79V`) continue unchanged. Carry:
     - **Three scope causes:** (1) `NoManager` from `reprobe()` (`TimedOut` vs `Unusable` / `NoScopes`), exposed via
       `std::error::Error::source()` so `error.chain().find_map(|c| c.downcast_ref::<NoManager>())` finds it; (2) a
       scope confirmed still loaded after kill (`ScopeFailure { still_loaded: true }`); and (3) a scope query that got
       no answer although an earlier probe was cached as usable (`R-YR8KD`, `ScopeFailure { still_loaded: false }`,
       classified with `scope.rs`'s `classify_probe_failure` — never claiming the scope is `"still loaded"` and never
       advising a 1-minute probe-timeout wait). Combined failures keep every cause, and the typed error's `Display`
       stays accurate and complete for other callers (`sweep_failed_start`, `reap_tab_processes`, `host_restart.rs`).
     - **Whether the process sweep itself was confirmed clean** (always `false` for `scope_only`, which runs no sweep),
       so callers say the program stopped ONLY when that was actually confirmed (`R-A2RY0`, `R-TMNM3`, `R-0GZCQ`) and
       never claim everything stopped while a scope remains unconfirmed.
   - Move and generalize the existing `cleanup_failure` helper from
     `crates/farhelm-supervisor/src/service/core/host_tabs.rs` into `crates/farhelm-supervisor/src/service/sweep.rs`
     rather than creating a duplicate formatter, taking the operation/action so:
     - `"Try again in a minute."` (or `"Try closing the tab again in a minute."`) is used **only** for **Stop, Delete,
       and tab close** after a timed-out `NoManager::TimedOut` probe (`R-EJ80N`).
     - **Restart** (both terminal and direct-agent Restart) and any unanswered scope query under a cached usable probe
       (`still_loaded: false`) say `"Try again."` — never `"in a minute"` (`R-EJ80N`: `"Restart checks again at once"`).
     - ``NoManager::Unusable`` says ``"Once \``systemctl --user status\` works on the host, try [closing the tab]
       again."`
     - `teardown_failure_message`'s `NoScopeManager` arm reuses the same way-out sentence (leaving `no_manager_refusal`
       and `unresolved_retry` alone since they answer different contracts).
   - Format all four callers through that shared formatter:
     - **Stop** (`StopFailure::message` and `handlers.rs` already-exited reap error);
     - **Terminal Restart** (`core.rs` live-stop and exited-leftover reap errors);
     - **Direct-agent Restart** (`crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
       `sweep_before_direct_restart` / line 4464);
     - **Delete** (`handlers.rs::teardown_failure_message` for `TabScopeEnumeration`, `NoScopeManager`, and the new
       typed scope-cleanup error inside `TeardownError::Sweep`; keep every other `TeardownError::Sweep` error's own
       cause, but replace the `"killing process tree: "` prefix with
       `"Farhelm couldn't confirm that everything this session started has ended, so the session was kept: "`, which is
       true for all of them. Reword the three `prepare_teardown` errors (`teardown.rs:522, 546, 559`) to end with
       `"so nothing was deleted"`, since they are raised before anything is changed. Never say that nothing was deleted
       for the container lock/revoke/remove errors (`teardown.rs:727-732`) or for a failed sweep, which can follow
       partial progress (`R-1N89H`));
     - **Tab close** (`crates/farhelm-supervisor/src/service/core/host_tabs.rs`), using
       `error.chain().find_map(|c| c.downcast_ref::<NoManager>())` in `cleanup_failure` AND
       `error.chain().any(|c| c.is::<NoManager>())` when selecting `ErrorKind::Conflict` vs `ErrorKind::Internal`
       (`host_tabs.rs:1557`), preserving `R-W9PAV`'s automatic-retry wording without leaking internal tab IDs.
     - Keep the unit name at the end as detail for Stop, Restart, and Delete (never in tab close).

7. **`reporter-setup-failure-gives-no-cause.md`:**
   - In `crates/farhelm-supervisor/src/pi_extension.rs` (`materialize_asset`), when an existing helper file has
     differing bytes (`!asset.source.starts_with(&existing)`), replace
     `"the existing {} extension does not contain Farhelm's expected bytes"` with
     `"{path} differs from the file this version of Farhelm installs. Remove it, and the next launch will install it again."`
     Never overwrite differing bytes (`R-EAW2W`, `R-YT575`). This fixes both Pi and OMP at launch (Pi has no
     `FileDiffers` notification).
   - Change `HookSkip::ReporterUnavailable` in `crates/farhelm-supervisor/src/service/notifications.rs` to
     `HookSkip::ReporterUnavailable(Option<String>)`:
     - Populate `Some(reason)` from `materialize_asset`'s error in `crates/farhelm-supervisor/src/service/core.rs`, so
       Pi and OMP `HookNotAdded` launch notifications include why Farhelm couldn't write or accept the helper file
       (`R-S25PS`).
     - Pass `None` when `HookSkips::for_launch` turns `HookRefusal::Other(_)` into `ReporterUnavailable` (where the
       command itself was the obstacle, not a file write), keeping the existing non-file-error wording so no false file
       failure is reported (`R-0GZCQ`, `R-Q5QBJ`).
   - Pass `asset_path` from `crates/farhelm-supervisor/src/service/core/vendor/omp.rs` into
     `notify_omp_reporter_mismatch` / `reporter_mismatch_text` for `ReporterMismatch::FileDiffers`, preserving the
     existing split on `captured: bool` (`R-3XDE5`, `R-1DHJ0`, `R-46TP5`):
     - When `captured == true`: name `{path}` and tell the user to remove it, then use **Restart** to resume the last
       conversation Farhelm knew about with tracking restored.
     - When `captured == false`: name `{path}` and tell the user to remove it, then use **Replace with…** to start a new
       conversation with tracking enabled (never suggest Restart, which is unavailable without a saved conversation).

8. **`grok-launch-refusal-hides-missing-program.md`:** In `crates/farhelm-supervisor/src/launch.rs`, extend the existing
   `GrokCheckFailure` enum (instead of introducing a second result type) and have the launch shim return
   `Result<(), GrokCheckFailure>` alongside `check_grok_restart_version`:
   - Reuse `is_grok_build_2`'s version parser to return a structured outcome rather than adding a second version
     grammar:
     - **Valid 2.x.y** -> `Ok(())`.
     - **Spawn `NotFound` / `PermissionDenied`** -> reuse `format_exec_failure` (from `supervisor-launch-errors.md`) so
       missing or unexecutable `grok` is named directly.
     - **Timeout (5 seconds)** -> reuse ``GrokCheckFailure::VersionTimedOut(Duration)``
       (``"Farhelm couldn't check the Grok version because \``grok --version\` didn't finish within 5 seconds. Try
       again."`).
     - **Parsed non-2.x version** (only when the token is clean ASCII `[0-9]+(\.[0-9]+)+`, capped at e.g. 32 bytes, AND
       the first numeric component is **not** `"2"` — never print `"Found Grok 2.1, but Farhelm needs Grok Build 2.x."`
       for 2-part `2.x` output, which falls back to `Unverified`):
       - Say `"Found Grok {version}, but Farhelm needs Grok Build 2.x."`
       - Append ``" To upgrade from 1.x, run \``grok update --channel
         unified\`."``**only** when the first numeric component is``"1"``(never for``3.x``or``0.x`).
       - Keep arbitrary shell output out of sentinels and Restart refusals per the existing comment on
         `GROK_BUILD_REQUIRED`.
     - **Non-zero exit** (on the shim, or on Restart outside the post-marker 126/127 branch): include the exit status
       (`R-BN9KY`, which requires keeping ordinary operational error evidence such as exit status on non-secret
       commands) without quoting what the command printed.
     - **Remaining unparsed / over-cap output:** fall back to `GrokCheckFailure::Unverified` (`GROK_BUILD_REQUIRED`).
   - **Restart exit 126 / 127 (`check_grok_restart_version`):** Treat exit 127 or 126 as a probable missing or
     unexecutable `grok` **only** when the NUL marker was reached (`MarkedEnd::Exited { output: Some(_), .. }`), worded
     as probable (`"may"` — because a `grok` script whose `#!` interpreter is missing also exits 127). An exit 126/127
     **before** the marker (`output: None`) means login-shell startup exited before reaching `grok` and must NOT claim
     `grok` is missing (keep the unverified fallback with the exit status). Record this exact reasoning in a comment
     beside the mapping (`R-R73TB`).

9. **`undeclared-command-called-unsupported-agent.md`:**
   - Add one small exhaustive helper `SessionLaunch::is_undeclared_command(&self) -> bool` in
     `crates/farhelm-proto/src/session_launch.rs` (matching `SessionLaunch` exhaustively: `SessionLaunch::Command(_)`
     with `self.agent_type().is_none()`, `false` for `Agent` and `Legacy` — never using `AgentKind`, because `OpenCode`
     and `Cursor` map to `AgentKind::Generic` just like undeclared commands, `R-RH97X`, `R-A5AER`, `R-48XTJ`).
   - In `crates/gui/farhelm-gui/src/session_list/restart.rs` (`offer_clause`, `RestartOffer::NoConversationReporting`),
     handle `row.info.launch.is_undeclared_command()` right after the shell arm (and before the generic
     unsupported-agent arm) with:
     `"this command was started without an agent type, so Farhelm didn't track a conversation. To run it with one, use Replace with… and choose an agent type"`
     (honoring `R-Z3TQ4` — never inspecting the command text to guess an agent — and fulfilling `R-46TP5`, while a
     command declared as OpenCode keeps `"Farhelm can't resume conversations for this agent, so Replace starts over"`).
   - In `crates/farhelm-proto/src/lib.rs` (`RestartOffer::unavailable_reason`, `NoConversationReporting`) and
     `crates/farhelm-supervisor/src/service/core.rs` (`SessionSnapshot`): carry `undeclared_command: bool` alongside
     `is_shell: bool` on `SessionSnapshot` (populated from `SessionLaunch::is_undeclared_command()` / `is_shell()`) and
     pass both into `RestartOffer::unavailable_reason`, returning
     `"Restart needs this session's own conversation, and this command was started without an agent type, so Farhelm didn't track one. To run it with one, use Replace with… in the app and choose an agent type; Replace starts the session over"`
     (`R-RAFEN`, `R-46TP5`), while commands declared as OpenCode keep the unsupported-agent wording.
   - In `crates/gui/farhelm-gui/src/launcher/view.rs` (Command tab's `Agent type` row), show a brief visible helper line
     under the control while `None` is selected:
     `"With no agent type, Farhelm won't track or resume conversations for this command."` (never promising that
     choosing an agent type alone enables Resume, since OpenCode has no tracking and declared commands also need a
     resume command per `R-G0SAA`, `R-A5AER`, `R-2XND9`, `R-ZMSBZ`), and shorten the `None` option's hover help
     (`launcher/view.rs:3381`) so the exact same sentence is not shown twice.

### Acceptance criteria

1. All nine findings above are implemented and covered by unit, GUI, and targeted e2e tests — updating tests that pinned
   old wording (including `crates/farhelm/tests/e2e/host_restarts.rs:926`) and adding regression tests for:
   - **PR 1:** vanished checkout folder, vanished checkout root, and empty-mount-point checkout on Restart (all saying
     `"Clone in the app"` and `"If you moved it, move it back"`), plus a retried create with a vanished root/incomplete
     preparation confirming it neither mentions Restart nor claims a `Planned` folder `"no longer exists"`; checkout
     preview/root refusals including path and settings advice (with the 4096-byte and `checkout_path_too_long` refusals
     not echoing the path, the non-UTF-8 refusal naming the configured folder and showing the resolved path with
     undecodable bytes replaced for display only — with byte length checked before UTF-8 validity — and `~` expansion
     with no `HOME` plus `metadata(&canonical)` errors using `"checkout folder"` and `CHANGE_THE_FOLDER`), a supervisor
     preview test asserting the literal phrase `"a directory with that checkout name already exists"` stays inside the
     new occupied refusal (with a docstring explaining why), and a preview test asserting only a taken name returns
     `ErrorKind::Conflict` while a failed directory listing does not; `CheckoutDisposition::Archive` vs `Discard`
     move-failure notices (with `Discard` noting removal when the sandbox or container is deleted),
     `OverlappingCheckout` and `DifferentObject`/replaced-folder notices (giving no blind `"delete it yourself"`
     advice), a checkout recorded and observed without a creation time (`CreationTimeUnconfirmed`) and an
     `ArchivePending` interrupted move whose source or root was replaced (neither giving blind delete advice, and the
     interrupted move still naming the journaled destination), a missing checkout folder on Delete (`verified_root`
     `NotFound`, saying it is not there now and never that it stays where it is), an empty mount point on Delete (root
     present but different, nothing at the checkout path), saying the checkout is not there now and never that a folder
     was left alone, a refused rename and an identity mismatch asserting neither notice contains `"archive"`,
     `late_released` under both `Archive` and `Discard`, and plain-English reasons.
   - **PR 2:** program-neutral startup failures and `LEGACY_STOP_BEFORE_START_ANNOTATION` recognition in
     `EndedGlyph::of`; shell-specific Stop, Delete, and Restart refusals (including a Bash case on the
     unconfirmed-launch Stop test in `handlers.rs` asserting the message does not contain `"agent"`, a test running
     every `RestartOffer` through `unavailable_reason` for a Bash launch asserting none contains `"agent"`, and tests
     for kept-failed-create and failed-create unwind sites); `NoManager::TimedOut` on Stop/Delete/tab close (says 1
     minute) vs terminal and direct-agent Restart (says try again, NOT 1 minute), `NoManager::Unusable`, cached-usable
     manager timing out or failing `exists()` (`still_loaded: false` — never says `"still loaded"`, never says 1
     minute), still-loaded scope (`still_loaded: true`), pre-teardown unreadable-child `TeardownError::Sweep` (says
     nothing was deleted, not that something stopped), a container removal failure (says the session was kept, never
     that nothing was deleted), and recorded-scope tab close with wrapped `NoManager` (testing both message and
     `ErrorKind::Conflict`).
   - **PR 3:** Pi and OMP differing helper file at launch (naming path and removal remedy without overwriting),
     `HookSkip::ReporterUnavailable(None)` for `HookRefusal::Other` (no false file-write claim), OMP `FileDiffers` with
     `captured = true` (offers Restart) and `captured = false` (offers Replace with…, never Restart); Grok shim and
     Restart version checks for missing/unexecutable program, timeout, version `1.x` (includes upgrade command), version
     `3.x` (no 1.x upgrade command), version `2.1` (falls back to `Unverified`), oversized numeric token (>32 bytes),
     non-zero exit (includes exit status without shell output), and Restart exit 127 **before** vs **after** the NUL
     marker; undeclared-command Restart help in both GUI and `RestartOffer::unavailable_reason` contrasted with a
     command declared as OpenCode (which must NOT say `"started without an agent type"`), plus Command tab visible
     `Agent type: None` note.
2. Every routine spec edit and manifest update listed under `## Spec compliance` → `### Must change` lands in the PR
   whose code changes that behavior, and `python3 -B scripts/spec-for check` passes with 0 errors (and no new warnings
   on touched files).
3. Each PR removes the `efforts/user-experience-tweaks/<finding>.md` files it resolves and removes their bullets (and
   updates section counts, if present) in `efforts/user-experience-tweaks/INDEX.md`:
   - PR 1: `missing-checkout-restart-error-unnamed.md`, `checkout-refusals-omit-path-and-setting.md`,
     `not-archived-notice-avoids-word-trash.md`; also remove
     `review_feedback_queue/removed-checkout-root-said-to-stay.md` and its `review_feedback_queue/INDEX.md` line
     (`review_feedback_queue/AGENTS.md`, "Lifecycle").
   - PR 2: `shell-startup-errors-mention-agent.md`, `shell-session-refusals-say-agent.md`,
     `cleanup-failures-speak-in-internals.md`
   - PR 3: `reporter-setup-failure-gives-no-cause.md`, `grok-launch-refusal-hides-missing-program.md`,
     `undeclared-command-called-unsupported-agent.md`
4. The final code PR (PR 3) removes this plan's entry from `TODO.md` (`python3 -B scripts/todo-picker.py check` passes).
5. **Effort brief boundary:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched for
   plan review — do **not** edit its `Status:`, direction, existing decisions, `## Review of ...`, or add new TODOs.
   Reassess the effort in the delivery report per `plans/.agents/executing.md`, "Executing one plan", step 11.
6. **Docs boundary:** Never edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
   `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Leave an optional factual
   pointer note in `website/docs-notes.d/` only for non-obvious gotchas a docs refresh could miss from the diff and
   `CONTRACT/`.
7. **GUI goldens:** If adding the visible `Agent type: None` helper note in `launcher/view.rs` changes any rendered
   golden scene, inspect the diff and update `crates/gui/farhelm-gui/tests/goldens.txt` via
   `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` in PR 3 (`plans/AGENTS.md`, "Trivial
   fixes go in the work, not the report").

## Decisions already made

Settled during triage and planning:

- **Scope exclusions:**
  - `replace-refusal-uses-unexplained-terms.md` is already fixed on `main` (`drain_before_bulk_replace` in
    `crates/farhelm-supervisor/src/service/report_files.rs`) and is not part of this plan.
  - `killed-agent-says-code-unknown.md` is excluded because it requires a supervisor SQLite schema migration and
    protocol changes to `SessionStatus::Exited` plus unsettled product decisions (stop-code omission and `SIGKILL`
    wording).
- **No automatic overwrite of differing Pi/OMP helper files:** Preserve `R-EAW2W` and `R-YT575`; both
  `materialize_asset` (at launch for Pi and OMP) and OMP's `FileDiffers` notice name the file and instruct the user to
  remove it so Farhelm can reinstall it on the next launch.
- **No command-line sniffing for undeclared commands:** Preserve `R-Z3TQ4`; never inspect the command string to guess an
  agent name.
- **Mixed-version compatibility:** Keep `LEGACY_STOP_BEFORE_START_ANNOTATION` recognized in `EndedGlyph::of` (`R-VJNMX`,
  `R-ZKTPS`) and keep the exact `"a directory with that checkout name already exists"` substring inside the occupied
  checkout refusal so both older and newer apps interoperate with zero protocol bump (`R-AF6SM`, `R-BHMV9`, `R-0776A`,
  `R-JS9B1`).
- **Execution mode:** Explicit `no-workhorse` mode.
- **Per-PR review gate:** Option 4 — single fresh-context agent with the general charter on `gpt-6.3-astra` at `medium`
  reasoning effort (no skill).

## Implementation outline and requirement sources

### Requirement sources

- **User request & triage findings:** The nine kept findings under `efforts/user-experience-tweaks/` listed in
  `## Goal and acceptance criteria`, plus the settled decisions above.
- **Binding repository constraints:**
  - `AGENTS.md`, "Code rules" (`R-48XTJ`: exhaustive per-harness dispatch only; never branch on individual harnesses in
    shared code), "Conventional Commits", "Changelog fragments", and "Tests and validation".
  - `INTERNALS.md` (`R-48XTJ`, `R-R73TB`, `R-STXSN`, `R-ZM4W8`, `R-7NVTN`, `R-3BX7G`, `R-QMPWJ`), `CONTRACT/global.md`
    (`R-0GZCQ`, `R-039HR`, `R-BN9KY`), `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/durability-and-upgrades.md`
    (`R-0776A`, `R-JS9B1`, `R-5V0X2`).
  - Product parts: `CONTRACT/process-cleanup.md` (`R-2S528`, `R-A2RY0`, `R-TMNM3`), `CONTRACT/session-creation.md`
    (`R-6PA0Z`, `R-Z3TQ4`, `R-RH97X`, `R-A5AER`, `R-2XND9`, `R-G0SAA`, `R-0WZW2`, `R-6F1W6`),
    `CONTRACT/session-status-row.md` (`R-ZKTPS`, `R-FPF2W`, `R-Q77HK`), `CONTRACT/session-view.md` (`R-46TP5`,
    `R-1DHJ0`), `CONTRACT/sessions-lifecycle.md` (`R-PHXYW`), `CONTRACT/sessions-restart.md` (`R-3XDE5`, `R-1B2H0`,
    `R-S249S`), `CONTRACT/sessions-delete.md` (`R-0H21T`, `R-74JV4`, `R-1N89H`, `R-BBMQG`), `CONTRACT/terminal-tabs.md`
    (`R-W9PAV`), `CONTRACT/checkouts.md` (`R-9MZ90`, `R-B9MTB`, `R-K7H20`, `R-3AJV4`, `R-M7QSN`, `R-YVWZJ`, `R-469DZ`,
    `R-QE606`, `R-RAZTM`, `R-06X43`, `R-TA5D5`), `CONTRACT/checkouts-trash.md` (`R-SGBA8`, `R-QTFBG`, `R-WW17C`),
    `CONTRACT/environments-sandbox-sessions.md` (`R-21Z2X`, `R-CGF1W`), `CONTRACT/environments-containers.md`
    (`R-313KE`), `CONTRACT/notifications-notices.md` (`R-MN1BR`, `R-S25PS`, `R-EZETZ`, `R-92FCZ`),
    `CONTRACT/harness-grok.md` (`R-1HHAJ`), `CONTRACT/harness-omp.md` (`R-KX083`, `R-NE68J`),
    `CONTRACT/harness-opencode.md` (`R-ZMSBZ`), `CONTRACT/harness-shells.md`, `CONTRACT/agent-cli-core.md` (`R-RAFEN`),
    `CONTRACT/agent-cli-launch.md` (`R-MA7AJ`, `R-MENHR`, `R-PM10G`, `R-WYPWZ`, `R-2G3Q7`),
    `CONTRACT/agent-cli-environments.md` (`R-YJGVF`).
  - Module contracts/internals: `crates/farhelm-proto/CONTRACT.md` (`R-AF6SM`, `R-BHMV9`, `R-62WE3`, `R-GHG95`),
    `crates/farhelm-supervisor/src/launch/CONTRACT.md` (`R-HWJTJ`, `R-7W50T`, `R-V9P78`, `R-VJNMX`, `R-XQKAZ`,
    `R-VX57K`, `R-R3VHH`, `R-FRD6K`), `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` (`R-WYDPA`, `R-JT6BN`,
    `R-WW20Z`), `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (`R-8J5JV`, `R-F9K19`),
    `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (`R-7KBNE`),
    `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` (`R-P4JPM`),
    `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-EJ80N`, `R-R9KTJ`, `R-JGQCF`, `R-S3E58`),
    `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md` (`R-YR8KD`, `R-6NT3B`, `R-QTPAC`),
    `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-QCJ51`),
    `crates/farhelm-supervisor/src/service/status/INTERNALS.md` (`R-Q5QBJ`, `R-KK4K6`),
    `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` (`R-YT575`, `R-TA0BV`),
    `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` (`R-EAW2W`), `crates/SHARED/agent-relay.md` (`R-6DFVM`).
  - `plans/AGENTS.md`, `plans/.agents/executing.md`, `review_feedback_queue/AGENTS.md`, `.agents/test-authoring.md`,
    `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/user-facing-text-review.md`.
- **Planner-proposed implementation choices (with rationale):**
  - **Check missing checkout path at Restart's call site, not inside `recover_checkout_destination`:** Putting the
    `symlink_metadata` `NotFound` check and Restart's `PreparationState::Ready` wording in Restart's
    `origin_working_copy` block (`core.rs`) covers missing checkout folder, missing checkout root, and an unplugged
    external drive leaving an empty mount point in one check, leaves `recover_checkout_destination` accurate for retried
    creates, and needs no edits to `working_copies.rs`.
  - **Shared `CHANGE_THE_FOLDER` constant in `core.rs` + preserved `OCCUPIED` substring:** Lift `CHANGE_THE_FOLDER` to
    module scope so all checkout-root refusals share one exact settings pointer. Keeping
    `"a directory with that checkout name already exists"` inside the new occupied refusal preserves two-way mixed-build
    compatibility without editing `launcher/view/checkout.rs` or bumping the protocol.
  - **Extend `cleanup_failure` in `sweep.rs` instead of duplicating it:** Moving `cleanup_failure` from `host_tabs.rs`
    into `sweep.rs` beside the new structured scope-cleanup error (carrying `NoManager` via `source()`, whether the
    process sweep came back clean, and still-loaded vs unanswered-query causes) gives Stop, terminal Restart,
    direct-agent Restart, Delete, and tab close one formatter parameterized by operation while keeping `OutOfReach`,
    `ReapError`, and the causes of non-scope `TeardownError::Sweep` errors untouched.
  - **Extend `GrokCheckFailure` for both shim and Restart:** Having the shim return `Result<(), GrokCheckFailure>` and
    reusing `is_grok_build_2`'s parser avoids a duplicate error type and grammar, while reusing `format_exec_failure`
    from `supervisor-launch-errors.md`.
  - **Identify shells and undeclared commands from `SessionLaunch`, never `AgentKind`:** `SessionLaunch::is_shell()` and
    exhaustive `SessionLaunch::is_undeclared_command()` (`Command` with `agent_type().is_none()`) avoid misclassifying
    commands declared as OpenCode or Cursor (which share `AgentKind::Generic`), and passing both booleans from
    `SessionSnapshot` into `RestartOffer::unavailable_reason` keeps app tooltips and `farhelm agent restart` refusals
    consistent with zero wire changes (`R-48XTJ`).

### PR slicing (3 bite-sized draft PRs in one linear stack)

1. **`plan/supervisor-session-and-checkout-copy/01-checkout-and-trash-notices`** —
   `fix: clarify checkout refusals, vanished-folder restarts, and unarchived notices`
   - Covers `missing-checkout-restart-error-unnamed.md`, `checkout-refusals-omit-path-and-setting.md`, and
     `not-archived-notice-avoids-word-trash.md`.
   - Edits: `crates/farhelm-supervisor/src/service/core.rs`, `crates/farhelm-supervisor/src/service/teardown.rs`,
     `CONTRACT/sessions-delete.md` (`R-74JV4`), `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (manifest
     `implements_rules += "R-TA5D5"`), `crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs` (docstring on
     line 183 only: replace the quotation of `R-74JV4`'s old opening sentence with
     `"R-74JV4: a Delete that leaves a checkout unarchived is never silent and shows a notice."`), affected unit/GUI/e2e
     tests (including `crates/farhelm/tests/e2e/github_checkouts.rs`,
     `crates/gui/farhelm-gui/src/launcher/checkout_tests.rs`, `crates/gui/farhelm-gui/src/templates/dispatch_tests.rs`,
     `crates/farhelm-supervisor/src/service/teardown.rs`, `crates/farhelm-supervisor/src/service/core.rs`), changelog
     fragment under `releasing/changelog.d/`, removes those three finding files and their
     `efforts/user-experience-tweaks/INDEX.md` entries, and removes
     `review_feedback_queue/removed-checkout-root-said-to-stay.md` and its `review_feedback_queue/INDEX.md` line.
2. **`plan/supervisor-session-and-checkout-copy/02-shell-wording-and-cleanup-errors`** —
   `fix: use shell-neutral wording and plain cleanup diagnostics`
   - Covers `shell-startup-errors-mention-agent.md`, `shell-session-refusals-say-agent.md`, and
     `cleanup-failures-speak-in-internals.md`.
   - Edits: `crates/farhelm-supervisor/src/service/launch_artifacts.rs`, `crates/farhelm-proto/src/lib.rs`,
     `crates/gui/farhelm-gui/src/session_list/status.rs`, `crates/farhelm-supervisor/src/service/handlers.rs`,
     `crates/farhelm-supervisor/src/service/core.rs`, `crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
     `crates/farhelm-supervisor/src/service/sweep.rs`, `crates/farhelm-supervisor/src/scope.rs` (expose
     `classify_probe_failure` within the crate), `crates/farhelm-supervisor/src/service/core/host_tabs.rs`,
     `crates/farhelm-supervisor/src/service/teardown.rs`, `CONTRACT/session-status-row.md` (`R-ZKTPS`, including
     `enforced_by`), `crates/farhelm-supervisor/src/launch/CONTRACT.md` (`R-V9P78`), `crates/farhelm-proto/CONTRACT.md`
     (manifest `implements_rules += "R-6PA0Z"`), affected tests (including
     `crates/farhelm-supervisor/src/service/sweep.rs`, `crates/farhelm-supervisor/src/service/teardown.rs`,
     `crates/farhelm-supervisor/src/service/core.rs`, `crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
     `crates/farhelm-supervisor/src/service/core/host_tabs.rs`,
     `crates/farhelm-supervisor/src/service/launch_artifacts.rs`, `crates/farhelm-proto/src/lib.rs`,
     `crates/gui/farhelm-gui/src/session_list/status.rs`, `crates/gui/farhelm-gui/src/session_list/compact_tests.rs`,
     `crates/farhelm/tests/e2e/session_lifecycle.rs`, `crates/farhelm/tests/e2e/host_restarts.rs`), changelog fragment
     under `releasing/changelog.d/`, and removes those three finding files and their
     `efforts/user-experience-tweaks/INDEX.md` entries.
3. **`plan/supervisor-session-and-checkout-copy/03-reporter-grok-and-command-copy`** —
   `fix: surface reporter causes, Grok check failures, and undeclared-command help`
   - Covers `reporter-setup-failure-gives-no-cause.md`, `grok-launch-refusal-hides-missing-program.md`, and
     `undeclared-command-called-unsupported-agent.md`.
   - Edits: `crates/farhelm-supervisor/src/pi_extension.rs`, `crates/farhelm-supervisor/src/service/core.rs`,
     `crates/farhelm-supervisor/src/service/core/vendor/omp.rs`,
     `crates/farhelm-supervisor/src/service/notifications.rs`, `crates/farhelm-supervisor/src/launch.rs`,
     `crates/farhelm-proto/src/session_launch.rs`, `crates/farhelm-proto/src/lib.rs`,
     `crates/gui/farhelm-gui/src/session_list/restart.rs`, `crates/gui/farhelm-gui/src/launcher/view.rs`,
     `CONTRACT/harness-omp.md` (`R-KX083`, including `enforced_by`), affected tests (including
     `crates/farhelm-supervisor/src/pi_extension.rs`, `crates/farhelm-supervisor/src/service/notifications.rs`,
     `crates/farhelm-supervisor/src/service/core.rs`, `crates/farhelm-supervisor/src/launch.rs`,
     `crates/farhelm-proto/src/lib.rs`, `crates/gui/farhelm-gui/src/session_list/restart.rs`,
     `crates/gui/farhelm-gui/src/launcher/`, plus GUI goldens if the Command tab helper note changes a rendered scene),
     changelog fragment under `releasing/changelog.d/`, removes those three finding files and their
     `efforts/user-experience-tweaks/INDEX.md` entries, and removes this plan's `TODO.md` entry.

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md` (`## Finishing work` and
applicable entries), and `.agents/test-authoring.md` (using boats or the SSH test worker when the slot's settings assign
them per `plans/.agents/executing.md`, "Executing one plan", step 8):

- Run targeted runtime tests via `python3 scripts/record-test-run.py`:
  - PR 1: `farhelm-supervisor` checkout/teardown/core restart and create-retry tests, `farhelm-gui`
    `launcher::checkout_tests` and `templates::dispatch_tests`, and targeted `farhelm` e2e `github_checkouts` tests.
  - PR 2: `farhelm-supervisor` `launch_artifacts`, `sweep`, `teardown`, `host_tabs`, `handlers`/`core`/`direct_agents`
    stop/restart/delete tests, `farhelm-proto` restart-offer tests, `farhelm-gui` `session_list::` status/row/compact
    tests, and targeted `farhelm` e2e `session_lifecycle` and `host_restarts` tests.
  - PR 3: `farhelm-supervisor` `pi_extension`, `notifications`, `core` (hook skip / OMP mismatch), and `launch` Grok
    version tests, `farhelm-proto` launch and restart-offer tests, `farhelm-gui` `session_list::restart` and
    `launcher::` tests, plus `scripts/check-gui-goldens.py` (updating and publishing goldens if rendered scenes
    changed).
- Structural checks: `cargo clippy` on touched crates with `--all-targets -- -D warnings`, `cargo fmt --check`,
  `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`),
  `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on touched Markdown files.

## Scope reassessment

Before implementing any substantial departure from the outline above — or if the same component needs repeated
corrective reviews — run a fresh-context review at your own model and effort with this charter verbatim:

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

Supply the original findings, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A new parser, registry, recovery protocol,
compatibility layer, or a new mechanism overlapping an existing one signals such a departure. A close
reuse-versus-duplication call that stays within agreed scope is a routine fork: decide it after reassessment and log it
as `DECISION`. Apply `## Unattended fallback` for anything outside agreed scope. Keep any same-model sub-agents to
bounded units within the outline; unapproved new mechanisms are outside their task and must be reported back honestly
rather than invented to satisfy completion.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill on the base set up in `plans/.agents/executing.md`,
  "Executing one plan", step 6 (`main@origin`, or this plan's own open `plan/supervisor-session-and-checkout-copy/*` PRs
  when resuming — never another plan's PRs). Stay on that step-6 base without rebasing onto `main@origin` mid-run or
  before delivery.
- Name bookmarks `plan/supervisor-session-and-checkout-copy/01-checkout-and-trash-notices`,
  `plan/supervisor-session-and-checkout-copy/02-shell-wording-and-cleanup-errors`, and
  `plan/supervisor-session-and-checkout-copy/03-reporter-grok-and-command-copy`.
- Keep every PR as a draft; never mark one ready and never merge.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm your
  claim id via `queue status`, push `plan/supervisor-session-and-checkout-copy` and `executor` records first, push the
  bookmark, then log pushed commits).
- Restructure a PR in place rather than stacking a fixup PR on top (including across resumed runs).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing each PR in the stack, run an independent review using **Option 4 — a single fresh-context agent with
the general charter below on `gpt-6.3-astra` at `medium` reasoning effort, no skill** (explicit demand — do not
substitute another model or effort). Launch natively when `gpt-6.3-astra` at `medium` reasoning effort is available as a
native sub-agent, or through `$scode-harness-shellout` otherwise.

Supply the reviewer with:

- The full charter below,
- The executing checkout's root (resolved at run time),
- The commit range or bookmark for the PR under review,
- The full text of `.agents/test-authoring.md` verbatim (`AGENTS.md`, "Tests and validation") whenever tests or test
  fixtures changed, and
- A private findings file path in your scratch directory.

**Review charter:** Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong
behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
goal, and whether a simpler shape would), and idiomatic code for the languages involved. Report findings to the named
file, most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no
VCS state.

Address every finding before moving on to the next PR. Do **not** run a per-PR spec-compliance review or per-PR
user-facing text review at step 8 (`plans/.agents/executing.md`, "Executing one plan", step 8). Instead, at step 11
after all PRs are ready, run:

1. One whole-stack spec-compliance review over `<stack-base>..<stack-tip>` (`.agents/spec-compliance-review.md`, sharded
   if `scripts/spec-for --diff` splits shards), and
2. One holistic user-facing text review over `<stack-base>..<stack-tip>` on `gemini-4-neon` at `high` effort via
   Antigravity (`.agents/user-facing-text-review.md`), because this stack modifies user-visible in-app wording.

## Decision logging

Record consequential design and implementation decisions in `log.md` as they happen with a scannable `DECISION` label
and the alternatives considered.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Drop unnecessary planner-invented details when requested behavior and repository constraints
still hold. Fold small, obvious, unambiguous cleanups into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the
work, not the report").

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question tool, no approval prompt, and no optional offers. Every fork is
either decided within scope and logged as `DECISION`, or blocked per `plans/.agents/executing.md`, "Executing one plan",
step 10 (push consistent work, write a self-contained Blocked question per `plans/.agents/maintainer-writing.md`,
"Writing for the maintainer", cold-read it with a sub-agent, push records, run `queue block`, and close without
notifying). Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Things the maintainer
should know and genuine follow-ups go into the delivery report as statements.

## Done criterion

The goal is achieved when all three draft PRs exist on GitHub in a linear stack, each has passed its validation checks
and `gpt-6.3-astra` `medium` review gate, all nine finding files and their `efforts/user-experience-tweaks/INDEX.md`
entries are removed, `review_feedback_queue/removed-checkout-root-said-to-stay.md` and its
`review_feedback_queue/INDEX.md` line are removed in PR 1, this plan's `TODO.md` entry is removed in PR 3, and the
latest `## Decisions` entry (if any) is satisfied. Running the step 11 whole-stack spec-compliance review and
user-facing text review, writing and cold-reading the delivery report (including effort reassessment), delivering, and
closing are the executor's closing steps per `plans/.agents/executing.md`, "Executing one plan", steps 11–12.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```sh
python3 -B scripts/spec-for \
  crates/farhelm-supervisor/src/service/core.rs \
  crates/farhelm-supervisor/src/service/core/direct_agents.rs \
  crates/farhelm-supervisor/src/service/handlers.rs \
  crates/farhelm-supervisor/src/service/sweep.rs \
  crates/farhelm-supervisor/src/service/core/host_tabs.rs \
  crates/farhelm-supervisor/src/service/teardown.rs \
  crates/farhelm-supervisor/src/service/launch_artifacts.rs \
  crates/farhelm-supervisor/src/service/notifications.rs \
  crates/farhelm-supervisor/src/service/core/vendor/omp.rs \
  crates/farhelm-supervisor/src/pi_extension.rs \
  crates/farhelm-supervisor/src/launch.rs \
  crates/farhelm-proto/src/session_launch.rs \
  crates/farhelm-proto/src/lib.rs \
  crates/gui/farhelm-gui/src/session_list/status.rs \
  crates/gui/farhelm-gui/src/session_list/restart.rs \
  crates/gui/farhelm-gui/src/launcher/view.rs
```

Affected product parts (each routed separately via `python3 -B scripts/spec-for --part <part>`): `session-creation`,
`session-status-row`, `sessions-lifecycle`, `sessions-restart`, `sessions-delete`, `session-view`, `process-cleanup`,
`terminal-tabs`, `checkouts`, `checkouts-trash`, `notifications-notices`, `harness-grok`, `harness-omp`, `harness-pi`,
`harness-shells`, `launcher-composer`, `agent-cli-launch`.

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-039HR`, `R-BN9KY`: Every failed operation surfaces a concrete, true, actionable
  error (true for every caller that can show it, including the exit status of a failed `grok --version` per `R-BN9KY`);
  non-UTF-8 paths are refused by name and never silently converted; host text stays bounded and escaped.
- `CONTRACT/security.md` `R-07RYQ` and `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-7KPFS`, `R-BHA03`,
  `R-ZXHK1`: All host-supplied paths, checkout refusals, and supervisor notices rendered in the GUI go through
  `HostText` / `HostSentence` escaping, and changed GUI scenes update their goldens.
- `INTERNALS.md` `R-48XTJ`, `R-R73TB`, `R-STXSN`, `R-7NVTN`, `R-ZM4W8`, `R-3BX7G`, `R-QMPWJ`: Exhaustive dispatch only
  (no `kind ==` or wildcard harness arms in shared code; undeclared-command detection uses `SessionLaunch`, never
  `AgentKind`); case-by-case reasoning recorded in a comment where exit codes 126/127 are interpreted after the NUL
  marker in Grok's Restart version check; no new or widened inter-process locks or startup sweeps; persisted database
  schemas stay unchanged.
- `CONTRACT/durability-and-upgrades.md` `R-0776A`, `R-JS9B1`, `R-5V0X2`, `crates/farhelm-proto/CONTRACT.md` `R-AF6SM`,
  `R-BHMV9`, `R-62WE3`, `R-GHG95`, and `crates/farhelm-proto/src/launch/CONTRACT.md` `R-89FMC`, `R-Q543M`: Same-protocol
  builds interoperate in both directions with no wire schema changes or cross-protocol shims (the occupied checkout
  refusal preserves the exact `"a directory with that checkout name already exists"` phrase shipped apps match, and
  `EndedGlyph::of` continues recognizing `LEGACY_STOP_BEFORE_START_ANNOTATION`), and launch kind is read from the stored
  `SessionLaunch`. Co-change note: changing `STOP_BEFORE_START_ANNOTATION` and adding
  `LEGACY_STOP_BEFORE_START_ANNOTATION` in `crates/farhelm-proto/src/lib.rs` changes no wire contract of
  `crates/farhelm-proto/CONTRACT.md` because the annotation is free text governed by `R-VJNMX` and `R-ZKTPS`.
- `CONTRACT/process-cleanup.md` `R-2S528`, `R-A2RY0`, `R-TMNM3`: Vanished working directories (including vanished
  managed checkouts and vanished checkout roots) fail Restart naming the directory; unconfirmed cleanup fails visibly
  and never claims everything stopped when a scope was unconfirmed; confirmed cleanup still requires every active
  mechanism (including `OutOfReach` recovery, recorded scopes, and Podman warnings `R-WJ1HG`, `R-1E79V`).
- `CONTRACT/session-creation.md` `R-6PA0Z`, `R-Z3TQ4`, `R-RH97X`, `R-A5AER`, `R-2XND9`, `R-G0SAA`, `R-0WZW2`, `R-6F1W6`
  and `CONTRACT/harness-opencode.md` `R-ZMSBZ`: Wording applying to Bash or Zsh never calls a shell an agent; Farhelm
  never inspects a command line to infer which agent it runs; declarations alone decide agent type and Resume (OpenCode
  stays untracked, and declared commands still require a resume command to restart); checkout refusals avoid the
  `"working directory ..."` prefix.
- `CONTRACT/session-view.md` `R-46TP5`, `R-1DHJ0`, `R-C34JG`, `CONTRACT/sessions-restart.md` `R-3XDE5`, `R-S249S`,
  `R-1B2H0`, `CONTRACT/agent-cli-core.md` `R-RAFEN`, `CONTRACT/agent-cli-launch.md` `R-MA7AJ`, `R-MENHR`, `R-PM10G`,
  `R-WYPWZ`, `R-2G3Q7`, `CONTRACT/agent-cli-environments.md` `R-YJGVF`, and `crates/SHARED/agent-relay.md` `R-6DFVM`:
  Restart tooltips and refusals give the same specific, true reason across the app and supervisor (never offering
  Restart when no conversation was captured, and distinguishing undeclared commands from commands declared as OpenCode);
  refusals agents can read qualify app-only actions (`Clone in the app`, `Replace with… in the app`); preview refusals
  return `ErrorKind::Conflict` exclusively for taken checkout names.
- `CONTRACT/checkouts.md` `R-9MZ90`, `R-B9MTB`, `R-K7H20`, `R-3AJV4`, `R-M7QSN`, `R-YVWZJ`, `R-469DZ`, `R-QE606`,
  `R-RAZTM`, `R-06X43`, `R-TA5D5`, `CONTRACT/checkouts-trash.md` `R-SGBA8`, `R-QTFBG`, `R-WW17C`,
  `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` `R-WYDPA`, `R-JT6BN`, `R-WW20Z`, `CONTRACT/sessions-delete.md`
  `R-0H21T`, `R-1N89H`, `R-BBMQG`, `CONTRACT/environments-sandbox-sessions.md` `R-21Z2X`, `R-CGF1W`, `R-0KDNY`,
  `R-NZZMZ`, and `CONTRACT/environments-containers.md` `R-313KE`: Incomplete or failed checkout preparations refuse
  automatic repetition, unresolved plans still name the preserved path (`R-TA5D5`, `R-WYDPA`), and create retries keep
  their non-Restart meaning; reserved/nested/overlong checkout roots stay refused; Launch never auto-submits or changes
  a user-typed/fixed directory (`R-3AJV4`) while default and template base names continue advancing via the `OCCUPIED`
  match (`R-M7QSN`, `R-YVWZJ`); archiving/discard failures never block Delete, call the archive `"the trash"`, keep
  refused renames in place with a notice (`R-JT6BN`), treat checkouts without a creation time as unconfirmed (`R-WW17C`,
  `R-WW20Z`), distinguish disposable environments whose last-session Delete destroys remaining files (keeping
  `CheckoutDisposition::Abandon` silent on whole-sandbox destruction per `R-0KDNY`, and discarding unshared checkouts
  permanently on non-last Deletes per `R-NZZMZ`), and never give blind delete advice for replaced, unverified,
  reappeared, or overlapping folders (`R-QTFBG`, `R-WW17C`, `R-469DZ`).
- `CONTRACT/terminal-tabs.md` `R-W9PAV`, `CONTRACT/sessions-lifecycle.md` `R-PHXYW`, `R-Y0HXW`,
  `CONTRACT/process-cleanup.md` `R-CEY1Z`, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` `R-EJ80N`,
  `R-R9KTJ`, `R-JGQCF`, `R-S3E58`, `R-1P2ZG`, `R-2ABHP`, `R-BDF96`, and
  `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md` `R-YR8KD`: Tab close keeps its plain error wording,
  automatic-retry distinction, consistent `ErrorKind`, and no leaked internal tab IDs; the 1-minute retry advice applies
  only to Stop, Delete, and tab close after a timed-out probe — never to Restart (which checks again at once) and never
  to an unanswered scope query under a cached usable verdict (`R-YR8KD`), and retry advice appears only where pending
  cleanup may finish (`R-1P2ZG`); the Linux `systemctl --user status` way-out stays accurate (`R-CEY1Z`); Stop still
  refuses an unconfirmed launch with no main terminal while naming Delete and Restart (`R-Y0HXW`, `R-2ABHP`); a final
  environment Delete reports a later teardown failure as its notice so reworded failures must read accurately there too
  (`R-BDF96`); and Stop guards and tab-close notices stay intact.
- `CONTRACT/notifications-notices.md` `R-MN1BR`, `R-S25PS`, `R-EZETZ`, `R-92FCZ`,
  `crates/farhelm-supervisor/src/service/status/INTERNALS.md` `R-Q5QBJ`,
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-YT575`, and
  `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` `R-EAW2W`: Notifications state what happened and what the user
  can do (or lose) without pointing at a log; differing Pi/OMP helper files are still refused and never overwritten
  automatically.
- `crates/farhelm-supervisor/src/launch/CONTRACT.md` `R-HWJTJ`, `R-7W50T`, `R-VJNMX`, `R-XQKAZ`, `R-VX57K`, `R-R3VHH`,
  `R-FRD6K` and `CONTRACT/session-status-row.md` `R-20VZQ`, `R-FPF2W`, `R-Q77HK`: Launch error classification stays
  sentinel-based (with `R-7W50T` waypoint inference); stop annotation remains free text on the wire with older clients
  and stored rows handled cleanly, and pending stops and ended rows keep their status semantics; Grok version checks
  stay bounded and never probe wrapped or command launches.
- `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md` `R-6NT3B`, `R-QTPAC`,
  `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` `R-P4JPM`,
  `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` `R-7KBNE`,
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md` `R-8J5JV`, `R-F9K19`,
  `crates/farhelm-supervisor/src/service/status/CONTRACT.md` `R-QCJ51`,
  `crates/farhelm-supervisor/src/service/status/INTERNALS.md` `R-KK4K6`,
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-TA0BV`, and `CONTRACT/harness-omp.md` `R-NE68J`: The typed
  scope failure still lets Delete end the hosts first only for `OutOfReach` with every failing scope confirmed loaded,
  and a failed tab-scope listing still refuses Delete; tab close keeps its order and its retry marking; Restart's
  refusals keep their order, their `Conflict` kind, and an unchanged `RestartOffer`; a captured conversation still
  suppresses the missing-reporter warning; a missing or unreadable OMP reporter file still records nothing; and no
  reporter asset's bytes or name change.

### Must change

Every rule edit and manifest fix below is a routine feature-level or module-contract update that follows directly from
the settled UX findings above — none meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no
security boundary change, no fundamental cross-cutting principle change, and no unsettled product ambiguity). Each edit
lands in the PR whose code changes that behavior:

1. **`CONTRACT/sessions-delete.md` `R-74JV4`** (PR 1 — follows directly from settled behavior in
   `not-archived-notice-avoids-word-trash.md` and aligns with `R-SGBA8`):
   - **Current detail opening sentence:**
     `"Delete completes with a visible notice that the checkout was not archived, naming the path left behind and, where known, why."`
   - **Proposed detail opening sentence:**
     `"Delete completes with a visible notice that the checkout was not moved to the trash (or, in a disposable environment, not deleted), naming the path left behind and, where known, why."`

2. **`CONTRACT/session-status-row.md` `R-ZKTPS`** (PR 2 — follows directly from settled behavior in
   `shell-startup-errors-mention-agent.md` and aligns with `R-6PA0Z`):
   - **Current summary:**
     `A user stop yields Exited with an annotation, not a stopped status: "stopped before the agent finished starting" or "stopped by user".`
   - **Proposed summary:**
     `A user stop yields Exited with an annotation, not a stopped status: "stopped before it finished starting" or "stopped by user". Older rows can carry an earlier wording, which still counts as a stop (detail).`
   - **Current detail:**
     `If the stop was recorded before launch classification and the agent never consumed its launch spec, the annotation reads "stopped before the agent finished starting"; otherwise it reads "stopped by user".`
   - **Proposed detail:**
     `If the stop was recorded before launch classification and the launch never consumed its launch spec, the annotation reads "stopped before it finished starting"; otherwise it reads "stopped by user". Rows from earlier versions, and hosts still running one, may carry "stopped before the agent finished starting", which the app continues to recognize as a stop.`
   - Also cite the new legacy-annotation test in `R-ZKTPS`'s `enforced_by`.

3. **`crates/farhelm-supervisor/src/launch/CONTRACT.md` `R-V9P78`** (PR 2 — follows directly from settled behavior in
   `shell-startup-errors-mention-agent.md`, matching `R-ZKTPS`):
   - **Current summary:**
     `A stop annotation reads "stopped before the agent finished starting" only when the spec was provably still unconsumed after the terminal ended, otherwise "stopped by user"; the first committed annotation wins.`
   - **Proposed summary:**
     `A stop annotation reads "stopped before it finished starting" only when the spec was provably still unconsumed after the terminal ended, otherwise "stopped by user"; the first committed annotation wins.`

4. **`crates/farhelm-proto/CONTRACT.md` manifest (`implements_rules`)** (PR 2 — routine manifest honesty fix for
   `shell-startup-errors-mention-agent.md` and `shell-session-refusals-say-agent.md`):
   - **Current:** `implements_rules` does not include `"R-6PA0Z"`.
   - **Proposed:** Add `"R-6PA0Z"` to `implements_rules`, since `crates/farhelm-proto/src/lib.rs` owns the stop
     annotation and Restart refusal strings that apply to shells.

5. **`CONTRACT/harness-omp.md` `R-KX083`** (PR 3 — follows directly from settled behavior in
   `reporter-setup-failure-gives-no-cause.md` and aligns with `R-S25PS` and `R-3XDE5`):
   - **Current detail (after the first sentence):**
     `A missing or unreadable file alone does not notify. Every other refused report is the system working and never notifies (R-EZETZ, in the notifications-notices part).`
   - **Proposed detail insertion (after the first sentence):**
     `When the installed reporter file differs from this build's, the notification names the file and tells the user to remove it so Farhelm can reinstall it (R-EAW2W), then to use Restart if Farhelm has a saved conversation to resume, or Replace with… otherwise.`
   - Also add the new `FileDiffers` notice test to `R-KX083`'s `enforced_by`.

6. **`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` manifest (`implements_rules`)** (PR 1 — routine manifest
   honesty fix for `not-archived-notice-avoids-word-trash.md`):
   - **Current:** `implements_rules` does not include `"R-TA5D5"`.
   - **Proposed:** Add `"R-TA5D5"` to `implements_rules`, since `crates/farhelm-supervisor/src/service/teardown.rs`
     writes and tests the notice for an unresolved checkout.

### Concern checklist

Root `INTERNALS.md` concern triggers:

- **`R-3BX7G` (wire messages / framing / hello / streams / stored launches):** Yes, narrowly —
  `STOP_BEFORE_START_ANNOTATION` changes the free-text `annotation` string written for a pre-start stop, and checkout
  preview's `NameError::Occupied` changes the refusal text matched by `launcher/view/checkout.rs`. Opened
  `crates/farhelm-supervisor/src/launch/CONTRACT.md` (`R-VJNMX`) and `crates/farhelm-proto/CONTRACT.md` (`R-AF6SM`,
  `R-BHMV9`). Both stay compatible in both directions without a protocol bump: `EndedGlyph::of` recognizes both the new
  and legacy stop annotations (and older clients display the new free text with their ordinary exited icon per
  `R-VJNMX`), and the occupied checkout refusal preserves the exact
  `"a directory with that checkout name already exists"` substring that shipped apps match (so
  `launcher/view/checkout.rs` needs no change and older apps still auto-advance default/template base names).
- **`R-6D400` (terminal/agent hosts, client tags, adoption/replay, snapshots/checkpoints):** No — no changes to
  `terminal-host`, `agent-host`, tags, or checkpoints.
- **`R-RDJKN` (outbound fetches to `get.farhelm.io`/`farhelm.io` or feedback endpoint):** No.
- **`R-ZM4W8` (what survives restart, schemas, file formats, stored data meaning):** Yes, narrowly — existing SQLite
  `sessions.annotation` rows may contain the older `"stopped before the agent finished starting"` text. Opened
  `CONTRACT/session-status-row.md` (`R-ZKTPS`) and `crates/farhelm-supervisor/src/launch/CONTRACT.md` (`R-V9P78`,
  `R-VJNMX`). No schema change; `EndedGlyph::of` continues matching `LEGACY_STOP_BEFORE_START_ANNOTATION` alongside the
  new constant.
- **`R-QMPWJ` (sessions started by an older Farhelm or resumed conversations):** Yes, narrowly — older stopped sessions
  carry the earlier stop annotation and older OMP sessions can reach the updated `FileDiffers` mismatch notice. Opened
  `CONTRACT/session-status-row.md` (`R-ZKTPS`) and `CONTRACT/harness-omp.md` (`R-KX083`); both cases are handled cleanly
  with no stored launch or locator format changes.
- **`R-C5698` (installer, updater, uninstall, release site):** No.

Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):

- **Older/newer component compatibility and snapshot fixtures:** Handled in both directions via preserving the exact
  `OCCUPIED` substring and keeping `LEGACY_STOP_BEFORE_START_ANNOTATION` recognized; no wire schema or HTTP contract
  fixture changes.
- **Restart / update durability:** No change to persisted formats or live-session contracts beyond recognizing legacy
  stop annotations.
- **Installer / updater / Mac bundle / release site:** No.
- **CLI surface or what an agent sees in its terminal:** Yes, wording only — no flags or syntax change, and agents read
  reworded supervisor refusals (`R-6DFVM`), which qualify app-only actions (`"Clone in the app"`,
  `"Replace with… in the app"`), preserve `ErrorKind::Conflict` exclusively for occupied preview names (`R-PM10G`), and
  use `"name"` consistently.
- **Outbound connections, credentials, trust decisions, or destructive actions:** No new connections, credentials, or
  weakened destructive/collision guards (`R-EAW2W`, `R-TMNM3`, `R-0H21T`, `R-QTFBG`, `R-469DZ` remain intact, and delete
  notices never give blind delete advice for replaced, unverified, reappeared, or overlapping folders).
- **Per-harness or per-provider branches (`AGENTS.md`, "Code rules"):** No forbidden branches — shell detection uses
  `SessionLaunch::is_shell()` and undeclared-command detection uses exhaustive `SessionLaunch::is_undeclared_command()`
  (never `AgentKind`, `R-48XTJ`).

Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):

- No new UI operations or asynchronous actions are added. The only GUI changes are passive wording updates
  (`EndedGlyph::of`, `session_list/restart.rs`, and a static helper text line under `Agent type: None` on the launcher's
  Command tab).

### Execution-time spec review

Run the whole-stack spec-compliance review once after all PRs in the stack are complete, per
`plans/.agents/executing.md`, "Executing one plan", step 11, and follow `.agents/spec-compliance-review.md`, "Repeating
a review", for any follow-up fixes. Any rule change discovered during execution that is not listed under
`### Must change` above and meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
