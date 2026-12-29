# Plain missing-agent, checkout, and stuck-trash errors

Replace raw launch, Codex home-probe, checkout, and trash-removal errors with plain, actionable explanations, print a
waiting notice when a foreground checkout waits on the host's repository cache lock, show the failing file and current
on-disk folder path with a copy button when Trash cannot finish deleting a folder, and point uncaptured sessions to
**Restart with…** wherever it is offered.

## Checkout

This goal runs inside a checkout of `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace containing
the executing session's working directory (a `.git` file counts as well as a `.git` directory or `.jj` directory). That
is the innermost checkout; never fall back to an enclosing checkout if the nearest one fails.

Before doing anything else, verify that at least one remote of that nearest checkout points to `scode/farhelm`,
comparing host, owner, and repository name (SSH and HTTPS URLs match, with or without `.git`). If not, stop before the
resume protocol, write nothing (the working log included), and report that this goal must start from a checkout of
`scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/supervisor-launch-errors` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"): `log.md` in the directory that command prints is the working log (never beside the
checkout), and `notes/` beside it holds artifacts for later claimers.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path. If `log.md` already exists or open
`plan/supervisor-launch-errors/*` PRs exist on GitHub, read the entire log, the open PRs, and any `## Decisions` entries
on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative for what was pushed), and resume
from where the earlier run left off per `plans/.agents/executing.md`, "Executing one plan", step 7. If neither `log.md`
nor open plan PRs exist, this is a fresh start. Push records before every GitHub-mutating step per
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
  with explicit model and effort where supported, and use `scode-harness-shellout` when a required model is not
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
  at run time. Put the status file at `farhelm-plan-supervisor-launch-errors-watchdog.json` in the parent directory of
  the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the outermost
  `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take its parent
  directory) — never inside the `plan/supervisor-launch-errors` record directory (`plans/.agents/outside-files.md`,
  "Files outside the repository").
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
  launch on resume. Stop owned monitors when the plan closes (`plans/.agents/executing.md`, step 12).

## Goal and acceptance criteria

### Goal

Resolve six verified UX findings from `efforts/user-experience-tweaks/`:

1. **`missing-agent-shows-raw-exec-error.md`:** Replace raw `exec_failed argv0=... errno=...` launch-sentinel strings
   with plain, actionable sentences via one shared formatter (`format_exec_failure` in
   `crates/farhelm-supervisor/src/launch.rs`) that takes the failed launch step so each writer names what actually
   failed (`R-7W50T`, `R-1MYE3`, `R-CEY1Z`, `R-6PA0Z`, `R-9JNSR`):
   - **Agent / command / probe / Git / hook-shell step:** Name the program without calling shells "agents" (`R-6PA0Z`).
     - On `ENOENT` (`NotFound`), explain that the program was not found or an interpreter/program it needs to run is
       missing (`R-0GZCQ`, `R-R73TB` — an existing script whose `#!` interpreter or loader is missing also returns
       `ENOENT`). For a bare program name, tell the user to install it on this host or ensure the login shell puts it on
       `PATH` (noting that shell aliases and functions are not used) and check any interpreter it needs; for a path
       (`argv0` contains `/`), tell them to check that path and the interpreter its first line names.
     - On `EACCES` (`PermissionDenied`), explain that the program could not be run because permission was denied and to
       check that the file is executable.
     - Keep the OS error detail (including errno) at the end (`R-HWJTJ`, `R-0WZW2`), and record the `ENOENT`/`EACCES`
       translation reasoning in a comment beside the mapping (`R-R73TB`, including that a missing working directory can
       also surface as `NotFound` when a child is started with `current_dir`, such as ready-checkout Git commands and
       post-clone hooks).
   - **Scope wrapper (`systemd-run`) and macOS session-hold login shell
     (`crates/farhelm-supervisor/src/session_hold.rs`):** State that the scope wrapper or login-shell step could not be
     run, naming the program and keeping the OS error detail (including errno, which `session_hold.rs` previously
     omitted), without giving `PATH`, shell-alias, or install-the-agent advice (`R-7W50T`, `R-1MYE3`, `R-CEY1Z`,
     `R-9JNSR`).
   - Update `crates/farhelm/tests/e2e/command_shell.rs:187` (whose `!text.contains("exec_failed")` assertion would
     otherwise become vacuous) alongside `structured_launches.rs:2344`, `session_lifecycle.rs:2005`, and
     `launch_sentinel_error_status.rs:124`.

2. **`missing-codex-blamed-on-config-folder.md`:** Keep the existing three `HomeProbeFailure` variants (`NotStarted`,
   `Failed`, `Unanswered`) in `crates/farhelm-supervisor/src/launch.rs`, letting `NotStarted` carry a finished refusal
   sentence that `home_probe_refusal` returns directly without blaming Codex's configuration folder or appending
   `probe.advice`:
   - **Program could not be started (`ErrorKind::NotFound` or `ErrorKind::PermissionDenied`):** Build the `NotStarted`
     sentence through the shared `format_exec_failure` helper on `probe.argv[0]` (which names `bash` for a wrapped
     launch) so it names the program, gives the reason and OS error, and ends with what to check (`R-T7RS3`).
   - **Probe exited with status 126 or 127 (wrapped or unwrapped — no `["bash", "-c", ...]` shape check):** Map both
     exit codes to `NotStarted` as well (covering wrapped launches and unwrapped scripts such as `#!/usr/bin/env node`
     when Node is missing). Word the sentence carefully as likely/probable rather than claiming which program is missing
     or on which machine (`R-0GZCQ`, `R-R73TB`, `R-HWJTJ`): state that starting the probe exited with status 127 (which
     usually means a command was not found) or 126 (which usually means a file could not be executed), include the exit
     status and bounded control-escaped, token-redacted stderr (`R-BN9KY`, `R-JNRYZ`), and end with what to check (check
     that the wrapper prefix, if used, runs the agent and passes all of its arguments through, that the agent is
     installed and on `PATH`, and any runtime/interpreter it needs — generic wording with no Codex branch per `R-48XTJ`
     that still satisfies `R-ERPMS` and `R-T7RS3`). Record the case-by-case 126/127 translation reasoning in a comment
     beside the mapping (`R-R73TB`).
   - **Other failures (`Failed` and non-126/127 `Unanswered`, including timeout and stdout over cap):** Keep the
     configuration-folder explanation (with clearer lead wording replacing
     `"so it did not start this session without its settings"`) and keep appending `probe.advice` (`R-ERPMS`), stderr
     token redaction (`R-BN9KY`), and bounded control-escaped stderr (`R-JNRYZ`). An empty `probe.argv`
     (`shim_profile_home`) becomes `Failed` (instead of `NotStarted`), so it keeps the configuration-folder lead and the
     advice rather than showing a bare fragment (`R-0GZCQ`).
   - Update doc comments that describe the old behavior — `crates/farhelm-supervisor/src/agent_kind/codex.rs`'s
     `home_probe` (which currently claims a missing program ends with `advice`), `HomeProbeFailure` (and its `Display`
     prefix for `NotStarted`), and `home_probe_refusal` (citing `R-JNRYZ` rather than restating it) — and update
     `R-3E2NR` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`).

3. **`failed-checkout-error-hides-cause.md`:** Word user-facing checkout preparation failures at the foreground boundary
   (`clone_with_repo_cache` / `run_checkout_preparation` in `crates/farhelm-supervisor/src/launch.rs`, keeping
   `clone_from_repo_cache` and `run_preparation_child_process` accurate for background callers like `spare_build` and
   cache cleanup). Derive `<owner/name>` from `preparation.clone_url` (stripping `.git`; no launch-spec change):
   - **Git fetch / clone child failed:** Lead with `"Could not clone <owner/name> from GitHub."`, point to Git's output
     (in the session's terminal for terminal sessions, or `"in the session's startup output"` for directly integrated
     agents, `R-20EX4`), name likely causes (repository name, access, network), and state that Restart cannot repeat a
     failed checkout so the user should use **Clone** (or start a new session with a new checkout) to try again
     (`R-RY0K3`, `R-N5ZT0`, `R-9MZ90`). Keep the cache path and stage detail (preserving `clone exited with status` so
     existing e2e assertions in `github_checkouts.rs` keep matching) at the end (`R-HQ05T`, `R-RY0K3`).
   - **Other cache-stage failures (not a Git fetch/clone failure):**
     - **Missing or unexecutable `git` (`ENOENT` / `EACCES`):** Reuse `format_exec_failure` on `command.get_program()`
       so `git` is named directly as missing or not executable on this host, while still keeping the cache path
       (`R-HQ05T`, `R-RY0K3`).
     - **Local cache errors (relative cache path, locking the cache, reading/creating/publishing cache selection,
       `git init --bare`, target verification):** Lead with
       `"Could not prepare Farhelm's cached copy of <owner/name> on this host."` with the local operation and OS error
       or exit status, plus the cache path at the end (`R-0GZCQ`, `R-HQ05T`, `R-RY0K3`). Mention Git's output only when
       a Git child actually ran; never blame GitHub or ask to check repository access/network.
     - **`mark_used` failure after a successful clone:** State that the clone of `<owner/name>` finished, but Farhelm
       could not record its cache use, with the OS error and cache path.
     - Drop inner `physical.display()` prefixes inside `launch.rs` so a cache rebuild does not repeat the generation
       path twice while the outer `repository cache <path>` prefix still satisfies `R-HQ05T` and `R-RY0K3` (no edits
       needed in `crates/farhelm-supervisor/src/repo_cache.rs`).
   - **Failed ready-checkout (`crates/farhelm-supervisor/src/spare_take.rs`) outcomes:** Always say `"ready checkout"`
     or `"prepared checkout"`, never `"spare"` (`R-QRFJF`):
     - Checkout folder check failed before any move (the folder was replaced, is not empty, or could not be read):
       Farhelm placed no files in the checkout folder. Give the reason, do not blame GitHub or the cache (`R-KK22G`), do
       not point to Git output, and say to use **Clone** / a new session to try again (`R-0GZCQ`, `R-9MZ90`).
     - Failed fetch before any move: no files were placed in the checkout folder; point to Git's output and say to use
       **Clone** / a new session to try again (`R-VVXAA`, `R-9MZ90`).
     - Failed fast-forward after moves: every entry has already moved, so say the checkout folder holds the earlier
       prepared copy (not updated), point to Git's output, and say to use **Clone** / a new session to try again.
     - Partial entry move: some files are already in the checkout folder; give the OS error; do not point to Git output.
     - Uncertain first move: files may already be in the checkout folder; give the OS error; do not point to Git output.
       (A failed first move whose destination is known empty still falls back to an ordinary clone per `R-9ZF76`.)
     - Failure to remove the emptied prepared folder: the files are in place, but cleanup of the prepared folder did not
       finish; give the OS error; do not point to Git output.
   - **Failed post-clone command:** State that the checkout of `<owner/name>` succeeded, the post-clone command failed
     (exit status / signal, or shell start error via `format_exec_failure`), and the agent/program was not started
     (program-neutral wording per `R-6PA0Z`, not "the session was not started", since the session exists and is kept per
     `R-T6ZVQ`), pointing to the terminal or startup output without ever placing the user's hook command text into logs
     or sentinels (the invariant documented on `run_preparation_child_process` in `launch.rs`; `R-BN9KY`).
   - **Clean sentinel, terminal, and persisted `PreparationState::Failed.detail` wording:** Stop mechanically prepending
     `"preparation failed at stage <stage>:"` (and in `abort_preparation`, stop duplicating
     `"checkout preparation failed: "` ahead of already-plain sentences). Drop the prefix only where the message is one
     of the sentences reworded above. Every other preparation failure, including a failure to record `CloneStarted`,
     `HookStarted`, or `Ready`, starts with `"Farhelm could not prepare this session's checkout:"` followed by its
     existing detail (`R-0GZCQ`). Decide this by message, not by stage name, because record failures share the `clone`
     and `post-clone` stages. Keep `PreparationState::Failed { stage, detail }` storing `"clone"` / `"post-clone"` and
     keep `detail` to the cause only—add where Git's output is and the next step (use **Clone** / new session) only to
     the first failure's sentinel/terminal message so a later Restart refusal
     (`previously failed at stage "clone" ({detail}) and is not automatically repeated`, `R-9MZ90`) never points to an
     earlier run's terminal or contradicts itself.

4. **`checkout-wait-leaves-terminal-blank.md`:** Before blocking on the per-repository cache flock in foreground
   checkout preparation (`clone_with_repo_cache` -> `clone_from_repo_cache`), open the lock via the existing
   `repo_cache::open_lock`, probe non-blockingly with `PreparationLock::try_acquire()`, keep the lock if the probe wins
   (never release and re-acquire), and if held call a caller-supplied `on_wait: impl FnOnce()` hook before blocking on
   `lock.acquire()` on the same open descriptor (`R-7NVTN`, `R-VSHMY`, `R-HECCG`).
   - Foreground `clone_with_repo_cache` prints and flushes one clear status line that does not assume another checkout
     is the holder (since background ready-checkout builds, consolidation, eviction, or **Clear cache** can hold the
     same lock, `R-3FFNQ`, `R-7PAXE`, `R-PY7ND`, `R-DJWKX`):
     `"Farhelm: waiting for other work on this host's cached copy of <owner/name> to finish. If another session is checking it out, it may be waiting for credentials."`
   - Because directly integrated agents run preparation behind `R-HRGEV`'s protocol pre-step (stdout redirected to
     stderr and shown as startup notices per `R-20EX4`), flushing stdout surfaces the wait notice there too (one line
     within `R-8SQ2T`'s 40-line cap).
   - Background callers going through `clone_from_repo_cache` (`spare_build::build_spare`) pass a no-op callback and
     stay silent (`R-HAR01`, `R-DJWKX`; `consolidate_repo_cache` acquires the cache lock directly and already stays
     silent). Lock order (preparation lock, then cache lock, `R-VSHMY`) and absence of timeout (`R-HECCG`) stay
     unchanged.

5. **`uncaptured-restart-hides-restart-with.md`:** Whenever **Restart with…** is offered for a terminal agent session
   that cannot plain-Restart because its conversation was not captured (or because the agent has resumption enabled
   without conversation reporting), mention opening the Restart menu and choosing **Restart with…** **before**
   **Replace**:
   - **GUI (`crates/gui/farhelm-gui/src/session_list/restart.rs`, `session_pane/card.rs`, `session_pane/header.rs`):**
     - Take whether **Restart with…** is offered directly from the surface's existing `SessionAvailability`
       (`availability.get(SessionAction::RestartWith)`, `R-08Z5Q`), which is already in scope at the recovery card,
       header hover help, and Restart caret menu and already includes the custom-agent catalog check. Leave the pointer
       out when its blocker is `RestartWithUnavailable`, `Retired`, or `Deleting`; keep it for temporary waits. Add no
       `Collections` plumbing, no `can_restart_with` boolean flag, and no private fallback that skips the catalog.
     - Use the harness's selector name from `LaunchHarness::conversation_field_name` (`"conversation ID"`,
       `"session ID"`, or `"session file"` — with `"path"` where the user must enter a file path per `R-DG88S`,
       `R-QD59H`, `R-48XTJ`).
     - Include the pointer before **Replace** in **every** applicable branch of `not_captured_clause` (normal timing,
       ended session, tracking skip, and persistent-hook setup blocker) AND in `RestartOffer::NoConversationReporting`
       when `SessionAvailability` offers **Restart with…** (covering custom agents with resumption on and reporting off,
       `R-46TP5`, `R-X0YPF`).
     - Keep `restart_with_pointer(kind)` / direct-agent wording and `feedback_note` keyed on `StreamKind::DirectAgent`
       so running terminal agents keep their timing sentence and `"If Restart doesn't become available…"` invitation.
     - Leave Command launches, Legacy launches, shell sessions, old Grok sessions, and directly integrated agents'
       existing specialized wording intact.
   - **Supervisor refusal (`crates/farhelm-proto/src/lib.rs` `RestartOffer::unavailable_reason` and
     `crates/farhelm-supervisor/src/service/core.rs` `SessionSnapshot::unavailable_reason`):**
     - For `LaunchKind::Agent` launches with `RestartOffer::NotCaptured` (including both the persistent-hook blocker
       branch in `RestartOffer::unavailable_reason` and the tracking-skip branch in
       `SessionSnapshot::unavailable_reason`), add a neutral pointer before Replace (e.g.,
       `"Restart with… in the app, naming the conversation"`, matching the existing direct-agent refusal so
       `RestartOffer::unavailable_reason` needs no signature change; `RestartOffer::NoResumeCommand` already runs before
       `NotCaptured`, so `NotCaptured` on an Agent launch guarantees a resume command). Update
       `RestartOffer::unavailable_reason`'s doc comment to cite `R-C34JG` instead of claiming only direct agents point
       to **Restart with…**.
     - **Custom-agent exclusion (`R-W4EKP`, `R-0B625`, `R-PKF9T`, `R-48XTJ`):** Omit the pointer in the supervisor's
       refusal for custom agents, because only the helm holds the custom-agent catalog and knows whether the
       registration still supports resumption. Decide this through an exhaustive method/match on `AgentKind` (never
       `kind ==` in shared code). Keep old Grok excluded via the stored launch's compatibility check.
   - **Silent-hook session notification (`crates/farhelm-supervisor/src/service/notifications.rs` `hook_silent_text` and
     `crates/farhelm-supervisor/src/service/capture.rs`):**
     - For `LaunchKind::Agent` launches (excluding Command, Legacy, and old Grok; `notify_hook_silent` already returns
       early when `resume_template` is `None`, Pi/OMP do not receive silent-hook warnings per `R-C7QWK`, and custom
       agents never receive injected hooks per `R-1555T`), note that **Restart with…** can reopen the conversation if
       the user has its ID. Update `hook_silent_text`'s doc comment to cite `R-TPNTJ`.

6. **`stuck-trash-names-no-real-location.md`:**
   - **Failing entry relative path in removal errors (`crates/farhelm-supervisor/src/checkout_trash.rs`,
     `crates/farhelm-supervisor/src/service/trash_remover.rs`):**
     - In `remove_opened_tree_with`, add one helper joining `stack[1..]` with the failing entry name (lossy UTF-8 for
       display only, `R-039HR`), and attach it with `anyhow` `.context(...)` using a small `Display` context type
       readable via `downcast_ref` (preserving the inner `io::Error` / `rustix::io::Errno` in the chain
       `Remover::failed` and `should_forget` walk). Put the failing relative path directly in the `EXDEV` mount-boundary
       `bail!` (`"something is mounted at <path> inside this archive..."`). Name the entry the same way in the other two
       refusals that belong to one: the nesting limit (`R-93NKP`) and the changed directory name. The missing-`openat2`
       refusal is about the host and names no entry.
     - When the failure is on the archive folder itself (opening in `open_archive`, reading, or its final `rmdir`), say
       `"the folder itself"` instead of an empty path. When `Remover::failed` receives an error from moving into `.rm:`
       (no entry inside the archive), its permission sentence still reads cleanly without a path.
     - Inside `Remover::failed`, shorten a deep failing relative path from the front (preserving the final entry name)
       before formatting so the final name and the full advice (`check ownership and folder permissions`) stay intact
       within the 512-character bound (`R-M3446`).
   - **Current on-disk path for removing entries (`crates/farhelm-supervisor/src/checkout_trash.rs`):**
     - For a row being removed (`is_removing(&row)`), report in `ArchivedCheckout.path` whichever of the two journaled
       names exists under the archive folder (preferring the hidden `.rm:` name), falling back to the recorded hidden
       name (`diagnostic_path`) when neither can be confirmed (`R-2CTJ5`). This is for display only and grants no
       deletion authority (`R-KVBZ1`, `R-039HR`).
     - Use the same lookup for the Retry refusals that `delete_with_timing` reports for a removing row: the
       `CheckoutTrashIssue.path` field and the `"its record is retained at"` text name the folder's current path, so the
       refusal and the stuck row in one dialog agree (`R-0GZCQ`, `R-WC0GZ`, `R-Z0DD1`). Look the path up after the
       attempt, since a failed attempt may still have moved the folder. A first-time Delete already names the right path
       and does not change.
   - **Current on-disk path + Copy path in Trash dialog (`crates/gui/farhelm-gui/src/trash/dialog.rs`):**
     - On every stuck row (`checkout.stuck.is_some()`), display the folder's current path on its host (`checkout.path`)
       in monospace `HostText` (following `issue_block`'s layout in the same file) alongside a plain
       `components::copy_button` (with label and hover help per `R-NJES0`, `R-4J7VJ`; counted via `write_clipboard` per
       `R-1JGRX`/`R-KB6F9`, silent on clipboard failure per `R-3FK26`; keeping Trash open and retaining focus). Do
       **not** use `copy_button_then` or per-view `CopyFeedback` state (plain `copy_button` stays stateless and gets
       built-in confirmation when `shared-control-feedback` lands).
     - Add each stuck row's `checkout.path` to `layout()`'s fingerprint and to
       `the_fingerprint_covers_everything_drawn_but_sizes_and_reads` (`R-3N7MJ`), and ensure copying never changes row
       height or moves rows.
   - **Current on-disk path + Copy path in the rail bell (`crates/gui/farhelm-gui/src/rail_notices.rs`,
     `crates/gui/farhelm-gui/src/trash/listing.rs`):**
     - Look up the checkout's current path from the `trash_snapshot` already passed into `entry()` (add a small lookup
       helper on `listing::Snapshot` by `(host, checkout_id)`). Show the path row in monospace `HostText` with the same
       plain `components::copy_button` (matching label and hover help per `R-KJ5VF`) **only** when `!notice.resolved`
       and the live listing supplies the checkout. Omit the path row cleanly on resolved notices (`R-C5M3Z`) and when
       the host is disconnected or not yet listed (`R-8P5AM`).
     - No persisted `path` field on `NoticeContent::StuckTrash`, no `farhelm-proto/src/notices.rs` or
       `farhelm-helm/src/notices.rs` changes, and no `helm.db` schema/JSON change.

### Acceptance criteria

1. All six findings above are implemented and verified by unit, GUI, and targeted e2e tests (updating tests that pinned
   old wording—including `command_shell.rs:187`, `structured_launches.rs:2344`, `session_lifecycle.rs:2005`,
   `launch_sentinel_error_status.rs:124`, and `card_tests.rs`—and adding regression tests for each new behavior,
   including `ENOENT` missing interpreter, probe 126/127 and a wrapper dropping an argument, local vs GitHub cache
   failures, failed ready-checkout folder check before move, non-reworded checkout record failure still naming the
   checkout, held cache lock from background work, custom-agent supervisor exclusion, deleted custom-agent GUI
   exclusion, `NoConversationReporting` with resumption, refused resume-rename listing and Retry reply path reporting,
   32-level nesting limit / mount-boundary / deep permission path within 512 chars, and Trash `layout()` fingerprint /
   zero settle pause on Copy path).
2. All required spec edits in `## Spec compliance` -> `### Must change` land in the PR whose code changes the behavior,
   and `python3 -B scripts/spec-for check` passes with 0 errors.
3. Each PR deletes the `efforts/user-experience-tweaks/<finding>.md` files it resolves and removes their bullets from
   `efforts/user-experience-tweaks/INDEX.md`:
   - `efforts/user-experience-tweaks/missing-agent-shows-raw-exec-error.md`
   - `efforts/user-experience-tweaks/missing-codex-blamed-on-config-folder.md`
   - `efforts/user-experience-tweaks/failed-checkout-error-hides-cause.md`
   - `efforts/user-experience-tweaks/checkout-wait-leaves-terminal-blank.md`
   - `efforts/user-experience-tweaks/uncaptured-restart-hides-restart-with.md`
   - `efforts/user-experience-tweaks/stuck-trash-names-no-real-location.md`
4. The last code PR removes this plan's entry from `TODO.md` (keeping `python3 -B scripts/todo-picker.py check` clean).
5. **Effort brief boundary:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` to plan review—do
   **not** edit its `Status:`, direction, existing decisions, `## Review of ...`, or add new TODOs. Reassess the effort
   in the delivery report per `plans/.agents/executing.md`, step 11.
6. **Docs boundary:** Do **not** edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
   `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Use `website/docs-notes.d/`
   only if a subtle non-obvious gotcha would otherwise be missed from the diff and `CONTRACT/`.
7. **GUI goldens:** If changes to `trash/dialog.rs` or `rail_notices.rs` change rendered golden scenes (such as
   `notices-alerting` in `crates/gui/farhelm-gui/src/goldens/other_dialogs.rs`), inspect the diff and update
   `crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update` and
   `scripts/gui-goldens.py publish` in that PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

## Decisions already made

Settled during triage and planning:

- **Scope:** Address all six findings directly; drop out-of-scope polish (no vendor-specific CLI commands for listing
  conversations in Restart tooltips; no lock-ordering changes or post-wait spare re-taking; no timeout changes covered
  by `slow-codex-wrapper-stopped-in-silence.md`; no persisted `path` field on `NoticeContent::StuckTrash` since the live
  `trash_snapshot` already supplies it in `rail_notices.rs`).
- **Product Council principles:** Surface concrete, true causes and actionable next steps where users hit failures; keep
  destructive guards, secret redaction, and confinement invariants untouched.
- **Execution mode:** Explicit `no-workhorse` mode.
- **Per-PR review gate:** Option 1 — a single fresh-context agent with the general charter on `opus` at `high` effort.

## Implementation outline and requirement sources

### Requirement sources

- **User request & triage findings:** The six findings under `efforts/user-experience-tweaks/` listed in
  `## Goal and acceptance criteria`, plus the settled decisions above.
- **Binding repository constraints:**
  - `AGENTS.md`, "Code rules" (`R-48XTJ`: exhaustive per-harness dispatch only; never branch on specific harnesses in
    shared code), "Conventional Commits", "Changelog fragments", and "Tests and validation".
  - `INTERNALS.md` (`R-7NVTN`: no new/widened inter-process locks or startup sweeps; `R-R73TB`: translate error codes
    across abstraction levels only by case-by-case reasoning recorded at the translation; `R-PKF9T`: catalog policy
    lives in the owning helm; `R-STXSN`: product parts govern; `R-ZM4W8`).
  - `CONTRACT/global.md` (`R-0GZCQ`, `R-039HR`, `R-BN9KY`, `R-KJ5VF`), `CONTRACT/security.md` (`R-07RYQ`),
    `CONTRACT/process-cleanup.md` (`R-CEY1Z`), `CONTRACT/session-creation.md` (`R-6PA0Z`, `R-158VX`, `R-0WZW2`,
    `R-QD59H`), `CONTRACT/harness-codex.md` (`R-T7RS3`), `CONTRACT/launch-agent-options.md` (`R-ERPMS`),
    `CONTRACT/checkouts.md` (`R-HQ05T`, `R-20EX4`, `R-BH3YR`, `R-VVXAA`, `R-DZ855`, `R-P0G71`, `R-3FFNQ`, `R-7PAXE`,
    `R-9MZ90`, `R-T6ZVQ`, `R-TNJT3`, `R-QRFJF`), `CONTRACT/checkouts-trash.md` (`R-M3446`, `R-QVWQ1`, `R-VBMDN`,
    `R-20W3N`, `R-HVZFM`, `R-D9SQ8`, `R-3PB60`, `R-WC0GZ`), `CONTRACT/session-view.md` (`R-1DHJ0`, `R-C34JG`, `R-46TP5`,
    `R-CTR2H`, `R-ZW3YM`, `R-2ASCV`), `CONTRACT/sessions-restart.md` (`R-S249S`, `R-3XDE5`, `R-75ND8`, `R-SMPC8`,
    `R-XAP08`), `CONTRACT/sessions-lifecycle.md` (`R-0B625`, `R-GAJC1`, `R-2RVX3`),
    `CONTRACT/durability-and-upgrades.md` (`R-2DFP2`), `CONTRACT/notifications-notices.md` (`R-T8NVH`, `R-TPNTJ`,
    `R-C5M3Z`, `R-8P5AM`, `R-C7QWK`, `R-QCJFR`, `R-S25PS`), `CONTRACT/agent-cli-core.md` (`R-CRBR1`, `R-B9YFG`),
    `CONTRACT/file-links.md` (`R-1JGRX`), `CONTRACT/terminal-links.md` (`R-3FK26`), `CONTRACT/desktop-chrome-and-ui.md`
    (`R-4J7VJ`), `CONTRACT/keyboard-focus.md` (`R-KR9GC`, `R-W4PPP`), and module contracts/internals
    (`crates/farhelm-supervisor/src/launch/CONTRACT.md` `R-HWJTJ`, `R-7W50T`, `R-JNRYZ`, `R-HRGEV`, `R-R2YMX`,
    `R-9GVWJ`, `R-TP897`, `R-XQKAZ`; `crates/farhelm-supervisor/src/launch/INTERNALS.md` `R-1MYE3`, `R-J7NRA`,
    `R-1N0VC`; `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-8SQ2T`;
    `crates/farhelm-supervisor/src/installation/CONTRACT.md` `R-9JNSR`;
    `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-1555T`;
    `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` `R-3E2NR`;
    `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` `R-RY0K3`, `R-M9SDT`, `R-NNCYK`, `R-E3XBD`, `R-9ZF76`,
    `R-R11AS`, `R-PY7ND`; `crates/farhelm-supervisor/src/checkouts/INTERNALS.md` `R-N5ZT0`, `R-VSHMY`, `R-HECCG`,
    `R-P6FAG`, `R-HAR01`, `R-DJWKX`, `R-47P4S`, `R-6CTF7`, `R-KK22G`;
    `crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md` `R-SSM0S`, `R-KVBZ1`, `R-2CTJ5`, `R-VPEZJ`, `R-93NKP`,
    `R-B6Y33`, `R-W8JGC`, `R-RJ914`; `crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md` `R-Z0DD1`, `R-NB8H4`,
    `R-EMGAH`, `R-R0SV2`; `crates/farhelm-supervisor/src/service/core/CONTRACT.md` `R-W4EKP`, `R-F9K19`, `R-8J5JV`,
    `R-RG0ME`; `crates/farhelm-supervisor/src/service/capture/CONTRACT.md` `R-CB872`, `R-JWRWJ`, `R-RT1AZ`;
    `crates/farhelm-supervisor/src/service/status/INTERNALS.md` `R-4WRGJ`; `crates/farhelm-proto/src/launch/CONTRACT.md`
    `R-DG88S`; `crates/farhelm-helm/src/notices/CONTRACT.md` `R-KFETC`, `R-N9SX3`;
    `crates/farhelm-helm/src/session_list/CONTRACT.md` `R-BW23J`; `crates/gui/farhelm-gui/INTERNALS.md` `R-SAMRN`;
    `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-KB6F9`, `R-NJES0`, `R-7KPFS`, `R-BHA03`;
    `crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-N4R0V`, `R-AVV1M`, `R-VVCRW`, `R-J9MZ8`, `R-3K871`, `R-6Z885`,
    `R-8EQFY`, `R-MGBQ4`; `crates/gui/farhelm-gui/src/layers/INTERNALS.md` `R-N5WFK`;
    `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` `R-08Z5Q`, `R-3N7MJ`, `R-TJJMT`, `R-GV0F6`, `R-BTF02`;
    `crates/gui/farhelm-gui/src/session_list/INTERNALS.md` `R-HYK37`, `R-BYVTG`, `R-MF0AN`).
  - `plans/AGENTS.md` and `plans/.agents/executing.md` (draft stack discipline, no mid-run rebase, push fencing, step 11
    whole-stack spec-compliance and user-facing text reviews).
  - `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/validation.md`.
- **Implementation choices (with rationale):**
  - **One step-aware exec-failure formatter:** Add `pub(crate) fn format_exec_failure(...)` in
    `crates/farhelm-supervisor/src/launch.rs`, parameterized by the failed step (agent/command/probe/git/hook-shell vs
    scope wrapper vs macOS login-shell hold), and reuse it across `exec_launch_spec_with_seam`, `exec_wrapped_launch`,
    `crates/farhelm-supervisor/src/session_hold.rs` (`run_hold`), `ask_profile_home` (`NotFound` / `PermissionDenied`),
    and `run_preparation_child_process` (missing `git` and post-clone shell start errors).
  - **Keep three `HomeProbeFailure` variants:** Let `NotStarted(String)` carry the finished refusal sentence for
    `NotFound`, `PermissionDenied`, and exit status 126/127 (wrapped or unwrapped), returned verbatim by
    `home_probe_refusal` without the config-folder lead or `probe.advice`. Keep `Failed` (including empty `probe.argv`
    in `shim_profile_home`) and `Unanswered` on the config-folder lead + `probe.advice`.
  - **Foreground-boundary checkout wording:** Format user-facing checkout sentences in `clone_with_repo_cache` /
    `run_checkout_preparation`, returning only a lightweight distinction from below (child never started vs Git
    fetch/clone failed vs local cache/post-clone/ready-checkout error) rather than a per-stage error enum. Drop inner
    `physical.display()` prefixes in `launch.rs` so `repo_cache.rs` needs no edits.
  - **Non-blocking probe on the same cache-lock descriptor:** Call `repo_cache::open_lock` -> `try_acquire()` inside
    `clone_from_repo_cache`; keep the lock if acquired, else run `on_wait: impl FnOnce()` and block on `acquire()` on
    the same descriptor.
  - **GUI `SessionAvailability` + supervisor exhaustive custom-agent exclusion:** Reuse each GUI surface's existing
    `SessionAvailability` (`get(SessionAction::RestartWith)`, `R-08Z5Q`) with `LaunchHarness::conversation_field_name`
    (`R-48XTJ`, `R-DG88S`), keeping `restart_with_pointer` / direct-agent wording on `StreamKind::DirectAgent`. On the
    supervisor, use neutral wording in `RestartOffer::unavailable_reason` (no signature change) and omit the pointer for
    custom agents via exhaustive `AgentKind` dispatch (`R-48XTJ`, `R-PKF9T`, `R-W4EKP`).
  - **`anyhow` context + live `trash_snapshot` lookup + plain `copy_button`:** Attach the failing Trash relative path
    with `.context(...)` on a small `Display` type readable via `downcast_ref` (preserving inner `io::Error`/`Errno` in
    the error chain), resolve the displayed path in `checkout_trash::list` and removing-row Retry refusals in
    `delete_with_timing` from the two journaled names on disk, read the bell's path from the existing `trash_snapshot`
    (zero proto/helm/DB changes), and use plain `components::copy_button` in both `trash/dialog.rs` and
    `rail_notices.rs`.

### PR slicing (3 bite-sized draft PRs in one linear stack)

1. **`plan/supervisor-launch-errors/01-plain-launch-and-checkout-errors`** —
   `fix: explain missing programs, failed checkouts, and cache waits`
   - Covers `missing-agent-shows-raw-exec-error.md`, `missing-codex-blamed-on-config-folder.md`,
     `failed-checkout-error-hides-cause.md`, and `checkout-wait-leaves-terminal-blank.md`.
   - Edits: `crates/farhelm-supervisor/src/launch.rs`, `crates/farhelm-supervisor/src/session_hold.rs`,
     `crates/farhelm-supervisor/src/agent_kind/codex.rs` (`home_probe` doc comment),
     `crates/farhelm-supervisor/src/spare_take.rs`, `crates/farhelm-supervisor/src/spare_build.rs`,
     `crates/farhelm-supervisor/src/launch/CONTRACT.md` (`R-JNRYZ`),
     `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` (`R-3E2NR`),
     `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` (`R-NNCYK`), affected e2e tests
     (`crates/farhelm/tests/e2e/structured_launches.rs`, `crates/farhelm/tests/e2e/launch_sentinel_error_status.rs`,
     `crates/farhelm/tests/e2e/session_lifecycle.rs`, `crates/farhelm/tests/e2e/command_shell.rs`, verifying
     `crates/farhelm/tests/e2e/github_checkouts.rs`), changelog fragment under `releasing/changelog.d/`, and removes
     those four finding files and their `efforts/user-experience-tweaks/INDEX.md` entries.
2. **`plan/supervisor-launch-errors/02-restart-with-pointer`** —
   `fix: point uncaptured terminal sessions to Restart with`
   - Covers `uncaptured-restart-hides-restart-with.md`.
   - Edits: `crates/farhelm-proto/src/lib.rs`, `crates/farhelm-supervisor/src/service/core.rs`,
     `crates/farhelm-supervisor/src/service/notifications.rs`, `crates/farhelm-supervisor/src/service/capture.rs`,
     `crates/gui/farhelm-gui/src/session_list/restart.rs`, `crates/gui/farhelm-gui/src/session_pane/card.rs`,
     `crates/gui/farhelm-gui/src/session_pane/header.rs` (and `crates/gui/farhelm-gui/src/session_list/availability.rs`
     only if a small helper is added there), `CONTRACT/session-view.md` (`R-1DHJ0`, `R-46TP5`, `R-C34JG`),
     `CONTRACT/sessions-restart.md` (`R-S249S`), `CONTRACT/notifications-notices.md` (`R-TPNTJ`), affected unit/GUI
     tests (including `crates/gui/farhelm-gui/src/session_pane/card_tests.rs` and
     `crates/gui/farhelm-gui/src/session_list/delete.rs`), changelog fragment under `releasing/changelog.d/`, and
     removes `efforts/user-experience-tweaks/uncaptured-restart-hides-restart-with.md` and its `INDEX.md` entry.
3. **`plan/supervisor-launch-errors/03-stuck-trash-paths`** —
   `fix: show failing file and current folder path for stuck Trash`
   - Covers `stuck-trash-names-no-real-location.md`.
   - Edits: `crates/farhelm-supervisor/src/checkout_trash.rs`, `crates/farhelm-supervisor/src/service/trash_remover.rs`,
     `crates/gui/farhelm-gui/src/trash/dialog.rs`, `crates/gui/farhelm-gui/src/trash/listing.rs`,
     `crates/gui/farhelm-gui/src/rail_notices.rs`, `CONTRACT/checkouts-trash.md` (`R-M3446`, `R-20W3N`),
     `crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md` (`R-2CTJ5`), `CONTRACT/notifications-notices.md`
     (`R-T8NVH`), `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-N4R0V`), unit/GUI tests (and GUI goldens if
     rendered scenes change), changelog fragment under `releasing/changelog.d/`, removes
     `efforts/user-experience-tweaks/stuck-trash-names-no-real-location.md` and its `INDEX.md` entry, and removes this
     plan's `TODO.md` entry.

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md` (`## Finishing work` and
applicable entries), and `.agents/test-authoring.md` (using boats or the SSH test worker when the slot's settings assign
them per `plans/.agents/executing.md`, step 8):

- Run targeted runtime suites via `python3 scripts/record-test-run.py` for the affected crates and tests:
  - PR 1: `farhelm-supervisor` launch/spare_take/session_hold tests + targeted `farhelm` e2e tests
    (`structured_launches`, `launch_sentinel_error_status`, `session_lifecycle`, `command_shell`, `github_checkouts`).
  - PR 2: `farhelm-proto` restart tests, `farhelm-supervisor` capture/notifications/core restart tests, and
    `farhelm-gui` `session_list::restart` / `session_list::delete` / `session_pane::card_tests` /
    `session_pane::header_tests` / `launcher::restart_with_tests`.
  - PR 3: `farhelm-supervisor` `checkout_trash` & `trash_remover` tests, `farhelm-gui` `trash::` & `rail_notices::`
    tests, and `scripts/check-gui-goldens.py` (updating and publishing goldens if rendered scenes changed).
- Structural checks: `cargo clippy` on touched crates with `--all-targets -- -D warnings`, `cargo fmt --check`,
  `python -B scripts/check-test-sleeps.py` (using the isolated interpreter per `docs/test-sleep-check.md`),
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
  "Executing one plan", step 6 (`main@origin`, or this plan's own open `plan/supervisor-launch-errors/*` PRs when
  resuming — never another plan's PRs). Stay on that step-6 base without rebasing onto `main@origin` mid-run or before
  delivery.
- Name bookmarks `plan/supervisor-launch-errors/<nn>-<short-name>` (`01-plain-launch-and-checkout-errors`,
  `02-restart-with-pointer`, `03-stuck-trash-paths`).
- Keep every PR as a draft; never mark one ready and never merge.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm your
  claim id via `queue status`, push `plan/supervisor-launch-errors` and `executor` records first, push the bookmark,
  then log pushed commits).
- Restructure a PR in place rather than stacking a fixup PR on top (including across resumed runs).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing each PR in the stack, run an independent review using **a single fresh-context agent with the general
charter below on `opus` at `high` effort** (explicit demand — do not substitute another model or effort). Launch
natively when `opus` at `high` effort is available as a native sub-agent, or through `$scode-harness-shellout`
otherwise.

Supply the reviewer with:

- The full charter below,
- The executing checkout's root (resolved at run time),
- The commit range or bookmark for the PR under review,
- The full text of `.agents/test-authoring.md` verbatim (`AGENTS.md`, "Tests and validation") whenever tests or test
  fixtures changed, and
- A private findings file path in your scratch directory.

**Review charter:** Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong
behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
goal, and whether a simpler shape would), and idiomatic code for the languages involved. Check test changes against the
supplied `.agents/test-authoring.md` rules. Report findings to the named file, most severe first, with the file, the
quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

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
cold-read it with a sub-agent, push records, run `queue block`, and close without notifying). Any material scope
expansion, weakened guarantee, omitted required behavior, or unlisted rule change that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Things the maintainer should know and
genuine follow-ups go into the delivery report as statements.

## Dependencies

None. (Harmless sibling overlaps with no ordering dependency: pending plan `trash-delete-all-snapshot.md` edits
unrelated bulk-delete confirmation handlers in `crates/gui/farhelm-gui/src/trash/dialog.rs`; sibling plan
`chat-backend-diagnostics` has a small overlap near `init_and_fetch` in `crates/farhelm-supervisor/src/launch.rs`;
sibling plan `shared-control-feedback` adds built-in confirmation to plain `components::copy_button`, which this plan's
buttons pick up automatically without any dependency.)

## Done criterion

The goal is achieved when all three draft PRs exist on GitHub in a linear stack, each has passed its validation checks
and `opus` `high` review gate, all six finding files and their `efforts/user-experience-tweaks/INDEX.md` entries are
removed, this plan's `TODO.md` entry is removed in the last code PR, and the latest `## Decisions` entry (if any) is
satisfied. Running the step 11 whole-stack spec-compliance review and user-facing text review, writing and cold-reading
the delivery report (including effort reassessment), delivering, and closing are the executor's closing steps per
`plans/.agents/executing.md`, "Executing one plan", steps 11–12.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```sh
python3 -B scripts/spec-for \
  crates/farhelm-supervisor/src/launch.rs \
  crates/farhelm-supervisor/src/session_hold.rs \
  crates/farhelm-supervisor/src/agent_kind/codex.rs \
  crates/farhelm-supervisor/src/spare_take.rs \
  crates/farhelm-supervisor/src/spare_build.rs \
  crates/farhelm-supervisor/src/checkout_trash.rs \
  crates/farhelm-supervisor/src/service/trash_remover.rs \
  crates/farhelm-supervisor/src/service/core.rs \
  crates/farhelm-supervisor/src/service/notifications.rs \
  crates/farhelm-supervisor/src/service/capture.rs \
  crates/farhelm-proto/src/lib.rs \
  crates/gui/farhelm-gui/src/session_list/restart.rs \
  crates/gui/farhelm-gui/src/session_pane/card.rs \
  crates/gui/farhelm-gui/src/session_pane/header.rs \
  crates/gui/farhelm-gui/src/trash/dialog.rs \
  crates/gui/farhelm-gui/src/trash/listing.rs \
  crates/gui/farhelm-gui/src/rail_notices.rs
```

Affected product parts: `--part session-creation`, `--part harness-codex`, `--part sessions-restart`,
`--part session-view`, `--part checkouts`, `--part checkouts-trash`, `--part notifications-notices`,
`--part session-status-row`.

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-039HR`, `R-BN9KY`, `R-KJ5VF`: Every failed operation surfaces a concrete, true,
  actionable error (including refused Trash Retries and failed ready-checkout folder checks); lossy UTF-8 path displays
  are never acted on; host text is untrusted and token redaction holds without discarding ordinary error evidence;
  **Copy path** behaves identically in Trash and the rail bell.
- `CONTRACT/security.md` `R-07RYQ`: All host-supplied paths, reasons, and errors rendered in the GUI go through
  `HostText` / `HostSentence` escaping and bidi isolation (copied raw on clipboard).
- `INTERNALS.md` `R-48XTJ`, `R-7NVTN`, `R-R73TB`, `R-PKF9T`, `R-STXSN`, `R-ZM4W8`: Exhaustive per-harness dispatch only
  (no `kind ==` or wildcard harness branches in shared code); no new or widened inter-process locks or startup sweeps;
  every errno and exit-status translation across abstraction levels is reasoned case-by-case in a comment at the
  translation; catalog policy lives in the owning helm (supervisor makes no claim that depends on the custom-agent
  catalog); product parts govern observable behavior; persisted preparation state keeps its schema and stage strings.
- `CONTRACT/session-creation.md` `R-6PA0Z`, `R-158VX`, `R-0WZW2`, `R-QD59H`: Program-neutral wording where shells or
  commands can hit the path; missing bare programs and unanswered Codex home probes classify as `Error` naming the
  program, while wrapped command 127 on the actual agent exec stays `Exited`; selector names match each harness.
- `CONTRACT/launch-agent-options.md` `R-ERPMS`: A wrapper that runs without passing `app-server` through still gets told
  so (including when it exits 126 or 127).
- `CONTRACT/process-cleanup.md` `R-CEY1Z`, `crates/farhelm-supervisor/src/launch/CONTRACT.md` `R-HWJTJ`, `R-7W50T`,
  `R-HRGEV`, `R-R2YMX`, `R-9GVWJ`, `R-TP897`, `R-XQKAZ`, `crates/farhelm-supervisor/src/launch/INTERNALS.md` `R-1MYE3`,
  `R-J7NRA`, `R-1N0VC`, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-8SQ2T`, and
  `crates/farhelm-supervisor/src/installation/CONTRACT.md` `R-9JNSR`: Launch errors continue to classify from sentinel
  presence (never exit codes) with OS errno detail preserved; scope-wrapper (`systemd-run`) and macOS login-shell hold
  failures name that step and program without PATH/alias/install-the-agent advice; direct-agent preparation stdout stays
  redirected to stderr/startup notices behind the protocol pre-step (within `R-8SQ2T`'s 40-line cap); wrapped-launch
  `bash -c` semantics, probe/profile/exec order, and token redaction stay unchanged.
- `CONTRACT/harness-codex.md` `R-T7RS3`: Structured Codex launches still probe for `CODEX_HOME`, name the reason and
  what to check on every refusal, never fall back to the login shell's home, and leave no profile or record on refusal.
- `CONTRACT/checkouts.md` `R-HQ05T`, `R-20EX4`, `R-BH3YR`, `R-3FFNQ`, `R-7PAXE`, `R-VVXAA`, `R-DZ855`, `R-P0G71`,
  `R-9MZ90`, `R-T6ZVQ`, `R-TNJT3`, `R-QRFJF`, `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` `R-RY0K3`,
  `R-M9SDT`, `R-E3XBD`, `R-9ZF76`, `R-R11AS`, `R-PY7ND`, and `crates/farhelm-supervisor/src/checkouts/INTERNALS.md`
  `R-N5ZT0`, `R-VSHMY`, `R-HECCG`, `R-P6FAG`, `R-HAR01`, `R-DJWKX`, `R-47P4S`, `R-KK22G`, `R-6CTF7`: Every cache error
  keeps the cache path and never falls back to cloning without the cache; ready-checkout takes never take the cache lock
  (`R-KK22G`), failed fetch never runs a second clone or credential prompt, and moved content is kept; ready-checkout
  literal update line stays intact; failed preparations stay non-restartable (never advise Restart; point to Clone / new
  session) and persist cause-only `detail`; sessions stay kept on hook failure; post-clone command text never enters
  sentinels or logs (`run_preparation_child_process` invariant); lock order, absence of timeout, one fresh-generation
  retry, and silent background work stay unchanged.
- `CONTRACT/sessions-restart.md` `R-3XDE5`, `R-75ND8`, `R-SMPC8`, `R-XAP08`, `CONTRACT/sessions-lifecycle.md` `R-0B625`,
  `R-GAJC1`, `R-2RVX3`, `CONTRACT/session-view.md` `R-CTR2H`, `R-ZW3YM`, `R-2ASCV`,
  `CONTRACT/durability-and-upgrades.md` `R-2DFP2`, `CONTRACT/agent-cli-core.md` `R-CRBR1`, `R-B9YFG`,
  `CONTRACT/notifications-notices.md` `R-C7QWK`, `R-QCJFR`, `R-S25PS`, `CONTRACT/harness-grok.md` `R-FYFY9`, `R-RQBTB`,
  `CONTRACT/harness-cursor.md` `R-HPYP7`, `R-K14V2`, `CONTRACT/harness-custom.md` `R-H4WEE`, `R-X0YPF`,
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-1555T`,
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md` `R-W4EKP`, `R-F9K19`, `R-8J5JV`, `R-RG0ME`,
  `crates/farhelm-supervisor/src/service/capture/CONTRACT.md` `R-CB872`, `R-JWRWJ`, `R-RT1AZ`,
  `crates/farhelm-supervisor/src/service/status/INTERNALS.md` `R-4WRGJ`,
  `crates/farhelm-helm/src/session_list/CONTRACT.md` `R-BW23J`, `crates/farhelm-proto/src/launch/CONTRACT.md` `R-DG88S`,
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-AVV1M`, `R-VVCRW`, and
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` `R-08Z5Q`: Plain Restart stays unavailable without a captured
  conversation and offers/eligibility/timing do not change; GUI Restart-with pointer eligibility comes solely from
  `SessionAvailability` (`R-08Z5Q`); Command, Legacy, shell, old Grok, Cursor, and OpenCode launches do not gain a false
  `Restart with…` pointer; directly integrated agents keep their specialized wording and feedback invitation; recovery
  card actions (`R-2DFP2`), agent CLI restart limits (`R-CRBR1`, `R-B9YFG`), silent-hook eligibility/timing (`R-C7QWK`,
  `R-QCJFR`, `R-1555T`), and longer Restart paragraph help stay unchanged; harness selector names include `"path"` for
  session-file harnesses where the user must enter one.
- `CONTRACT/checkouts-trash.md` `R-QVWQ1`, `R-VBMDN`, `R-HVZFM`, `R-D9SQ8`, `R-3PB60`, `R-WC0GZ`,
  `CONTRACT/notifications-notices.md` `R-C5M3Z`, `R-8P5AM`, `crates/farhelm-helm/src/notices/CONTRACT.md` `R-KFETC`,
  `R-N9SX3`, `crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md` `R-SSM0S`, `R-KVBZ1`, `R-VPEZJ`, `R-93NKP`,
  `R-B6Y33`, `R-W8JGC`, `R-RJ914`, and `crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md` `R-Z0DD1`,
  `R-NB8H4`, `R-EMGAH`, `R-R0SV2`: Permanent deletion stays confined to opened handles without crossing symlinks or
  mounts, never changes permissions or runs timed retries, keeps displayed paths display-only with no deletion
  authority, uses at most two metadata reads per removing row without walking any tree, keeps Trash refusals visible and
  naming the folder's current path (`R-WC0GZ`), preserves session-path guards, Trash confirmation guards, Tab order,
  recurring-notice identity/read state (`R-KFETC`, `R-N9SX3`), and resolved-notice omission.
- `CONTRACT/file-links.md` `R-1JGRX`, `CONTRACT/terminal-links.md` `R-3FK26`, `CONTRACT/desktop-chrome-and-ui.md`
  `R-4J7VJ`, `CONTRACT/keyboard-focus.md` `R-KR9GC`, `R-W4PPP`, `crates/gui/farhelm-gui/INTERNALS.md` `R-SAMRN`,
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-KB6F9`, `R-NJES0`, `R-7KPFS`, `R-BHA03`,
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-J9MZ8`, `R-3K871`, `R-6Z885`, `R-8EQFY`, `R-MGBQ4`,
  `crates/gui/farhelm-gui/src/layers/INTERNALS.md` `R-N5WFK`, `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`
  `R-3N7MJ`, `R-TJJMT`, `R-GV0F6`, `R-BTF02`, and `crates/gui/farhelm-gui/src/session_list/INTERNALS.md` `R-HYK37`,
  `R-BYVTG`, `R-MF0AN`: **Copy path** uses plain `components::copy_button` with label, neighbor-matching help placement,
  and domain-keyed element IDs (`R-SAMRN`), writes through `write_clipboard` with silent clipboard failure, keeps Trash
  and the notices panel open without changing read marks, reads the bell's path only from the window's existing newest
  listing for that connection, preserves keyboard focus recovery, adds stuck rows' `checkout.path` to `layout()`'s
  fingerprint, and never moves rows on copy.

### Must change

Every rule edit below is a routine feature-level or module-contract update that follows directly from the six settled UX
findings (none qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer"). Each edit lands
in the PR whose code changes that behavior:

1. **`R-JNRYZ`** (`crates/farhelm-supervisor/src/launch/CONTRACT.md`, PR 1) — _follows from
   `missing-codex-blamed-on-config-folder.md`._
   - **Current summary clause:**
     `no usable answer refuses the launch through the sentinel, naming the agent, the reason, exit status when available, bounded control-escaped stderr (never stdout) and the probe's advice, and writes no profile and no record (detail).`
   - **Proposed summary clause:**
     `no usable answer refuses the launch through the sentinel, naming the agent or the program that could not be run, the reason, exit status when available and bounded control-escaped stderr (never stdout), then the probe's advice unless the program could not be found or run or the probe exited 126 or 127 (detail), and writes no profile and no record.`
   - **Proposed detail (replacing only the sentence that begins
     ``"The sentinel's text is the error the session shows:"`` and ends ``"set permissions and effort itself)."``; the
     rest of that paragraph stays, including its opening sentence, ``"With an answer, the home is used as reported…"``
     and ``"The shim never falls back to the login shell's home…"``):**
     ``The sentinel's text is the error the session shows. When the probe's program could not be found or run, it names that program (Bash, for a wrapped launch) and what to check, without the configuration folder or the probe's advice. When a probe exits 126 or 127, it says that a command in the launch probably could not be run or found, since a wrapper or script can exit with either code itself, and says what to check (that a wrapper prefix, if used, runs the agent and passes all of its arguments through, that the agent is installed, and any runtime it needs), also without that advice. Every other probe without an answer says that Farhelm could not ask the agent where its configuration folder is and that the session's agent was not started, then gives the probe's advice (Codex's names \``app-server\`,
     says that a wrapper can't ask for input in the terminal here, and points to a custom command that has to set
     permissions and effort itself). Each gives the reason, any observed exit status and bounded control-escaped stderr,
     never stdout.`

2. **`R-3E2NR`** (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`, PR 1) — _follows from
   `missing-codex-blamed-on-config-folder.md`._
   - **Current detail phrase:**
     ``and the advice that ends the launch's error when Codex does not answer, which names \``app-server\``
   - **Proposed detail phrase:**
     ``and the advice that ends the launch's error when Codex or its wrapper ran without answering, which names \``app-server\`
     (R-JNRYZ says which failures leave it out)`

3. **`R-NNCYK`** (`crates/farhelm-supervisor/src/checkouts/CONTRACT.md`, PR 1) — _follows from
   `checkout-wait-leaves-terminal-blank.md`._
   - **Current summary ending:** ``… their output shown as notices, with \``GIT_TERMINAL_PROMPT=0\` (detail).`
   - **Proposed summary addition:**
     `When the cache lock is held, a launch's own preparation first prints one line naming the repository, then waits. Background work waits silently.`
   - **Proposed detail paragraph:**
     `Before blocking on a held cache lock, the shim prints and flushes one line that names the repository, in the terminal or, for a directly integrated agent, as a startup notice. The holder can be another checkout, a background build or cache cleanup, and the line does not claim to know which.`
   - **Enforced by:** Add the new held-cache-lock wait-notice test to `enforced_by`.

4. **`R-1DHJ0`** (`CONTRACT/session-view.md`, PR 2) — _follows from `uncaptured-restart-hides-restart-with.md`._
   - **Proposed summary addition (after the sentence about other reporting terminal agents):**
     `Where Restart with… is offered without a captured conversation (R-0B625), a terminal agent's explanation, whatever its cause, also points to it before Replace (detail).`
   - **Proposed detail paragraph (after `"if that is not what happened"`):**
     `Where Restart with… is offered for a terminal agent without a captured conversation (R-0B625), the explanation says, before Replace, that Restart with… in the Restart menu can reopen the conversation, using the agent's own name for its selector (R-QD59H). This also applies after a tracking skip or a setup reason. A Command, legacy, shell or old Grok launch gets no pointer, and neither does a custom agent whose registration is known to be deleted or to lack resumption. While that registration is unread the pointer stays, as Restart with… does. The pointer changes neither the timing nor whether feedback is invited.`

5. **`R-46TP5`** (`CONTRACT/session-view.md`, PR 2) — _follows from `uncaptured-restart-hides-restart-with.md`._
   - **Proposed detail addition (for an agent type without conversation reporting):**
     `Where Restart with… is still offered for such an agent (R-0B625), the explanation points to it before Replace.`

6. **`R-C34JG`** (`CONTRACT/session-view.md`, PR 2) — _follows from `uncaptured-restart-hides-restart-with.md`._
   - **Proposed summary addition (after `"and refusals also its reason for an ended Grok Build 2.x session."`):**
     `Refusals also give a terminal agent's pointer to Restart with… (R-1DHJ0), except for a custom agent (detail).`
   - **Proposed detail paragraph (after `"Otherwise, a conversation-reporting agent"`):**
     `Where the UI points a terminal agent to Restart with… (R-1DHJ0), the supervisor's refusal does too, before Replace, saying that it is in the app. A custom agent's refusal leaves the pointer out, because only the helm knows whether its registration still supports resumption. General agent instructions do not change.`

7. **`R-S249S`** (`CONTRACT/sessions-restart.md`, PR 2) — _follows from `uncaptured-restart-hides-restart-with.md`._
   - **Current summary clause:** `… refuses Restart (pointing to Replace / Replace with, R-2RVX3), including after …`
   - **Proposed summary clause:**
     `… refuses Restart (pointing to Restart with… where the launch is known to offer it, then to Replace / Replace with, R-2RVX3), including after …`
   - **Proposed detail paragraph (after the first):**
     `An agent launch with a stored resume command can still be restarted on a conversation the user names (R-0B625), so the refusal names Restart with… before Replace, whatever the reason for the missing report (R-1DHJ0, R-C34JG). Command and legacy launches and old Grok get no such pointer. The supervisor cannot see whether a custom agent's registration still supports resumption, so its own refusal leaves the pointer out there.`

8. **`R-TPNTJ`** (`CONTRACT/notifications-notices.md`, PR 2) — _follows from
   `uncaptured-restart-hides-restart-with.md`._
   - **Current summary first sentence:**
     `The silent-hook warning names the agent and its normal report timing and says Restart cannot resume until the report arrives.`
   - **Proposed insertion after it:**
     `For an agent launch other than old Grok it adds that Restart with… can reopen the conversation by its ID.`
   - **Proposed detail sentence (after `"…until that report arrives."`):**
     `For an agent launch with a resume command, other than old Grok, it adds that Restart with… can reopen the conversation if the user has its ID.`

9. **`R-M3446`** (`CONTRACT/checkouts-trash.md`, PR 3) — _follows from `stuck-trash-names-no-real-location.md`._
   - **Current summary:**
     `A failed removal stays listed with reason and time; Retry makes one more attempt through the same checks; no permission changes, other-user removal or timed retry.`
   - **Proposed summary:**
     `A failed removal stays listed with reason, time and the folder's current path on its host, which can be copied; the reason names the file or folder that failed when known. Retry makes one more attempt through the same checks; no permission changes, other-user removal or timed retry.`
   - **Proposed detail (after its first sentence):**
     ``The reason names the failing entry relative to the checkout's folder when the failure belongs to one, mount boundaries included (shortening a deep path from the front so the final name and advice stay intact). The row shows the folder's current path on its host with a copy control, because the folder can have a hidden \``.rm:\`
     name while removal is unfinished.`

10. **`R-2CTJ5`** (`crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md`, PR 3) — _follows from
    `stuck-trash-names-no-real-location.md`._
    - **Summary:** Unchanged.
    - **Proposed detail sentence:**
      `Such an entry's path is for display: it names whichever of the two journaled names is on disk (preferring the hidden name), or the recorded hidden name when neither can be confirmed.`
    - **Enforced by:** Replace `review` with the new refused-resume-rename listing and Retry reply test, followed by
      `review`.

11. **`R-20W3N`** (`CONTRACT/checkouts-trash.md`, PR 3) — _follows from `stuck-trash-names-no-real-location.md`._
    - **Proposed summary:**
      `A trash cleanup failure appears in the rail bell with host, checkout, last size, reason, time and, while unresolved and known from the host's current Trash listing, the folder's current path with a copy control; Retry now and Open Trash use the same confirmation, checks and dialog.`
    - **Proposed detail sentence:**
      `An unresolved notice also shows the folder's current path on its host with a copy control whenever the host's current Trash listing supplies that checkout; resolved notices and notices for an unlisted or disconnected host omit the path.`

12. **`R-T8NVH`** (`CONTRACT/notifications-notices.md`, PR 3) — _follows from `stuck-trash-names-no-real-location.md`._
    - **Proposed summary:**
      `Trash cleanup notices report trashed checkouts whose background cleanup failed, naming host and checkout, space when known, a reason, the folder's current path when unresolved and known (R-20W3N), and retry on restart.`
    - **Proposed detail:** Change `and a short reason, and explains` to
      `, a short reason and the folder's current path when unresolved and known (R-20W3N), and explains`.

13. **`R-N4R0V`** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 3) — _follows from
    `stuck-trash-names-no-real-location.md`._
    - **Current summary:** `The trash cleanup notice's actions go through the Trash dialog's own command and guards.`
    - **Proposed summary:**
      `The trash cleanup notice's Retry now and Open Trash go through the Trash dialog's own command and guards.`
    - **Detail:** Unchanged.

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): **No** — no changes to helm–supervisor messages, framing, hello, streams, or
    `PROTOCOL_VERSION` (`ArchivedCheckout.path` is already carried on the wire).
  - `R-6D400` (terminal and agent host wire): **No** — no changes to `terminal-host` or `agent-host` wire frames,
    adoption/replay, or checkpoints.
  - `R-RDJKN` (release site and web): **No** — no changes to release site, announcements, or feedback endpoints.
  - `R-ZM4W8` (persisted state): **No** — no schema or JSON changes to `helm.db` notices (the bell reads the path from
    the live `trash_snapshot`), and `PreparationState::Failed` keeps its exact schema (`version: 1`, unchanged `stage`
    strings, cause-only `detail`).
  - `R-QMPWJ` (running sessions): **No** — no launch-spec format changes, moved paths, or compatibility breaks for
    running or resumed sessions.
  - `R-C5698` (installer and updater layout): **No** — `session_hold.rs` changes only the error string recorded in the
    launch status file on failed login-shell exec, not bundle layout, locks, or marks.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Wire/protocol/persisted format/default/snapshot fixture: **Yes** — GUI golden images
     (`crates/gui/farhelm-gui/src/goldens/other_dialogs.rs` / `tests/goldens.txt`) may change where stuck-trash rows or
     unresolved notices render; no wire or persisted-format change.
  2. Survives restart / running session after update: **No** — launch failure classification still depends on sentinel
     presence (`R-HWJTJ`), not wording.
  3. Installer/updater/Mac bundle/release site: **No**.
  4. CLI surface agents are taught / what an agent sees in its terminal: **Yes** — foreground checkout preparation
     prints one flushed wait line when the repo-cache lock is held (terminal or direct-agent startup notice per
     `R-20EX4`), and supervisor `NotCaptured` refusals (also surfaced to `farhelm agent restart`) add the
     `Restart with…` pointer for eligible built-in Agent launches. Opened `CONTRACT/checkouts.md`,
     `CONTRACT/session-view.md`, `crates/farhelm-supervisor/src/launch/CONTRACT.md`, and
     `crates/farhelm-supervisor/src/checkouts/CONTRACT.md`.
  5. Outbound connection / credential flow / trust decision / destructive action: **No** — preserves stderr token
     redaction (`R-BN9KY`), keeps post-clone hook text out of sentinels/logs (`run_preparation_child_process`
     invariant), and preserves all Trash deletion confinement, session-path, and confirmation guards (`R-SSM0S`,
     `R-M3446`, `R-HVZFM`, `R-3PB60`).
  6. Per-harness or per-provider branch outside `AGENTS.md` maps: **No** — uses
     `LaunchHarness::conversation_field_name`, `AgentKind::stream_kind`, exhaustive `AgentKind` dispatch for
     custom-agent exclusion, and `HomeProbe` data (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`):** The only new UI control is **Copy path** in
  `trash/dialog.rs` and `rail_notices.rs`, which performs an instantaneous synchronous local clipboard write via plain
  `components::copy_button` (keeping the dialog/panel open, retaining focus, and never moving rows). No async UI
  operation or overlap machinery is added.

### Execution-time review

Before delivery, run the whole-stack spec-compliance review once per `plans/.agents/executing.md`, "Executing one plan",
step 11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up fixes. Any rule change
not listed under `### Must change` above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block at step 10. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
