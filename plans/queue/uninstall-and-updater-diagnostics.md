# Name retained spare checkouts in uninstall, clarify installer results and failures, and show update check causes

Clarify what uninstall leaves in checkout folders, distinguish same-version reinstalls from real updates, make failed
Mac installer runs say honestly whether Farhelm still opens and what to fix next, and surface the concrete cause when a
desktop update check fails.

**Executor effort:** `Medium` — four focused UX fixes across three small, well-isolated PRs touching local and remote
uninstall text (and its GUI uninstall-plan fixture), `farhelm internal install`, `scripts/install.sh`, `updater.rs`,
tests, and three routine contract wording updates, with no protocol, database schema, or GUI layout changes.

Depends on `installer-startup-guidance.md` and `settings-and-ntfy-ux.md` landing on `main` first
(`(after installer-startup-guidance.md, settings-and-ntfy-ux.md)`).

## Checkout

This goal runs inside the checkout the executing session starts in, which must be a checkout of `scode/farhelm`. The
checkout is the nearest Git worktree or Jujutsu workspace containing the executing session's working directory (a `.git`
file counts as well as a `.git` directory or `.jj` directory). That is the innermost checkout; never walk past it to an
enclosing checkout if the nearest one fails.

Before doing anything else — including starting the resume protocol or writing any log — verify that at least one remote
of that nearest checkout points at `scode/farhelm` (comparing host, owner, and repository name across SSH and HTTPS
URLs, with or without `.git`). If it does not, stop immediately, write nothing (the log included), and report that this
goal must be started from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/uninstall-and-updater-diagnostics` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"). The working log is `log.md` in the directory that
command prints (never beside the checkout), and `notes/` beside it holds artifacts for later claimers.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path. If `log.md` already exists or open
`plan/uninstall-and-updater-diagnostics/*` PRs exist on GitHub, read the entire working log, the open PRs, and any
`## Decisions` entries on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative for what was
pushed), and resume from where the previous session left off per `plans/.agents/executing.md`, "Executing one plan",
step 7. If neither `log.md` nor open plan PRs exist, this is a fresh start. Push records before every GitHub-mutating
step per `plans/.agents/outside-files.md`, "When records are pushed", and `plans/.agents/executing.md`, "Executing one
plan", step 9.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the user's instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed when they are likely to finish the work sooner without costing quality,
  at your judgment. Concurrent writers that might otherwise conflict may run in separate Git worktrees or Jujutsu
  workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with
  explicit model and effort where supported, and use `$scode-harness-shellout` when a demanded model is not available as
  a native sub-agent type.
- The per-PR review gate keeps the exact model, effort, and charter demanded under `## Review gate` below
  (`gpt-6.3-astra` at `medium` reasoning effort, no skill), and any scope reassessment runs at your own model and
  effort.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the step 11 whole-stack spec-compliance review, and the step 11 holistic user-facing text
  review on `gemini-4-neon` at `high` effort via Antigravity) are exempt from any delegation restriction and are never
  routed through galaxy-brain.

## Resource watchdog

Right after the resume protocol and before launching any sub-agent, start the `scode-build-goal` resource watchdog so
memory and disk stay monitored for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-uninstall-and-updater-diagnostics-watchdog.json` in the parent
  directory of the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the
  outermost `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take
  its parent directory) — never inside the `plan/uninstall-and-updater-diagnostics` record directory
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the root of the executing checkout, the user's home
  directory, the system temporary directory, the directory holding the watchdog status file, your session's scratch
  directory (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created on another filesystem
  (restarting the sampler with it added; a removed path is measured at its nearest existing parent). Sample every 60
  seconds using the script's default alert levels (a filesystem under 5 GiB free, or under a quarter of its size for
  filesystems smaller than 20 GiB, or under 10% free while also under 20 GiB; memory, including any cgroup limit, under
  10% available while also under 4 GiB).
- **Verification:** Once per session before starting the real monitors, prove the delivery mechanism on fresh throwaway
  status files in your scratch directory with `--interval 5`: confirm a `--synthetic-alert` sampler delivers `ALERT`,
  killing a sampler via the `pid` in its status file reports an exit, and a `--stall-after 2` sampler watched by an
  observer armed first delivers `STALE` within two sample intervals. Stop the throwaway runs afterward.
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
- **Fallback and lifecycle:** If neither mechanism is available or verification fails, record that in `log.md`, run
  `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries (never
  poll on a timer or lengthen the sampling interval). Without `deno`, launches stay paused until `deno` is available.
  Record monitor handles, watched paths, and delivery mechanism in `log.md` and handoff notes. If the status file's
  heartbeat is still fresh when a session starts, stop the earlier session's monitors before starting yours and run
  `check` before the first launch on resume. Stop owned monitors when the run closes (`plans/.agents/executing.md`,
  "Executing one plan", step 12).

## Goal, requirement sources, and acceptance criteria

### Goal

Resolve four verified open findings from `efforts/user-experience-tweaks/`:

1. **Name hidden `.farhelm-spares` folders in local and remote uninstall text
   (`uninstall-hides-spare-repository-copies.md`).**
   - Keep existing retention behavior intact (`R-S2GM6`, `R-YRHPX`, `R-FTFT2`): uninstall does not delete
     `.farhelm-spares` and does not read app settings or look up checkout root paths.
   - Add one concise, plain sentence to both the local `farhelm uninstall` preview and completion report
     (`crates/farhelm/src/uninstall.rs`) and the remote host uninstall plan's kept-data note
     (`crates/farhelm-helm/src/provisioning/plan.rs`) explaining that if managed checkouts were used, hidden
     `.farhelm-spares` folders inside checkout folders stay on disk too and can be deleted by hand after uninstalling.
   - Update `reference_steps` in `crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs` to match the updated kept-data
     note, refreshing and publishing the affected GUI screenshot golden if it changes.
   - Update `docs/install_uninstall.md` (`R-GD5AH`), align `CONTRACT/install-local.md` (`R-S2GM6`, summary and detail)
     and `CONTRACT/hosts-provisioning.md` (`R-D9RM5`, detail), and add a brief factual pointer note in
     `website/docs-notes.d/` so the next docs refresh names `.farhelm-spares` on the website uninstall pages.

2. **Distinguish same-version reinstalls from real updates in the Mac installer
   (`same-version-reinstall-called-update.md`).**
   - Have `farhelm_supervisor::installation::install` (`crates/farhelm-supervisor/src/installation/install.rs`) keep
     `Installed.updated: bool` and add `pub previous: Option<String>`, populated only when the existing installation's
     ownership record was `InstallState::Complete` on entry, its `Versions/installed` passes the existing
     `is_version_folder_name` check, and — when `previous == version` — that version folder's `farhelm` binary was
     intact (`intact == true`). Interrupted-record repairs (`Installing` or `Removing`) and damaged same-version binary
     repairs leave `previous: None` so they never claim the version was already installed.
   - Keep `install-result` in the staging folder unchanged for cross-version compatibility in both directions
     (`R-C9Q55`, `R-19ZMS`, `R-B2P89`): line 1 stays strictly `installed` or `updated` (`updated` for same-version
     reinstalls too), and lines 2+ stay notes. In `crates/farhelm/src/main.rs`, write `done.previous` when present to a
     separate optional `install-previous` file (one line) in the staging folder as a best-effort write (failing to write
     this optional file does not fail an already-succeeded install, `R-0SAFR`), which older `install.sh` scripts ignore
     and older `farhelm` binaries do not write. Update `run_install`'s docstring to describe both files and cite
     `R-C9Q55`.
   - Update `scripts/install.sh` step 8 (Report) to read `install-previous` when present and non-empty single-line (and
     fall back to `install-result` alone otherwise):
     - Same-version reinstall (`updated_installation=1` and `previous == VERSION_NUM`): print
       `Farhelm <version> was already installed. The installer refreshed its files.` (never claiming every app file was
       verified, since `update` replaces `farhelm-desktop`, `Farhelm.icns`, and `Info.plist` without comparing them,
       `R-0SAFR`), and advise quitting and reopening Farhelm only if it is open and still shows an older version (noting
       sessions keep running).
     - Real update/replacement with a known different previous version (`updated_installation=1` and
       `previous != VERSION_NUM`): name both versions using direction-neutral wording that stays true when
       `FARHELM_VERSION` installs an older release (`R-W63AJ`), e.g. `Farhelm <new> is ready (was <old>).`, and word the
       restart advice conditionally
       (`If Farhelm is open, quit and reopen it to finish updating. Your sessions keep running.`).
     - Update with no known previous version (older `farhelm` binary, interrupted-record repair, or damaged-version
       repair): keep `Farhelm <new> is ready.` with the same conditional restart advice.
     - Fresh install: keep existing wording and feedback invitation unchanged. Keep `R-5M9VZ` (`~/Applications` advice),
       `R-1JJ7G` (`~/.local/bin/farhelm uninstall`), and the unsupported-login-shell note from
       `installer-startup-guidance.md` intact across every outcome.
   - Update `docs/install_uninstall.md` (`R-GD5AH`) and `crates/farhelm-supervisor/src/installation/CONTRACT.md`
     (`R-C9Q55`) in the same PR.

3. **Make failed Mac installer runs say honestly whether Farhelm still opens and give actionable advice
   (`failed-install-leaves-user-guessing.md`).**
   - Unify the two `fail` closures in `crates/farhelm-supervisor/src/installation/install.rs` into one small phase-aware
     failure helper with three states (without unreachable legacy-rebuild variants or pre-inspection probes):
     - **`UpdatingIntact`:** used only inside `update()` after inspection found a versioned installation whose ownership
       record was `InstallState::Complete` on entry AND (without changing the update write order in `R-6WB2Y` /
       `R-7G5AM`) it is not the case that `Versions/installed` names the requested version while that version's
       `farhelm` is missing or differs from the download (`intact == false`), up until `RecordComplete` is written.
       Reassures the user conditionally: `If Farhelm opened before, it still does, on the old or the new version.`
       (`R-DGQCS`, `R-0SAFR`).
     - **`BeforeCommit`:** default before inspection, on fresh installs before the bundle is renamed into
       `~/Applications/Farhelm.app`, on interrupted installs/uninstalls (`record.state != InstallState::Complete`), and
       on repairs of a damaged same-version binary (`previous_installed == version && !intact`). Makes **no** claim
       about whether Farhelm opens (`R-0SAFR`, `R-K70VX`) and no false "nothing was changed" claim after leftover
       cleanup or writes, and advises what to do next (`R-T36TS`).
     - **`AfterCommit`:** once the app is durably in place — after `RecordComplete` in `update()`, after the bundle
       rename into `~/Applications/Farhelm.app` in `rebuild()`, and during `prune`, `place_link`, and post-run
       compat-lock release. States clearly that Farhelm is installed at `<app_path>` and only a finishing step failed,
       instead of saying installing the app failed.
   - Derive actionable advice from `io::ErrorKind` without adding a folder argument to every caller (defaulting to the
     app / `~/Applications`, and passing `bin_dir` only from `place_link`):
     - `ErrorKind::StorageFull | ErrorKind::QuotaExceeded`: advise freeing disk space before re-running.
     - `ErrorKind::PermissionDenied`: for `EPERM`
       (`error.raw_os_error() == Some(rustix::io::Errno::PERM.raw_os_error())`) on `~/Applications` or inside
       `Farhelm.app`, advise allowing the terminal under `System Settings > Privacy & Security > App Management` as well
       as checking permissions on the folder (`R-0GZCQ`); for `EACCES` (or non-`EPERM` `PermissionDenied`) and for
       `bin_dir` (`place_link`), advise checking permissions on the named folder without the App Management step. Both
       `PermissionDenied` branches then advise re-running the installer (`R-T36TS`).
     - Otherwise: advise re-running the installer.
     - Keep the internal step label and system error as detail at the end so logs and troubleshooting still have the
       exact evidence.
   - Fix the `std::fs::rename(&dest, &kept)` failure in `place_link` (`install.rs`) so it preserves the `io::Error`
     instead of discarding it and uses the `AfterCommit` wording targeting `bin_dir` (stating the app itself is
     installed and only the Terminal link step failed), while preserving `with_notes` (`R-MKRQ7`, `R-92GS5`). Append
     `installed.notes` to a post-run compat-lock release refusal in the same way, since `install_with_floor` drops
     `installed.notes` there today (`R-YJSNC`).
   - Preserve every typed refusal and special exit status (`BUSY` = 74, `STATE_CHANGED` = 75, `UPGRADE_TOO_OLD` = 76).

4. **Show the cause and next step when a desktop update check fails (`failed-update-check-hides-cause.md`).**
   - Replace the single fixed `"couldn't check get.farhelm.io for the latest release"` string on
     `CheckResult::ProbeFailed` in `crates/farhelm-desktop/src/updater.rs` with a helper (`probe_failure_message`) that
     keeps that opening phrase and classifies probe errors using the repository's concise transport-error pattern
     (matching `ntfy.rs` / `tensorlake/http.rs` without sharing code across crates):
     - **Invalid `FARHELM_DESKTOP_UPDATE_LATEST` override** (marked by a small private typed error in
       `probe_with_latest_override`): keep today's exact unchanged sentence
       `"couldn't check get.farhelm.io for the latest release"` with no added cause (`R-WVX02`, `R-JRNFM`), while the
       log keeps the full error.
     - **HTTP status** (one small private typed status error returned by both `fetch_with_client` for non-2xx and
       `fetch_capped` for HTTP 404, preserving exact `Display` text: `"fetching {url}: HTTP 404"` for 404 and
       `"fetching {url}: HTTP {status}"` with the reason phrase for other non-2xx statuses so `transport_tests.rs`,
       advisories, and highlights keep their exact HTTP-status error text): name HTTP 403 (a proxy or firewall may be
       blocking it), HTTP 407 (check your proxy settings), or other HTTP `<code>` (server returned HTTP `<code>`).
     - **`reqwest::Error`** (calling `.map_err(reqwest::Error::without_url)` in `fetch_with_client` before
       `.with_context(...)` so the log keeps the requested URL while the outer `reqwest::Error` carries no URL; checked
       before `std::io::Error` since a `reqwest::Error`'s source chain can contain an `io::Error`): for `is_builder()`
       (local client-builder failure before any request), say Farhelm couldn't start the request with the bounded cause
       and advise trying again later; for `is_timeout()`, say the request timed out and advise checking your internet
       connection or proxy; for `is_redirect()` (for example a network sign-in page or proxy redirecting `/latest` to an
       `http://` address, which `https_only` refuses), use a fixed cause and never print the source chain, because
       reqwest keeps the refused redirect's URL in a nested `reqwest::Error` that `without_url` does not clear and its
       internal `"builder error: URL scheme is not allowed"` wording is not actionable:
       `"couldn't check get.farhelm.io for the latest release (the request was redirected somewhere Farhelm can't use; a network sign-in page or proxy may be in the way, so check your internet connection or proxy)"`;
       for any other `reqwest::Error` (connect, DNS, TLS, proxy tunnel refusal, body-read errors), build the
       URL-stripped cause chain (walking the sources and removing any ` for url (<url>)` suffix from any nested
       `reqwest::Error` whose `url()` is set so no nested URL can leak either) and advise checking your internet
       connection or proxy (`R-BN9KY`).
     - **Local `std::io::Error` before any request** (checked after `reqwest::Error` via
       `error.downcast_ref::<std::io::Error>()`, covering `fetch_on_worker` failing to start the updater's Tokio
       runtime): say Farhelm couldn't start the request with the bounded cause and advise trying again later (for
       example,
       `"couldn't check get.farhelm.io for the latest release (Farhelm couldn't start the request: <bounded cause>; try again later)"`),
       so a local failure never blames the server (`R-0GZCQ`, `R-BN9KY`).
     - **Anything else** (oversized `/latest` response, malformed UTF-8 / non-tag / prerelease `/latest` body, or any
       other unexpected error): use a fixed sentence that stays truthful without blaming the server when no server
       answer arrived, gives a next step, echoes no raw server text, and never leaks `FARHELM_DESKTOP_UPDATE_LATEST`
       (`R-WVX02`):
       `"couldn't check get.farhelm.io for the latest release (Farhelm got no usable answer; try again later)"`.
   - Extract the 512-character bounding helper from `install_failure_message` (preserving its exact whitespace-to-space
     mapping and suffix/log-pointer budget behavior) and reuse it in `probe_failure_message`.
   - Escape `Activity::Failed(reason)` once with `farhelm_proto::text::escaped` when building `Readout.tooltip` in
     `activity_readout` (`R-07RYQ`) so the sidebar hover and accessible name safely escape external text, while keeping
     `Activity::Failed(reason)` itself unescaped so Settings → App (added by `settings-and-ntfy-ux.md`) escapes it once
     via `HostText` with no `<U+003C>U+` double-escaping. Leave Settings → App rendering and tests to
     `settings-and-ntfy-ux.md` (do not edit `crates/gui/farhelm-gui/src/settings/app.rs`). Update `readout_help`'s
     docstring in `crates/gui/farhelm-gui/src/update_readout/view.rs` so it no longer states
     `"The words are the updater's own"`.

### Decisions already made

- **Scope and effort discipline:** Address the four verified open findings above; do not reopen the eight findings from
  the same batch already fixed on `main` in #7012 (`linux-uninstall-names-missing-menu`,
  `uninstall-plan-says-agent-hosts`, `uninstall-refusal-doubles-title-quotes`,
  `uninstall-silent-while-stopping-supervisor`, `uninstall-dry-run-reads-like-removal`,
  `open-app-uninstall-refusal-unclear`, `installer-intel-mac-refusal-unclear`,
  `startup-alert-advises-developer-setting`).
- **Retain spares, never delete them during uninstall:** Deleting `.farhelm-spares` during uninstall is outside the
  `user-experience-tweaks` effort scope and contradicts `R-S2GM6` / `R-YRHPX`. Mention hidden `.farhelm-spares` folders
  in checkout folders without reading app settings or looking up checkout paths. Leave the post-removal notice hover
  (`R-8E8F5`) unchanged; the confirmation dialog already names `.farhelm-spares`.
- **No-workhorse mode and review gate:** Explicit no-workhorse mode, with Option 4 (single fresh-context agent with the
  general charter on `gpt-6.3-astra` at `medium` reasoning effort, no skill) as the per-PR review gate.
- **Effort brief and docs boundaries:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md`
  untouched (do not edit `Status:`, direction, decisions, `## Review of ...`, or add new TODOs); reassess the effort in
  the delivery report. Update `docs/install_uninstall.md` per `R-GD5AH`, do not edit user-facing docs pages under
  `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"),
  and add a brief factual pointer note in `website/docs-notes.d/` in PR 1 so the next docs refresh updates the website
  uninstall pages to name `.farhelm-spares`.

### Acceptance criteria

1. Both local `farhelm uninstall` (preview and completion in `crates/farhelm/src/uninstall.rs`) and remote host
   uninstall plans (`crates/farhelm-helm/src/provisioning/plan.rs`) mention that if managed checkouts were used, hidden
   `.farhelm-spares` folders inside checkout folders stay on disk too and can be deleted by hand after uninstalling,
   without deleting them or reading checkout settings. `crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs`
   (`reference_steps`, plus any affected GUI screenshot golden), `docs/install_uninstall.md`,
   `CONTRACT/install-local.md` (`R-S2GM6`, summary and detail), `CONTRACT/hosts-provisioning.md` (`R-D9RM5`, detail),
   and a factual pointer note in `website/docs-notes.d/` are updated in PR 1.
2. `farhelm internal install` keeps line 1 of `install-result` strictly `installed` or `updated` (`updated` for
   same-version reinstalls too) and writes `install-previous` (best-effort) only when the existing installation was
   `Complete` on entry, `Versions/installed` passes `is_version_folder_name`, and (for a same-version run) its `farhelm`
   binary was intact. `scripts/install.sh` prints tailored closing messages for same-version reinstalls ("was already
   installed. The installer refreshed its files."), different-version updates/replacements ("is ready (was <old>)."),
   generic updates, and fresh installs while staying compatible in both directions (older `farhelm` without
   `install-previous` and older `install.sh` reading only `install-result` line 1), keeping `~/Applications` advice
   (`R-5M9VZ`), `~/.local/bin/farhelm uninstall` (`R-1JJ7G`), and the unsupported-login-shell note from
   `installer-startup-guidance.md` intact. `docs/install_uninstall.md` and `R-C9Q55`
   (`crates/farhelm-supervisor/src/installation/CONTRACT.md`) are updated in PR 2.
3. `crates/farhelm-supervisor/src/installation/install.rs` formats install failures through one helper that:
   - reassures `"If Farhelm opened before, it still does, on the old or the new version."` ONLY when `update()`
     inspected a versioned installation whose record was `Complete` on entry and whose `Versions/installed` is not a
     damaged same-version binary, before `RecordComplete`;
   - makes no claim about whether Farhelm opens (and no false "nothing was changed" claim) on pre-inspection failures,
     fresh installs before bundle rename, interrupted installs/uninstalls (`Installing`/`Removing`), or damaged
     same-version repairs;
   - states Farhelm is installed and a finishing step failed after `RecordComplete` (update), after bundle rename into
     `~/Applications/Farhelm.app` (fresh install), and during `prune`, `place_link`, and compat-lock release;
   - gives disk-space advice on `StorageFull`/`QuotaExceeded`, App Management + folder-permission advice on `EPERM` for
     `~/Applications`/`Farhelm.app`, and folder-permission advice (without App Management) on `EACCES` and `bin_dir`,
     each followed by advising to re-run the installer (`R-T36TS`), with the step label and OS error at the end;
   - preserves the OS error and post-commit wording on `place_link` rename failure while keeping `with_notes`
     (`R-MKRQ7`, `R-92GS5`), and appends `installed.notes` on a compat-lock release failure (`R-YJSNC`); and leaves
     `BUSY` (74), `STATE_CHANGED` (75), and `UPGRADE_TOO_OLD` (76) unchanged.
4. `crates/farhelm-desktop/src/updater.rs` formats `CheckResult::ProbeFailed` with the opening phrase plus a concise,
   bounded cause covering HTTP 403/407 and other HTTP statuses (404 included, preserving exact `HTTP 404` vs
   `HTTP <status> <reason>` `Display` text), local client-builder and runtime-start `std::io::Error` failures before a
   request (`Farhelm couldn't start the request: <bounded cause>; try again later`), request timeouts, a fixed redirect
   message that shows no URL, URL-stripped `reqwest::Error` transport causes (stripping any nested `reqwest::Error` URLs
   as well as the outer error) with connection/proxy advice, and a fixed no-usable-answer message
   (`Farhelm got no usable answer; try again later`) for oversized/malformed `/latest` responses or other unexpected
   errors — while an invalid `FARHELM_DESKTOP_UPDATE_LATEST` override yields exactly
   `"couldn't check get.farhelm.io for the latest release"` with no added cause (`R-WVX02`). Untrusted text is escaped
   once in `Readout.tooltip` via `farhelm_proto::text::escaped` (`R-07RYQ`) while `Activity::Failed(reason)` stays
   unescaped for Settings → App, and `crates/farhelm-desktop/src/updater/CONTRACT.md` adds `"crates/farhelm-proto"` to
   its manifest `depends`. The three-day automatic probe-failure streak (`R-2M1X2`, `R-8J0G9`) is unchanged.
5. Focused unit and integration tests cover every new branch in `crates/farhelm/src/uninstall.rs`,
   `crates/farhelm-helm/src/provisioning.rs`, `crates/farhelm-supervisor/src/installation/install/tests.rs` (including
   failures over `Removing`, damaged same-version binary, before inspection, and compat-lock release after a foreign
   file was kept), `scripts/test-install-sh.sh` (testing both cross-version directions of
   `install-result`/`install-previous`), and `crates/farhelm-desktop/src/updater.rs` (including invalid
   `FARHELM_DESKTOP_UPDATE_LATEST` override, HTTP 403/407/404/500, local runtime-start `std::io::Error` with no
   `reqwest::Error`, timeout, a refused redirect with a nested target URL yielding the fixed redirect sentence with no
   URL, URL-stripped transport errors including nested `reqwest::Error` URLs, no-usable-answer fallback, 512-char bound,
   hover escaping, and unescaped `Activity::Failed`).
6. Each PR removes the finding file(s) it resolves from `efforts/user-experience-tweaks/` and their matching bullets
   (and updates the section count) in `efforts/user-experience-tweaks/INDEX.md`; the last code PR removes this plan's
   `TODO.md` entry; each PR adds a changelog fragment under `releasing/changelog.d/`.

## Implementation outline and requirement sources

### Requirement sources

- **User request and triage decisions:** Resolve the four verified open `user-experience-tweaks` findings above in
  focused, clean PRs, following `product-council/PRINCIPLES.md`, explicit no-workhorse mode, and the `gpt-6.3-astra`
  `medium` per-PR review gate.
- **Binding repository constraints:** See `## Spec compliance` below (`### Must honor` and `### Must change`), plus
  `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"), `.agents/test-evidence.md`,
  `.agents/validation.md`, `.agents/test-authoring.md`, `website/AGENTS.md` ("Regular changes do not edit docs pages"),
  and `efforts/AGENTS.md` ("Reassessment").
- **Planner-proposed implementation choices:** Three-PR stack, `Installed.previous: Option<String>` with an optional
  `install-previous` staging file keeping `install-result` line 1 strictly `installed`/`updated`, a three-state failure
  helper (`BeforeCommit`, `UpdatingIntact`, `AfterCommit`) in `install.rs`, private `HttpStatusError` and
  `InvalidLatestOverride` types plus URL-stripped `reqwest::Error` and pre-request `std::io::Error` classification in
  `updater.rs`, and destination-based escaping in `activity_readout` so sidebar hover and Settings → App each escape
  once.

### Existing mechanisms to reuse

- **`ProvisioningPlan::steps` (`kept`) and `uninstall.rs` preview/report:** Extend the existing retained-data sentences
  directly rather than adding any settings read or remote inspection field.
- **`install-result` handoff file and `is_version_folder_name` (`install.rs`, `main.rs`, `install.sh`):** Keep line 1 of
  `install-result` strictly `installed` or `updated`, validate `previous` with the existing `is_version_folder_name` in
  `install.rs`, and pass `previous` in a separate optional `install-previous` staging file (`R-C9Q55`, `R-AZEA4`).
- **`StepHook` in `install.rs`:** Inject `io::Error` failures (`StorageFull`, `PermissionDenied`, `EPERM`, `EACCES`)
  through the existing `StepHook` in tests without adding a new fault-injection seam.
- **`install_failure_message` and `farhelm_proto::text::escaped` (`updater.rs`):** Extract and share the 512-character
  whitespace-to-space bounding helper between `install_failure_message` and `probe_failure_message`, follow the
  URL-stripped `reqwest::Error` pattern from `crates/farhelm-helm/src/ntfy.rs` / `tensorlake/http.rs` locally without
  cross-crate coupling, and reuse `farhelm_proto::text::escaped` (`R-07RYQ`) in `activity_readout`.

### Planned PR stack (3 PRs)

1. **PR 1: `plan/uninstall-and-updater-diagnostics/01-uninstall-spares-note`** — _Name hidden `.farhelm-spares` folders
   in local and remote uninstall output_
   - `crates/farhelm/src/uninstall.rs`: add one concise sentence to both the preview and the completion report noting
     that if managed checkouts were used, hidden `.farhelm-spares` folders inside checkout folders stay on disk too and
     can be deleted by hand after uninstalling; update/add unit tests pinning both preview and completion output.
   - `crates/farhelm-helm/src/provisioning/plan.rs` and `crates/farhelm-helm/src/provisioning.rs`: add the same concise
     `.farhelm-spares` sentence to `ProvisioningPlan::steps`'s `kept` note and pin it in
     `uninstall_plans_the_removals_and_names_the_kept_data` (or a sibling test).
   - `crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs`: update `reference_steps`'s `kept` note to match the helm's
     updated wording, and update/publish any affected GUI screenshot golden (`scripts/check-gui-goldens.py --update` and
     `scripts/gui-goldens.py publish`, inspecting the changed image) per `plans/AGENTS.md`, "Trivial fixes go in the
     work, not the report".
   - `docs/install_uninstall.md`: mention hidden `.farhelm-spares` folders inside checkout folders in the retained-data
     paragraph (`R-GD5AH`).
   - `website/docs-notes.d/`: add a brief factual pointer note (facts and pointers only, never draft copy) noting that
     the website uninstall docs should name hidden `.farhelm-spares` folders in checkout folders on the next docs
     refresh.
   - Spec updates: update `R-S2GM6` (`CONTRACT/install-local.md`, both summary and detail, plus `enforced_by` if a
     sibling test is added) and `R-D9RM5` (`CONTRACT/hosts-provisioning.md`, detail, plus `enforced_by` if a sibling
     test is added) per `### Must change` below.
   - Bookkeeping: remove `efforts/user-experience-tweaks/uninstall-hides-spare-repository-copies.md`, remove its entry
     and decrement the `Installation and updates` count in `efforts/user-experience-tweaks/INDEX.md`, and add a
     changelog fragment under `releasing/changelog.d/`.

2. **PR 2: `plan/uninstall-and-updater-diagnostics/02-installer-outcome-and-failures`** — _Distinguish same-version
   reinstalls and improve failed Mac installer diagnostics_
   - `crates/farhelm-supervisor/src/installation/install.rs`:
     - Keep `Installed.updated: bool` and add `pub previous: Option<String>`. Populate `previous` only when `update()`
       ran over a versioned installation whose ownership record was `InstallState::Complete` on entry, whose
       `Versions/installed` passes the existing `is_version_folder_name` check, and (when `previous == version`) whose
       existing version folder had `intact == true`. Interrupted-record repairs and damaged same-version repairs return
       `previous: None`.
     - Replace the duplicate `fail` closures in `install_with_floor` and `Context::fail` with one small phase-aware
       failure helper (`BeforeCommit`, `UpdatingIntact`, `AfterCommit`) taking an optional folder override (defaulting
       to the app / `~/Applications`; only `place_link` passes `bin_dir`), a step label, and an `io::Error` (or
       displayable error):
       - `UpdatingIntact` (only inside `update()` when `record.state == InstallState::Complete` on entry AND it is
         established without reordering writes that it is not a damaged same-version binary, up until `RecordComplete`
         is written): reassures `"If Farhelm opened before, it still does, on the old or the new version."`.
       - `BeforeCommit` (pre-inspection failures, fresh installs before bundle rename, interrupted installs/uninstalls,
         and damaged same-version repairs): makes no claim about whether Farhelm opens and no false "nothing was
         changed" claim.
       - `AfterCommit` (after `RecordComplete` in `update()`, after the bundle rename into `~/Applications/Farhelm.app`
         in `rebuild()`, and during `prune`, `place_link`, and post-run compat-lock release): states that Farhelm is
         installed at `<app_path>` and only a finishing step failed. A compat-lock release failure after a successful
         run appends `installed.notes` to the refusal's advice, just as `place_link`'s `with_notes` does (`R-YJSNC`).
       - Inspect `io::ErrorKind`: `StorageFull | QuotaExceeded` advises freeing disk space before re-running;
         `PermissionDenied` with `raw_os_error() == Some(rustix::io::Errno::PERM.raw_os_error())` on `~/Applications` /
         `Farhelm.app` advises allowing the terminal under `System Settings > Privacy & Security > App Management` as
         well as checking folder permissions, while `EACCES` (or non-`EPERM` `PermissionDenied`) and `bin_dir` advise
         checking folder permissions without the App Management step; every branch ends by advising to re-run the
         installer (`R-T36TS`). Keep the step label and OS error at the end.
     - Update `place_link`'s `std::fs::rename(&dest, &kept)` error path so it preserves the `io::Error`, uses the
       `AfterCommit` helper targeting `bin_dir` (stating the app itself is installed and only the Terminal link step
       failed), and keeps `with_notes` (`R-MKRQ7`, `R-92GS5`).
   - `crates/farhelm-supervisor/src/installation/install/tests.rs`: update existing `Installed` assertions and add
     focused tests (reusing `StepHook`) for `previous` on fresh / different-version update / intact same-version
     reinstall / truncated-binary repair / interrupted-record repair, `UpdatingIntact` conditional reassurance, no
     "still opens" claim on a `Removing` record, on a damaged same-version binary, on a fresh install, or before
     inspection, `AfterCommit` wording (after `RecordComplete`, after fresh-install bundle rename, during `prune` and
     `place_link`), disk-full advice, `EPERM` App Management vs `EACCES` / `bin_dir` permission advice (each naming
     re-running the installer), `place_link` rename error reporting the OS cause with preserved notes, and a compat-lock
     release failure after a foreign file was renamed still reporting that file.
   - `crates/farhelm/src/main.rs`: keep `run_install` writing strictly `installed` or `updated` on line 1 of
     `install-result` (and notes on lines 2+); when `done.previous` is `Some(prev)`, write `prev` plus newline to
     `install-previous` in `args.staging` as a best-effort write so a write error on that optional file does not fail an
     already-succeeded install (`R-0SAFR`). Update `run_install`'s docstring to describe both files and cite `R-C9Q55`.
   - `scripts/install.sh`: read optional `install-previous` (ignoring absent, empty, or multi-line content) and print
     the tailored closing lines for same-version reinstall
     (`Farhelm <version> was already installed. The installer refreshed its files.` + conditional reopen advice if still
     showing an older version), different-version update/replacement (`Farhelm <new> is ready (was <old>).` +
     conditional reopen advice), plain update (`Farhelm <new> is ready.` + conditional reopen advice), and fresh
     install, keeping `R-5M9VZ`, `R-1JJ7G`, and the unsupported-login-shell note from `installer-startup-guidance.md`
     intact. Update the comment above the locked hand-over that currently says the script reads the outcome from two
     files (`install-previous` makes an optional third).
   - `scripts/test-install-sh.sh`: update the same-release update check, the new-release update check, and
     `assert_closing_message_contract` update case, verify truncated-version repair still reports a plain update/ready
     outcome, and test BOTH cross-version directions: (a) an older `farhelm` writing only `install-result` (`updated`,
     no `install-previous`), and (b) line 1 of `install-result` staying strictly `updated` for both a real update and a
     same-version reinstall. Update the matching `.agents/validation.md` entry if needed per `AGENTS.md`, "Tests and
     validation".
   - `docs/install_uninstall.md`: add one short sentence under `Installation and updates` noting that re-running the
     installer when already on that version refreshes the installed files (`R-GD5AH`).
   - Spec update: update `R-C9Q55` (`crates/farhelm-supervisor/src/installation/CONTRACT.md`, summary, detail, and
     `enforced_by`) per `### Must change` below.
   - Bookkeeping: remove `efforts/user-experience-tweaks/same-version-reinstall-called-update.md` and
     `efforts/user-experience-tweaks/failed-install-leaves-user-guessing.md`, remove their entries and update the
     `Installation and updates` count in `efforts/user-experience-tweaks/INDEX.md`, and add a changelog fragment under
     `releasing/changelog.d/`.

3. **PR 3: `plan/uninstall-and-updater-diagnostics/03-updater-probe-failure-cause`** — _Include cause and next step on
   failed desktop update checks_
   - `crates/farhelm-desktop/src/updater.rs`:
     - Add a small private `HttpStatusError` returned by both `fetch_with_client` for non-2xx statuses and
       `fetch_capped` for HTTP 404, preserving exact `Display` text (`"fetching {url}: HTTP 404"` for 404 and
       `"fetching {url}: HTTP {status}"` with the reason phrase for other non-2xx statuses so `transport_tests.rs`,
       advisories, and highlights keep their exact HTTP-status error text).
     - In `fetch_with_client`, strip URLs from `reqwest::Error` via `.map_err(reqwest::Error::without_url)` before
       `.with_context(|| format!("fetching {url}"))` so the log keeps the requested URL while the outer `reqwest::Error`
       carries no URL (`probe_failure_message` handles `is_redirect()` with a fixed sentence without the source chain
       and strips any nested `reqwest::Error` URL when formatting other chains).
     - Add a small private `InvalidLatestOverride` error in `probe_with_latest_override` so `probe_failure_message`
       recognizes an invalid `FARHELM_DESKTOP_UPDATE_LATEST` override and returns the exact unchanged
       `"couldn't check get.farhelm.io for the latest release"` with no added cause (`R-WVX02`).
     - Add `probe_failure_message`, called from `CheckResult::ProbeFailed` in `Engine::check_and_install`, classifying:
       (1) `InvalidLatestOverride` -> unchanged fixed sentence; (2) `HttpStatusError` -> HTTP 403 proxy/firewall hint,
       HTTP 407 proxy settings hint, other HTTP `<code>`; (3) `reqwest::Error` (checked before `std::io::Error`) ->
       `is_builder()` local-start hint with bounded cause, `is_timeout()` timeout hint, `is_redirect()` fixed redirect
       sentence with no source chain, or URL-stripped cause chain (removing ` for url (<url>)` from any nested
       `reqwest::Error` whose `url()` is set) with connection/proxy hint; (4) `std::io::Error` via `downcast_ref`
       (runtime-start failure before any request) ->
       `"couldn't check get.farhelm.io for the latest release (Farhelm couldn't start the request: <bounded cause>; try again later)"`;
       (5) anything else (oversized or malformed `/latest` answer, or any other unexpected error) -> fixed
       no-usable-answer sentence
       (`"couldn't check get.farhelm.io for the latest release (Farhelm got no usable answer; try again later)"`) with
       no echoed server text.
     - Extract the 512-character whitespace-to-space bounding helper from `install_failure_message` (preserving its
       exact behavior and suffix budget) and share it with `probe_failure_message`.
     - Escape `Activity::Failed(reason)` with `farhelm_proto::text::escaped` when formatting `Readout.tooltip` in
       `activity_readout` (`R-07RYQ`) while keeping `Activity::Failed(reason)` unescaped for Settings → App (no edit to
       `crates/gui/farhelm-gui/src/settings/app.rs`).
     - Add focused unit tests in `crates/farhelm-desktop/src/updater.rs` (and `transport_tests.rs` where loopback
       timeout/refused-connect/DNS/status checks add value) covering `InvalidLatestOverride` yielding exact unchanged
       wording (`R-WVX02`), HTTP 403/407/404/500, local runtime-start `std::io::Error` with no `reqwest::Error`,
       timeout, a refused redirect (e.g. a loopback client with `redirect::Policy::limited(0)` or a custom redirect
       policy returning `attempt.error(...)` containing a target URL) yielding the exact fixed redirect sentence with no
       URL, URL-stripped transport errors (verifying no request URL or nested `reqwest::Error` URL leaks),
       no-usable-answer fallback (verifying neither an oversized/malformed `/latest` nor a non-request fallback blames
       the server), 512-char bounding, hover escaping, and unescaped `Activity::Failed`.
   - `crates/gui/farhelm-gui/src/update_readout/view.rs`: update `readout_help`'s docstring so it no longer states
     `"The words are the updater's own"` (noting the updater escapes any external transport cause before it reaches
     `readout_help`).
   - `crates/farhelm-desktop/src/updater/CONTRACT.md`: add `"crates/farhelm-proto"` to the manifest's `depends`, because
     `activity_readout` in `updater.rs` now uses `farhelm_proto::text::escaped`. No rule text changes.
   - Bookkeeping: remove `efforts/user-experience-tweaks/failed-update-check-hides-cause.md`, remove its entry and
     update the `Installation and updates` count in `efforts/user-experience-tweaks/INDEX.md`, remove this plan's entry
     from `TODO.md`, and add a changelog fragment under `releasing/changelog.d/`.

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and the applicable entries in
`.agents/validation.md` (recording runtime tests via `python3 scripts/record-test-run.py`, using boats or the SSH test
worker when `cargo xtask records settings` assigns them per `plans/.agents/outside-files.md`, "The maintainer's
settings"):

- **PR 1:** focused tests in `farhelm` (`uninstall`), `farhelm-helm` (`provisioning`), and `farhelm-gui`
  (`hosts::uninstall`), GUI golden check/publish (`scripts/check-gui-goldens.py`) for the updated `reference_steps`,
  `cargo clippy` on touched crates, `python -B scripts/check-test-sleeps.py` (`docs/test-sleep-check.md`),
  `python3 -B scripts/spec-for check`, `dprint check` on edited Markdown files, and
  `python3 releasing/check-changelog.py format`.
- **PR 2:** focused tests in `farhelm-supervisor` (`installation::install`), build `farhelm` and run
  `scripts/test-install-sh.sh --farhelm <path>` through `scripts/record-test-run.py`, `cargo clippy` on touched crates,
  `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`, `dprint check`, and
  `python3 releasing/check-changelog.py format`.
- **PR 3:** focused tests in `farhelm-desktop` (`updater`, including `transport_tests`) and `farhelm-gui`
  (`update_readout`), `cargo clippy` on touched crates, `python -B scripts/check-test-sleeps.py`,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`, `dprint check`, and
  `python3 releasing/check-changelog.py format`.

## Scope reassessment

Before implementing a substantial departure from the outline above, run one fresh-context review at your own model and
effort with the charter below, writing findings to a private file in your scratch directory. Supply the original
request, settled decisions, this outline, the current diff, and the proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A new parser, installation registry, recovery protocol,
compatibility layer, duplicate mechanism, or unplanned generalization signals such a departure. Repeated corrective
reviews of the same component also require reassessing its necessity before another repair round. A close
reuse-versus-duplication call that stays within agreed scope is a routine fork: decide it after reassessment and log it
as `DECISION`. If you delegate bounded same-model units, leave unapproved new mechanisms out of their task and report
any discovered dependency instead of building it silently.

Charter for scope reassessment:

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

- Build a linear stack of draft PRs using the `jjstack` skill on top of the step-6 base (`main@origin`, or this plan's
  own open PRs on resume; never stack on another plan's PRs and never rebase onto `main@origin` mid-stack or before
  delivery, per `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/uninstall-and-updater-diagnostics/01-uninstall-spares-note`,
  `plan/uninstall-and-updater-diagnostics/02-installer-outcome-and-failures`, and
  `plan/uninstall-and-updater-diagnostics/03-updater-probe-failure-cause`.
- Keep all PRs as drafts; never mark ready and never merge.
- Restructure an earlier PR in place rather than stacking a fixup PR on top if a review or check finds a defect in it.
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for commit messages, PR titles, and fragments.

## Review gate

Before finishing each PR, delegate a fresh-context code review of that PR's changes to a single reviewer explicitly on
**`gpt-6.3-astra` at `medium` reasoning effort** (Option 4: general charter, no skill; launched natively if
`gpt-6.3-astra` is available natively, otherwise through `$scode-harness-shellout`). The review prompt must carry the
checkout root (filled in at run time), the commit range or bookmark to review, the relevant acceptance criteria from
this goal, the private findings file path in your scratch directory, and this full charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named findings file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
> state.

Address every valid finding in the owning PR before moving on. Per `plans/.agents/executing.md`, "Executing one plan",
step 8, do not run a spec-compliance review or a user-facing text review per PR; run the whole-stack spec-compliance
review once at step 11, followed by one holistic user-facing text review on `gemini-4-neon` at `high` effort via
Antigravity per `.agents/user-facing-text-review.md` over `<stack-base>..<stack-tip>` because this stack changes
user-visible wording.

## Decision logging and unattended fallback

- Log consequential implementation choices in `log.md` with a scannable `DECISION` label and the alternatives
  considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation, not even
  an optional question or offer. Decide routine implementation forks within the agreed scope and log them as `DECISION`.
- If you hit a genuine blocker — such as a material scope expansion, weakened guarantee, omitted required behavior, or
  an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
  maintainer" — push all consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step 10.
  Things the maintainer should know and possible follow-ups belong in the delivery report, not as questions or blocks.

## Dependencies

Depends on `installer-startup-guidance.md` (`scripts/install.sh` step 8 Report, `scripts/test-install-sh.sh`, and
`docs/install_uninstall.md`) and `settings-and-ntfy-ux.md` (`crates/farhelm-desktop/src/updater.rs` and
`Activity::Failed(reason)` display in Settings → App).

## Done criterion

This goal is done when all three PRs in the linear stack exist as open draft PRs and have passed their `gpt-6.3-astra`
(`medium`) review gate, all four kept findings (`uninstall-hides-spare-repository-copies.md`,
`same-version-reinstall-called-update.md`, `failed-install-leaves-user-guessing.md`,
`failed-update-check-hides-cause.md`) are removed from `efforts/user-experience-tweaks/` and its `INDEX.md`, this plan's
entry is removed from `TODO.md` in PR 3, and the latest `## Decisions` entry (if any) is satisfied. Delivering the
report is the executor's closing step (`plans/.agents/executing.md`, "Executing one plan", step 11), not part of the
goal.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```sh
python3 -B scripts/spec-for crates/farhelm/src/uninstall.rs crates/farhelm-helm/src/provisioning/plan.rs crates/farhelm-helm/src/provisioning.rs crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs crates/farhelm-supervisor/src/installation/install.rs crates/farhelm-supervisor/src/installation/install/tests.rs crates/farhelm/src/main.rs scripts/install.sh scripts/test-install-sh.sh docs/install_uninstall.md crates/farhelm-desktop/src/updater.rs crates/farhelm-desktop/src/updater/transport_tests.rs crates/gui/farhelm-gui/src/update_readout/view.rs CONTRACT/install-local.md CONTRACT/hosts-provisioning.md crates/farhelm-supervisor/src/installation/CONTRACT.md crates/farhelm-desktop/src/updater/CONTRACT.md
python3 -B scripts/spec-for --part install-local
python3 -B scripts/spec-for --part hosts-provisioning
python3 -B scripts/spec-for --part app-updates
```

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-DCCV6`, `R-BN9KY`: every failed operation surfaces a concrete, actionable, truthful
  error (reassuring that Farhelm opens only conditionally when established, keeping macOS App Management advice on
  `EPERM`); no recovery machinery is added for a full disk or filesystem errors; untrusted text is sanitized and bounded
  while ordinary transport and OS I/O error evidence is kept.
- `INTERNALS.md` `R-7NVTN`, `R-CH45P`, `R-R73TB` and `CONTRACT/checkouts.md` `R-YM25R`: no new sweep is added, error
  kinds and HTTP statuses are mapped to advice case by case with the reasoning recorded there, spares stay in
  `<checkout root>/.farhelm-spares/<owner>/<repository>`, and uninstall deletes no spares.
- `CONTRACT/security.md` `R-07RYQ`: untrusted or external text reaching the UI (including transport diagnostics in
  update-check failures) has control, invisible, and direction-changing characters escaped once per presentation surface
  without double-escaping.
- `CONTRACT/install-local.md` `R-S2GM6`, `R-YRHPX`, `R-E9EEE`, `R-FTFT2`, `R-P7V02`: uninstall keeps spares and user
  data, has no purge, never claims to erase all traces, stays a file operation without looking up checkout folders, and
  shows retained data before confirmation.
- `CONTRACT/install-local.md` `R-5M9VZ`, `R-1JJ7G`: the Mac installer's closing report keeps the `~/Applications`
  location advice and `~/.local/bin/farhelm uninstall` command across fresh, update, and same-version outcomes.
- `CONTRACT/install-local.md` `R-B2P89`, `R-19ZMS`, `R-DGQCS`, `R-T36TS`, `R-0SAFR`, `R-FZMJ6`: any published release
  (including prereleases via `FARHELM_VERSION` with an older script) reports an update and says to quit and reopen; no
  message reports a check, repair, or working app that the run did not establish; a partway failure names the command
  that finishes it, including after the app is installed.
- `CONTRACT/install-local.md` `R-YJSNC`, `R-GD5AH`, `R-C7RX7`: notes about kept foreign files survive every refusal
  (including post-run compat-lock release failures), and `docs/install_uninstall.md` stays updated in the same PR in
  user-facing terms.
- `CONTRACT/hosts-provisioning.md` `R-D9RM5`, `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-SX9JE`, `R-GR876`,
  `R-3ZEX9`, `R-7YS6V`, and `crates/farhelm-helm/src/provisioning/INTERNALS.md` `R-PTQC6`: the kept-data note stays
  outside the numbered steps, the helm supplies the wording, no new inspected or frozen fact enters the uninstall plan,
  and local and remote uninstall keep separate behavior.
- `CONTRACT/app-updates.md` `R-2M1X2`, `R-68QRQ`, `R-M0TFZ`, `R-C5R6A`, `R-CY56F`,
  `crates/gui/farhelm-gui/src/desktop/CONTRACT.md` `R-J3YS3`, and `crates/gui/farhelm-gui/src/desktop/INTERNALS.md`
  `R-X71FE`, `R-YCZ4C`, `R-VG59V`: automatic probe failures keep the exact three-day streak rules, a failed advisory
  download keeps the last verified information, Check failed stays until dismissed or the next check starts,
  nonqualifying automatic failures never replace a retained failure's reason, hover help stays a pure function carrying
  the reason, and a failed user check still names a waiting update.
- `SHARED/mac-bundle-layout.md` `R-82WNQ`, `R-4KNT1`, `R-83D64`, `R-4WWXP`, `R-4ZYPQ`, `R-W63AJ`, `R-HBK4S` and
  `SHARED/updater-installer.md` `R-92E25`, `R-EET3F`, `R-S32AJ`, `R-ZM85R`, `R-2MV73`, `R-YSM2V`, `R-EZ49S`, `R-F6CA5`,
  `R-3BARK`, `R-YYY18`, `R-G364H`, `R-MF6M5`, `R-NS21G`: layout, version order, ownership record states, refusal order,
  exit codes (`74`, `75`, `76`), permanent updater-to-installer environment interface, and `Contents/Versions/installed`
  success criterion stay unchanged.
- `SHARED/release-site.md` `R-H8H0A`, `R-GX8S1`: `/latest` stays the fixed site path with no fallback source.
- `crates/farhelm-supervisor/src/installation/CONTRACT.md` `R-C9Q55`, `R-6WB2Y`, `R-MKRQ7` and `INTERNALS.md` `R-7G5AM`,
  `R-JKRCD`, `R-QMFRQ`, `R-92GS5`: the script and locked install exchange results only through the staging folder
  compatibly in both directions; update step order and reuse of intact version folders stay unchanged; and foreign-file
  notes survive `place_link` and compat-lock release refusals.
- `packaging/installer/CONTRACT.md` `R-KR3ZZ`, `R-AHHJP`, `R-9VYV9`, `R-DZRB6` and `INTERNALS.md` `R-AZEA4`, `R-W7Z6R`:
  updates change the app in place, Launch Services registration runs after every successful run (reinstalls included),
  locks, record format, older-release handoff, and version comparison stay unchanged.
- `crates/farhelm-desktop/src/updater/CONTRACT.md` `R-JRNFM`, `R-WVX02`, `R-ZYV1J`, `R-B4A43`, `R-0Z1WY` and
  `INTERNALS.md` `R-XFRT4`, `R-BM94E`, `R-ZMKSM`, `R-8J0G9`, `R-BZ2CF`, `R-Z68F2`, `R-VZ9HG`, `R-CTYXR`, `R-3WZRC`,
  `R-7DF2T`, `R-5NKHW`: `/latest` remains a 256-byte, 30-second HTTPS GET in one function; an invalid
  `FARHELM_DESKTOP_UPDATE_LATEST` override fails every check, is explained only in the log, and leaves the UI wording
  exact and unchanged; `ProbeFailed` stays apart from install and verification failures; publication and streak rules
  are unchanged; and shared fetch code keeps its behavior, its `fetching {url}` context, and its exact HTTP-status error
  text (404 stays `HTTP 404`; other statuses keep the reason phrase) for advisories and highlights, while transport
  errors lose only reqwest's own appended URL.
- `crates/farhelm/src/uninstall/CONTRACT.md` `R-CT0VR`, `R-TKN0C`, `R-CR8RW`, `R-1782V`, `R-V27QE`, `R-K70VX`: preview
  flushes before mutation, removal output stays buffered, session and failure reports stay accurate, and installer
  failure wording accounts for an interrupted uninstall leaving no main program.

### Must change

All edits below follow directly from the settled behavior and none meets `.agents/spec-compliance-review.md`, "Rules
that need the maintainer" (no security-critical rule, no fundamental cross-cutting principle or approval-gated rule, and
no genuine product ambiguity):

- **`R-S2GM6` (`CONTRACT/install-local.md`) — PR 1 (routine feature-part summary and detail alignment; follows directly
  from settled behavior):**
  - **Current summary:** "Uninstall retains persistent user data and the hook files Farhelm set up for Grok and
    Antigravity (list in detail), reports known retained data folders (including none, exclusions and preview wording in
    detail), names discovered hook files (real directories only for hook folders) with deletion instructions in both
    preview and completion (gap in detail), and never presents itself as erasing all traces."
  - **Proposed summary:** "Uninstall retains persistent user data and the hook files Farhelm set up for Grok and
    Antigravity (list in detail), reports known retained data folders (including none, exclusions and preview wording in
    detail), mentions the hidden `.farhelm-spares` folders that may remain in checkout folders, names discovered hook
    files (real directories only for hook folders) with deletion instructions, all in both preview and completion (gap
    in detail), and never presents itself as erasing all traces."
  - **Current detail (end of paragraph 2):** "Checkout folders are not named, and the preview says that other custom
    locations are untouched."
  - **Proposed detail (end of paragraph 2):** "Checkout folders are not named, and the preview says that other custom
    locations are untouched. Both the preview and completion say that, if managed checkouts were used, hidden
    `.farhelm-spares` folders inside checkout folders stay too and can be deleted by hand after uninstalling. Uninstall
    does not look for them."
  - Update `enforced_by` if PR 1 adds a sibling test rather than extending an existing listed test.
- **`R-D9RM5` (`CONTRACT/hosts-provisioning.md`) — PR 1 (routine feature-part detail alignment; follows directly from
  settled behavior):**
  - **Current summary:** unchanged (already points to `plan contents in detail`).
  - **Current detail (sentence 4):** "The host's Farhelm data directory stays, named by its path, with a note that
    deleting it by hand removes the data too."
  - **Proposed detail (sentence 4 + new sentences):** "The host's Farhelm data directory stays, named by its path, with
    a note that deleting it by hand removes the data too. The note also says that, if managed checkouts were used,
    hidden `.farhelm-spares` folders inside checkout folders stay and can be deleted by hand after uninstalling. The
    plan does not look for them."
  - Update `enforced_by` if PR 1 adds a sibling test rather than extending
    `uninstall_plans_the_removals_and_names_the_kept_data`.
- **`R-C9Q55` (`crates/farhelm-supervisor/src/installation/CONTRACT.md`) — PR 2 (routine module contract alignment;
  follows directly from settled behavior):**
  - **Current summary:** "An install's locked work is done by the release's own `farhelm internal install`; `install.sh`
    stages files, writes nothing inside the app, and reads a result file."
  - **Proposed summary:** "An install's locked work is done by the release's own `farhelm internal install`;
    `install.sh` stages files, writes nothing inside the app, and reads result files that keep working when the script
    and `farhelm` come from different releases (format in detail)."
  - **Current detail (last sentence):** "The script writes nothing inside the app and reads the outcome from an
    `install-result` or `install-failure` file the command leaves in its staging folder."
  - **Proposed detail (keep that sentence and add):** "Either side can be the older one, since a published script can
    install a newer prerelease. The first line of `install-result` therefore stays exactly `installed` or `updated`,
    with notes after it. Finer detail goes in the separate optional `install-previous` file (holding the previously
    installed version when the existing installation was complete and, for a same-version run, its `farhelm` was
    intact), which older scripts ignore, and a script that finds no recognized value there uses `install-result` alone."
  - Add the compatibility checks in `scripts/test-install-sh.sh` to `enforced_by`.
- **`crates/farhelm-desktop/src/updater/CONTRACT.md` manifest — PR 3 (routine manifest honesty update):**
  - Add `"crates/farhelm-proto"` to `depends`, because `activity_readout` in `updater.rs` now uses
    `farhelm_proto::text::escaped`. No rule text changes.

### Concern checklist

**Root `INTERNALS.md` concern triggers:**

- `R-3BX7G` (supervisor wire): **No.** No helm–supervisor wire message, protocol version, hello, or stream changes.
- `R-6D400` (terminal/agent host wire): **No.** Terminal and agent host protocols and snapshots are untouched.
- `R-RDJKN` (release site and web): **Yes** — inspected `SHARED/release-site.md`, `CONTRACT/app-updates.md`, and
  `crates/farhelm-desktop/src/updater/CONTRACT.md`. The updater's `/latest` request URL, 256-byte cap, 30 s timeout, and
  HTTPS-only policy are unchanged; only failure reporting in `CheckResult::ProbeFailed` adds a cause (and leaves invalid
  `FARHELM_DESKTOP_UPDATE_LATEST` override wording unchanged per `R-WVX02`).
- `R-ZM4W8` (persisted state): **No.** No database schema, state-directory layout, or persisted file format changes (the
  staging result files exist only for a single installer run).
- `R-QMPWJ` (running sessions): **No.** Running sessions, forwarder paths, and version locks are untouched.
- `R-C5698` (installer and updater layout): **Yes** — inspected `SHARED/mac-bundle-layout.md`,
  `SHARED/updater-installer.md`, `SHARED/release-site.md`, `CONTRACT/install-local.md`, `CONTRACT/app-updates.md`,
  `packaging/installer/CONTRACT.md`, and `crates/farhelm-supervisor/src/installation/CONTRACT.md`. The bundle layout,
  permanent updater-to-installer environment interface (`R-92E25`), exit statuses (`74`, `75`, `76`), and
  `Contents/Versions/installed` success check (`R-YSM2V`) are untouched. For the script-to-program staging hand-over
  (`R-C9Q55`), `install-result` line 1 stays strictly `installed` or `updated` and the optional `install-previous` file
  keeps both cross-version pairings working (an older `install.sh` running a newer release's `farhelm`, and a newer
  `install.sh` running an older release's `farhelm`).

**Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**

- Older/newer component wire, protocol, persisted format, or default changes: **Yes (narrow)** — `scripts/install.sh`
  and `farhelm internal install` exchange staging files across releases in both directions (`FARHELM_VERSION` lets an
  older script run a newer `farhelm`, or a newer script run an older `farhelm`). Keeping line 1 of `install-result`
  strictly `installed` or `updated` and putting the previous version in the optional `install-previous` file preserves
  both directions (`R-C9Q55`). No wire, protocol, database, or snapshot format changes.
- Restart survival or running session needs after update: **No.** Update step ordering, version locks, and forwarder
  behavior are unchanged.
- Installer/updater layout, Mac bundle, or release site: **No** layout or bundle changes; only the staging hand-over
  adds optional `install-previous` (`R-C5698` contracts inspected above), plus closing report, failure, and
  probe-failure wording.
- CLI surface agents are taught or terminal output agents parse: **No.** `farhelm agent` commands and flags are
  untouched.
- New outbound connection, credential flow, trust decision, or destructive action: **No.** Uninstall still deletes no
  `.farhelm-spares` folder, and the updater makes no new network requests.
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules" maps: **No.**

**Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**

- **Not applicable.** This plan adds no new UI action or async operation; it only improves diagnostic strings on
  existing uninstall plans, installer runs, and the existing single-flight desktop update check.

### Execution-time spec review

Run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11)
over `<stack-base>..<stack-tip>`, never per PR at step 8. Follow `.agents/spec-compliance-review.md`, "Repeating a
review", for any follow-up fixes (verified local prose/spec/test fixes close under Tier 0; narrow behavior or spec-scope
changes run Tier 1b `--since`). Any unlisted rule change discovered during execution that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (`plans/.agents/executing.md`,
"Executing one plan", step 10).

## Release note

No release note needed.
