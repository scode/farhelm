# Installer shell/network guidance and Mac startup alert

Make the standalone Mac installer and desktop startup refusals explain the actual problem and a concrete way forward
when a user runs an unsupported login shell, hits a network or proxy failure reaching `get.farhelm.io`, or hits a
pre-window startup failure.

## Checkout

This goal runs inside a checkout of `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace containing
the executing session's working directory (a `.git` file counts as well as a `.git` directory or `.jj` directory). That
is the innermost checkout; never fall back to an enclosing checkout if the nearest one fails.

Before doing anything else, verify that a remote of that nearest checkout points at `scode/farhelm` (comparing host,
owner, and repository name; SSH and HTTPS URLs match, with or without `.git`). If it does not, stop before the resume
protocol, write nothing (including the log), and tell the caller to run from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by running
`cargo xtask records path plan/installer-startup-guidance` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"). The working log is `log.md` in the directory that command prints.

Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already exists, read it in full and cross-check
it against reality (VCS state, open `plan/installer-startup-guidance/*` PRs on GitHub, and any `## Decisions` entries in
this plan file, per `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over. If `log.md`
does not exist, this is a fresh start.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the user's instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed when they will finish the work sooner without costing quality, at your
  judgment. Concurrent sub-agents that would otherwise conflict may run in separate worktrees or jj workspaces whose
  results you merge back; you still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the exact model and effort demanded under `## Review gate` below (`opus` at `high`
  effort). Any scope reassessment runs at your own model and effort. When a demanded model is not available as a native
  sub-agent type, launch it through `$scode-harness-shellout`.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the whole-stack spec-compliance review at step 11, and the step 11 user-facing text review) are
  exempt from any delegation restriction and are never routed through galaxy-brain.

## Resource watchdog

Right after the resume protocol and before launching any sub-agent, start the `scode-build-goal` resource watchdog so
memory and disk stay monitored for the rest of the run.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-installer-startup-guidance-watchdog.json` in the parent directory of
  the executing checkout (derived per `scode-build-goal`, "Placing the files", never inside the
  `plan/installer-startup-guidance` record directory).
- **Watched paths and thresholds:** Pass `--path` for the root of the executing checkout, the user's home directory,
  `/tmp`, the directory holding the status file, your own scratch directory, and any worktree or build directory you
  later create on another filesystem (restarting the sampler when adding one; a removed path is measured at its nearest
  existing parent). Sample every 60 seconds using the script's default alert levels (a filesystem under 5 GiB free, or
  under a quarter of its size below 20 GiB, or under 10% free while under 20 GiB; memory, including any cgroup limit,
  under 10% available while under 4 GiB).
- **Verification:** In each session, before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5`: confirm a `--synthetic-alert` sampler delivers `ALERT`, a sampler
  killed via the `pid` in its status file reports an exit, and a `--stall-after 2` sampler watched by an observer armed
  first delivers `STALE` within two intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum 30-minute timeout. Keep
  them in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then
  `watchdog sample --status <file> --path <dir>...` as two separate `skillette-codex-wake-on-exit` runs (load
  `skillette` and follow that entry), then run `watchdog check --status <file>`. On an observer exit (status 10),
  acknowledge it, re-arm the observer, and on `STALE` stop the hung sampler via `wake-on-exit stop`, act on any alert in
  its `stdout.log`, arm a fresh sampler, and run `watchdog check --status <file>`. Stop your own runs only through their
  handles.
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop new
  launches, reclaim run-owned worktrees or temp files, wait for or stop the offending sub-agent, and resume only once
  `check` passes. On `STALE`, `ERROR`, a monitor exit, or an unreadable source, pause launches until monitoring is
  restored and `check` passes (stopping any hung sampler first so two never share the status file). Log unrecoverable
  shortages or repeated monitor failures as blockers. Run `watchdog check --status <file>` before every new workload
  launch and at natural boundaries.
- **Fallback and lifecycle:** If neither delivery mechanism is available or verification fails, record that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the interval). Without `deno`, launches stay paused until `deno` is available.
  Record handles, watched paths, and delivery mechanism in `log.md`; on resume, stop any still-fresh previous session's
  monitors before starting yours and run `check` before the first launch. Stop owned monitors when the run closes.

## Goal and acceptance criteria

### Goal

Resolve three verified findings from `efforts/user-experience-tweaks/`:

1. **Installer network-unreachable guidance (`installer-network-failure-says-http-000.md`).** When `scripts/install.sh`
   cannot reach `get.farhelm.io` (or a test origin) while fetching `/latest` or `SHA256SUMS` (HTTP status `000` or
   empty), stop reporting `HTTP 000` or telling the user to set `FARHELM_VERSION`. Instead, state that the site could
   not be reached, show curl's own diagnostic line, suggest checking the connection or proxy, and—when `$HOME/.curlrc`
   exists—add that the installer ignores `~/.curlrc` and that `https_proxy` or `CURL_CA_BUNDLE` can be exported (or set
   on the `sh` side of the pipe) instead. Keep existing HTTP 404, 503, incomplete-200 errors, and clean stderr handling
   on successful `/latest` answers (`R-B2P89`) intact.
2. **Unsupported login shell guidance (`unsupported-login-shell-not-mentioned.md`).**
   - In `scripts/install.sh`, when `SHELL` is set and its basename is neither `bash` nor `zsh`, print a clear closing
     note explaining that Farhelm supports only bash and zsh as login shells and that agents, terminal tabs, or opening
     Farhelm may not work. Print nothing extra when `SHELL` is unset, `bash`, or `zsh`.
   - In `crates/farhelm-desktop/src/login_path.rs`, when login-PATH resolution fails and the login shell is neither
     `bash` nor `zsh`, explain plainly that Farhelm supports only bash and zsh as login shells and advise switching the
     login shell to bash or zsh, logging out and back in, and reopening Farhelm—replacing the startup-files advice for
     `NoPath` and `Timeout`, and appending it after the existing shell/temporary-folder remedy for `Start`—while keeping
     every required diagnostic field (`R-H3HCV`).
3. **Plain-English Mac startup refusal alerts and supervisor recovery (`startup-alert-names-no-way-out.md`).**
   - Change the desktop startup refusal alert title (`CANNOT_START` in `crates/farhelm-desktop/src/lib.rs`) from
     `farhelm-desktop cannot start` to `Farhelm can't start`, and strip any leading `farhelm-desktop: ` prefix from the
     macOS alert body while preserving the single-line `farhelm-desktop: ...` stderr and Console contract (`R-8A7GJ`).
   - Use an opt-in helper to format the listed internal startup failures (window open failure, embedded helm readiness
     timeout and early-exit cases, managed/local supervisor serving and connect timeouts, and a managed supervisor exit
     with no quoted supervisor error) in consistent order: plain opening sentence, flattened single-line technical
     detail (`Details: ...`), and clear next steps ending with `Open Farhelm again.` and—on macOS only
     (`R-8QWNH`)—`If this keeps happening, install the latest version by running this in Terminal: <REINSTALL_COMMAND>`
     (reusing `farhelm_gui::update_readout::REINSTALL_COMMAND` so the install command always sits at the end). Leave
     every other refusal untouched (including already open, Wayland check, login shell lookup, `bundled_farhelm`
     missing/busy version, `check_prerequisites` `:` refusal `R-RKENV`, local supervisor
     version-skew/identity/still-exiting refusals, `StillRunning`, state/log I/O errors, process/thread start or
     `--version` failures, discovery and local-supervisor check failures, and supervisor exits that quote their own
     error).
   - Include `Log: <supervisor.log>` in both the `await_managed_supervisor_serving` timeout refusal and the
     `await_local_supervisor` (`not_connected_in_time`) timeout refusal when this launch spawned the supervisor
     (`R-WEQAE`).
   - Update `StateDirOwnership::claim_waiting_observed` (`crates/farhelm-supervisor/src/service/core.rs`) so its
     lock-wait timeout message explains how to find and stop a stuck supervisor using `ps -axww -o pid,command` and
     `--state-dir` (accounting for `farhelm uninstall` and user-service restarts, never pointing to
     `desktop-supervisor.json`, trying plain `kill` first and escalating to `kill -9` after a minute because a
     supervisor stuck in shutdown ignores further SIGTERM signals, and reassuring the user that sessions keep running),
     keeping it compact enough to stay well within the desktop alert's 1024-byte excerpt cap.

(`installer-linux-refusal-omits-host-setup.md` was already fixed on `main` in #7012 at `scripts/install.sh:715-723` and
`scripts/test-install-sh.sh:610-618`; it is excluded from code changes here and pruned in the planning PR.)

### Acceptance criteria

1. `scripts/install.sh` reports unreachable `/latest` and `SHA256SUMS` fetches without `HTTP 000` or `FARHELM_VERSION`
   advice, includes curl's diagnostic line and connection/proxy guidance, mentions `~/.curlrc` / `https_proxy` /
   `CURL_CA_BUNDLE` iff `$HOME/.curlrc` exists, keeps `curl -q`, existing 404/503/incomplete-200 errors, and clean
   `/latest` parsing even when curl prints harmless text to stderr (`R-B2P89`) intact, prints no trailing trap/shell
   errors, and creates nothing under `$HOME` on failed pre-staging fetches.
2. `scripts/install.sh` prints a concise unsupported-shell note in its closing report when `SHELL` is non-empty and its
   basename is neither `bash` nor `zsh`, and leaves output identical when `SHELL` is unset/empty, `bash`, or `zsh`.
3. `docs/install_uninstall.md` is updated (`R-GD5AH`) to mention that Farhelm supports bash and zsh as login shells and
   that `install.sh` ignores `~/.curlrc` (export `https_proxy` or `CURL_CA_BUNDLE`, or set them on the `sh` side of the
   pipe).
4. `crates/farhelm-desktop/src/login_path.rs` gives unsupported-shell guidance (including logging out and back in after
   switching to bash or zsh) for login-PATH lookup failures when the shell basename is neither `bash` nor `zsh`
   (replacing startup-file advice on `NoPath` and `Timeout`, and preserving the shell/temporary-folder remedy on
   `Start`), preserving all `R-H3HCV` fields (shell path, exit status, OS spawn error when applicable, 30-second timeout
   limit, bounded control-escaped single-line stderr, no stdout/env, no newlines).
5. `crates/farhelm-desktop/src/lib.rs` titles startup refusal alerts `Farhelm can't start`, strips the leading
   `farhelm-desktop: ` prefix from the macOS alert body while keeping the single-line `farhelm-desktop: ...` stderr and
   Console contract (`R-8A7GJ`), formats the listed internal startup failures (window open failure, embedded helm
   readiness/early exit, local supervisor serving/connect timeouts, and managed supervisor exit without a quoted
   supervisor error) with plain opening text, flattened single-line `Details: ...`, and retry/Mac-only-reinstall
   guidance ending with `farhelm_gui::update_readout::REINSTALL_COMMAND` (never suggesting the Mac installer on Linux,
   `R-8QWNH`), leaves all other refusals untouched (including tailored refusals, `R-RKENV`, quoted-supervisor-exit
   refusals, and I/O, process-launch, `--version`, discovery, or local-supervisor check errors), and includes
   `Log: <path>` on both managed-supervisor startup timeouts.
6. `crates/farhelm-supervisor/src/service/core.rs` (`StateDirOwnership::claim_waiting_observed`) replaces the bare "stop
   that supervisor if it stays stuck" ending with concrete `ps -axww -o pid,command` / `--state-dir` steps (never
   mentioning `desktop-supervisor.json`, accounting for `farhelm uninstall` and user-service restarts, advising `kill`
   first and `kill -9` if still running after a minute, and noting that sessions keep running), keeping
   `supervisor.lock` and `still shutting down` in the error and staying under 1024 bytes for an ordinary state
   directory.
7. `crates/farhelm-desktop/CONTRACT.md` (`R-8A7GJ`) and `crates/farhelm-desktop/INTERNALS.md` (`R-WEQAE`, summary,
   detail, and `enforced_by`) are updated with the corresponding spec edits and `enforced_by` test references in PR 2,
   and `python3 -B scripts/spec-for check` passes.
8. Automated tests in `scripts/test-install-sh.sh`, `crates/farhelm-desktop/src/login_path.rs`,
   `crates/farhelm-desktop/src/lib.rs`, and `crates/farhelm-supervisor/src/service/core.rs` cover every new branch and
   pass.
9. Each PR removes the finding file(s) it fully resolves from `efforts/user-experience-tweaks/` and their matching
   bullets from `efforts/user-experience-tweaks/INDEX.md` (`installer-network-failure-says-http-000.md` in PR 1;
   `unsupported-login-shell-not-mentioned.md` and `startup-alert-names-no-way-out.md` in PR 2), and the last code PR
   removes this plan's `TODO.md` entry.

## Decisions already made

- **Focused scope and Product Council alignment:** Keep changes narrow, plain-spoken, and unambiguous. Drop out-of-scope
  polish: do not add an in-alert update checker (explicitly noted as a larger change outside this finding), do not
  change `curl -q` or add `~/.curlrc` parsing, do not refuse installation on unsupported shells, do not touch step 5
  archive download handling, the older-release handoff download, `crates/farhelm-desktop/src/bundle.rs`, or
  `installer-linux-refusal-omits-host-setup.md` (already fixed in #7012).
- **Minimal mechanisms (from planning review):**
  - Keep `2>/dev/null` on the existing `/latest` and `SHA256SUMS` command substitutions so harmless stderr output can
    never break a successful `/latest` lookup (`R-B2P89`), and only when status is `000` or empty repeat that request
    once to `/dev/null` with `2>&1 || true` to capture curl's diagnostic line (still no stderr temp file, no `mktemp`,
    and no early `EXIT` trap changes).
  - Use an opt-in `internal_startup_failure` helper in `crates/farhelm-desktop/src/lib.rs` (no error wrapper type or
    downcasting), reusing `farhelm_gui::update_readout::REINSTALL_COMMAND` directly rather than widening
    `bundle::INSTALL_COMMAND`.
  - In `StateDirOwnership::claim_waiting_observed`, guide users with `ps -axww -o pid,command` and `--state-dir` (never
    `desktop-supervisor.json`, which by then names the newly spawned supervisor that just exited), escalating from plain
    `kill` to `kill -9` after a minute because a supervisor stuck in shutdown swallows further SIGTERM signals.
- **Execution mode and review gate:** Explicit no-workhorse mode, with a single fresh-context `opus` (`high`) review
  gate per PR.
- **Effort brief discipline:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched (do
  not edit `Status:`, direction, existing decisions, `## Review of ...`, or file new TODOs); reassess the effort and
  recommend next steps in the delivery report (`plans/.agents/planning.md`).
- **Documentation boundary:** Update `docs/install_uninstall.md` per `R-GD5AH`. Do not edit user-facing docs pages under
  `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages");
  add a brief factual note in `website/docs-notes.d/` only if a subtle gotcha would otherwise be missed by a later docs
  refresh.

## Implementation outline and requirement sources

### Requirement sources

- **User request and triage decisions:** Resolve the three verified open findings from `efforts/user-experience-tweaks/`
  (`unsupported-login-shell-not-mentioned.md`, `installer-network-failure-says-http-000.md`,
  `startup-alert-names-no-way-out.md`), drop already-fixed `installer-linux-refusal-omits-host-setup.md`, and keep
  changes focused and unambiguous without adding out-of-scope machinery.
- **Binding repository constraints:** See `## Spec compliance` below (`### Must honor` and `### Must change`) plus
  `AGENTS.md` "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
  `.agents/test-authoring.md` (never mutate test process environment variables; use `scripts/record-test-run.py` for
  runtime runs; run `scripts/check-test-sleeps.py` if Rust tests change; run `python3 -B scripts/spec-for check`).

### Planner-proposed implementation outline (2-PR stack)

#### PR 1: `plan/installer-startup-guidance/01-installer-shell-network`

_Installer network-unreachable diagnostics, unsupported login-shell note, and `docs/install_uninstall.md` update._

1. **`scripts/install.sh` — curl stderr capture and HTTP 000 guidance:**
   - Leave both existing `/latest` and `SHA256SUMS` command substitutions and their `2>/dev/null` as they are, so
     nothing printed to stderr can enter a successful answer (`R-B2P89`). Only when `latest_status` or `sums_status` is
     `000` or empty, repeat that request once for its diagnostic (`curl_get -fsS -o /dev/null "$url" 2>&1 || true` for
     `/latest`, and `curl_get -fsSL -o /dev/null "$sums_url" 2>&1 || true` for `SHA256SUMS`) and pass the captured text
     to the helper. Do not add a stderr temp file or arm `cleanup()` early. Leave the older-release handoff `install.sh`
     download unchanged.
   - Add a small `report_unreachable()` (or `unreachable_message()`) POSIX-sh helper that takes the URL and captured
     curl text, extracts the trimmed first line starting with `curl:` (if any), and formats:
     - `could not reach <url>` + curl's diagnostic line if present,
     - advice to check the internet connection or proxy settings (no `HTTP 000`, no `FARHELM_VERSION`),
     - when `[ -e "$HOME/.curlrc" ]` (check `$HOME/.curlrc` only, matching the message text), an extra line explaining
       that the installer ignores `~/.curlrc` and that `https_proxy` or `CURL_CA_BUNDLE` can be exported (or set on the
       `sh` side of the pipe) instead.
   - Use this helper for `/latest` when `latest_status` is empty or `000` (exiting 1 directly with no trailing shell
     errors), and for `SHA256SUMS` when `sums_status` is empty or `000`. Keep HTTP `404`, `503`, incomplete `200`, and
     malformed-body `200` messages unchanged so existing assertions in `scripts/test-install-sh.sh` stay exact.
2. **`scripts/install.sh` — unsupported login shell closing note:**
   - In step 8 (Report), after the location advice and before the uninstall line, if `[ -n "${SHELL:-}" ]`, derive the
     shell basename (trimming any trailing `/`: `shell_trimmed=${SHELL%/}; shell_name=${shell_trimmed##*/}`). When
     `shell_name` is neither `bash` nor `zsh`, print a concise plain-text note stating that Farhelm supports only bash
     and zsh as login shells and that agents, terminal tabs, or opening Farhelm may not work. When `SHELL` is unset,
     empty, `bash`, or `zsh`, print nothing extra (preserving `assert_closing_message_contract` and the PTY test).
3. **`docs/install_uninstall.md`:**
   - Add one concise note each in the Installation section stating that bash and zsh are the supported login shells and
     that `install.sh` ignores `~/.curlrc` (export `https_proxy` or `CURL_CA_BUNDLE`, or pass them on the `sh` side of
     the pipe), satisfying `R-GD5AH` and `R-C7RX7`.
4. **`scripts/test-install-sh.sh`:**
   - Add focused scenarios using a real closed loopback port (not a curl double, so real curl stderr output is tested):
     - unreachable `/latest` without `$HOME/.curlrc`: assert exit 1, no `HTTP 000`, no `FARHELM_VERSION`, includes
       curl's error reason and connection/proxy guidance, does not mention `~/.curlrc`, prints nothing unexpected after
       the guidance, and creates nothing under `$HOME`;
     - unreachable `SHA256SUMS` (with `FARHELM_VERSION` set) with `$HOME/.curlrc` present: assert exit 1, no `HTTP 000`,
       includes curl's error reason, mentions `~/.curlrc`, `https_proxy`, and `CURL_CA_BUNDLE`, and creates nothing
       under `$HOME`;
     - harmless stderr noise on a successful `/latest` fetch: a curl wrapper that prints a non-fatal line to stderr
       before running the real curl, asserting that an unpinned install still installs the version `/latest` names
       (`R-B2P89`);
     - closing report with `SHELL=/opt/homebrew/bin/fish` (note present) vs `SHELL=/bin/zsh` and `SHELL=""` (note
       absent). Note that when `/bin/sh` is bash, `env -i` populates an unset `SHELL` from the account record, so pass
       `SHELL=""` (or `SHELL=/bin/zsh`) in `assert_closing_message_contract` to keep that exact-text test hermetic on
       accounts whose login shell is neither bash nor zsh.
5. **Bookkeeping & fragment:**
   - Update the `scripts/test-install-sh.sh` coverage entry in `.agents/validation.md` to mention unreachable-site and
     unsupported-login-shell scenarios (`AGENTS.md`, "Tests and validation").
   - Remove `efforts/user-experience-tweaks/installer-network-failure-says-http-000.md` and its bullet from
     `efforts/user-experience-tweaks/INDEX.md` (leave `unsupported-login-shell-not-mentioned.md` until PR 2 finishes its
     desktop half).
   - Add a changelog fragment under `releasing/changelog.d/`.

#### PR 2: `plan/installer-startup-guidance/02-desktop-startup-alerts`

_Desktop unsupported-shell login-PATH alert, plain-English Mac startup refusal alerts with supervisor logs, stuck-lock
guidance, and desktop spec updates._

1. **`crates/farhelm-desktop/src/login_path.rs`:**
   - Add a pure helper `is_supported_login_shell(shell: &str) -> bool` checking
     `Path::new(shell).file_name().and_then(|n| n.to_str())` against `Some("bash" | "zsh")`.
   - In `Display for LookupError`, when `!is_supported_login_shell(&self.shell)`:
     - For `Failure::NoPath` and `Failure::Timeout`, replace the "check your shell startup files" remedy with plain
       guidance explaining that Farhelm supports only bash and zsh as login shells (and that agents and terminal tabs
       also require bash or zsh) and to switch the login shell to bash or zsh, log out and back in, and reopen Farhelm
       (because `run()` prefers inherited `$SHELL` over the account record, `R-GNYSX`), while keeping the specific cause
       and 30-second limit on `Timeout`.
     - For `Failure::Start`, keep the existing remedy (check that the login shell can run and the temporary folder is
       writable) and append the unsupported-shell sentence (including logging out and back in) after it, so an
       unwritable temp folder is never hidden behind shell-switching advice (`R-H3HCV`, `R-0Q0JE`).
     - Keep `Shell: <escaped>`, optional exit status, and bounded single-line control-escaped `Error output: ...`
       unchanged (`R-H3HCV`).
   - Update `login_path_failures_refuse_before_bootstrap` in `crates/farhelm-desktop/src/lib.rs` (whose fixture shell
     `"/bin/test\nshell"` is neither bash nor zsh) so it explicitly exercises both a supported shell (including a path
     with an embedded newline like `"/tmp/bad\ndir/zsh"` to keep shell-path newline escaping pinned) and unsupported
     shells (`fish`, `nu`) across `Start`, `NoPath`, and `Timeout`.
2. **`crates/farhelm-desktop/src/lib.rs`:**
   - Reuse `farhelm_gui::update_readout::REINSTALL_COMMAND` directly (do not touch
     `crates/farhelm-desktop/src/bundle.rs`).
   - Change `const CANNOT_START` from `"farhelm-desktop cannot start"` to `"Farhelm can't start"`, and update the doc
     comments on `CANNOT_START` and `refuse_and_exit` to match the new title and alert-body prefix handling (citing
     `R-8A7GJ` rather than restating it). Update the two assertions in
     `native_supervisor_refusals_escape_only_peer_fragments` that spell out the old title.
   - In `native_refusal_commands(title, message)`: keep the single-line `farhelm-desktop: ...` text on stderr and
     `logger -t farhelm-desktop` (`R-8A7GJ`), and strip a leading `"farhelm-desktop: "` from the message passed to
     `osascript`'s `display alert` body. Keep `native_refusal_commands` pure and update its tests accordingly.
   - Add one pure opt-in formatter helper, e.g.
     `internal_startup_failure(opening: &str, detail: &str, mac: bool) -> String`, that:
     - flattens any line breaks (`\r`/`\n`) in `detail` to spaces so stderr stays strictly single-line (`R-8A7GJ`),
     - ensures `detail` ends with sentence punctuation when it lacks one (like `.` or `…`, so a trailing `Log:` path
       does not run into the next sentence),
     - formats in this fixed order so the install command always sits at the very end for easy copying:
       `{opening} Details: {flat_detail}{end} Open Farhelm again.` plus, when `mac == true` (`R-8QWNH`),
       ` If this keeps happening, install the latest version by running this in Terminal: {REINSTALL_COMMAND}`.
   - Call `internal_startup_failure` ONLY at the internal startup failure sites listed in `R-8A7GJ` (no error wrapper
     type or downcasting, leaving every other refusal untouched: tailored refusals, `check_prerequisites` `R-RKENV`,
     `missing_wayland` `R-XQ4XS`, `StillRunning`/`StillExiting`, `bundled_farhelm`, `login_path::LookupError`,
     `refuse_if_app_open`, `local_supervisor_refusal`, state/log I/O errors, process/thread start or `--version`
     failures, discovery and local-supervisor check failures, and quoted supervisor exits):
     - `on_startup_failure` closure (`opening`: `"Farhelm couldn't open its window."`),
     - embedded-helm readiness timeout and the three early-exit cases in `DesktopBootstrap::start` (`Ok(Err(e))`,
       `Ok(Ok(()))`, `Err(_)`, with `opening`: `"Farhelm couldn't start."`),
     - `await_managed_supervisor_serving` deadline (`opening`: `"Farhelm couldn't start."`, detail includes the last
       probe error per `R-CDH7S` and `Log: <supervisor.log>` per `R-WEQAE`),
     - `not_connected_in_time` (`opening`: `"Farhelm couldn't start."`, detail includes `Log: <supervisor.log>` when
       `supervisor` is `Some(started)` by passing `Option<&Path>`),
     - `StartedSupervisor::ensure_running` ONLY in the `None` arm of `self.last_error()` (when `last_error()` is
       `Some(error)`, keep the quoted supervisor error and `Log:` directly without appending conflicting reinstall
       advice).
3. **`crates/farhelm-supervisor/src/service/core.rs`:**
   - In `StateDirOwnership::claim_waiting_observed`, replace the trailing `"and stop that supervisor if it stays stuck"`
     with compact, single-line guidance that does NOT mention `desktop-supervisor.json` (which by then names the newly
     spawned supervisor that just exited) and escalates from plain `kill` to `kill -9` after a minute (because a
     supervisor stuck in shutdown already installed tokio's SIGTERM handler, which swallows subsequent SIGTERM signals,
     while plain `kill` still works on a still-constructing holder; `R-0GZCQ`, `R-M2ZZ2`, `R-5519D`):
     > `another process still holds {lock} without serving it after {wait:?}; usually that is a Farhelm that was just quit and is still shutting down, so try again in a moment. If this keeps happening and no uninstall is running, run “ps -axww -o pid,command” in a terminal and look for farhelm supervisor run with --state-dir {state_dir}. If a service runs it, stop the service. Otherwise stop only that process, with “kill” and its PID, or “kill -9” and its PID if it is still running after a minute. Your sessions keep running. If you're unsure which process it is, don't stop anything`
   - Keep `supervisor.lock` and `still shutting down` (`R-SKQ6W`), keep the final `Error: ` stderr form (`R-99TQH`),
     keep the message well under `login_path::STDERR_CAP` (1024 bytes) for an ordinary state path, and add no
     process-table walking or locking (`R-7NVTN`, `R-AZJV7`).
4. **Spec updates (`crates/farhelm-desktop/CONTRACT.md` and `crates/farhelm-desktop/INTERNALS.md`):**
   - Update `R-8A7GJ` in `crates/farhelm-desktop/CONTRACT.md` (summary, detail, and `enforced_by`) per `### Must change`
     below to reflect stripping `farhelm-desktop: ` from the macOS alert body and adding plain retry / Mac-only
     reinstall guidance on the listed internal startup failures while every other refusal keeps its own text.
   - Update `R-WEQAE` in `crates/farhelm-desktop/INTERNALS.md` (summary, detail, and `enforced_by`) per
     `### Must change` below to record that both managed-supervisor startup timeouts name `supervisor.log` and that an
     unquoted exit names the log without quoting an error and adds the advice in `R-8A7GJ`.
5. **Tests, bookkeeping, and fragment:**
   - Add/update focused unit tests in:
     - `crates/farhelm-desktop/src/login_path.rs` (unsupported shell on `Start`, `NoPath`, and `Timeout`, including
       preserving the temporary-folder remedy on `Start` and "log out and back in" advice, plus supported-shell
       newline-escaping preservation);
     - `crates/farhelm-desktop/src/lib.rs` (`CANNOT_START` alert title, stderr/Console vs alert prefix stripping,
       `internal_startup_failure` with `mac = true` ending with `REINSTALL_COMMAND` vs `mac = false` omitting it,
       newline flattening in details, `Log:` on both supervisor timeouts, `ensure_running` `None` vs `Some` error, and
       confirming `check_prerequisites` `R-RKENV` gets neither "Open Farhelm again" nor the install command);
     - `crates/farhelm-supervisor/src/service/core.rs` (`a_waiting_claim_gives_up_on_a_predecessor_that_never_lets_go`:
       asserts `supervisor.lock`, `still shutting down`, `ps -axww -o pid,command`, `--state-dir`, `kill -9`,
       `Your sessions keep running.`, no `desktop-supervisor.json`, and length under 1024 bytes for an ordinary state
       directory).
   - Remove `efforts/user-experience-tweaks/unsupported-login-shell-not-mentioned.md`,
     `efforts/user-experience-tweaks/startup-alert-names-no-way-out.md`, their bullets in
     `efforts/user-experience-tweaks/INDEX.md`, and this plan's entry in `TODO.md`.
   - Add a changelog fragment under `releasing/changelog.d/`.

### Validation

Follow `.agents/test-evidence.md` and the applicable entries in `.agents/validation.md` (do not run unrelated suites):

- PR 1: build `farhelm` and run `scripts/test-install-sh.sh --farhelm <path>` through `scripts/record-test-run.py`; run
  `dprint check` on edited Markdown files; run `python3 scripts/check-agents-md.py`; run
  `python3 releasing/check-changelog.py format`.
- PR 2: run focused unit tests in `farhelm-desktop` (`login_path` and startup refusal tests in `lib.rs`) and
  `farhelm-supervisor` (`claim_waiting` tests in `service::core`) through `scripts/record-test-run.py`; run
  `python -B scripts/check-test-sleeps.py` if Rust tests changed (`docs/test-sleep-check.md`); run `cargo clippy` on
  touched crates, `dprint check`, `python3 -B scripts/spec-for check`, and
  `python3 releasing/check-changelog.py format`. (Note: `scripts/gui-lifecycle.py` steps 2, 3, and 12 check the Linux
  `farhelm-desktop: ` stderr prefix and `R-RKENV` single-line refusal contract; run it if the environment supports it,
  or rely on the focused unit tests pinning those exact contracts.)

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
  own open PRs on resume; never rebase onto `main@origin` mid-stack or before delivery, per
  `plans/.agents/executing.md`, steps 6, 8, and 11).
- Use bookmarks `plan/installer-startup-guidance/01-installer-shell-network` and
  `plan/installer-startup-guidance/02-desktop-startup-alerts`.
- Keep all PRs as drafts; never mark ready and never merge.
- Restructure an earlier PR in the stack rather than stacking a fixup PR on top if a review or check finds a defect in
  it.
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for commit messages, PR titles, and fragments.

## Review gate

Before finishing each PR, run a single fresh-context code reviewer explicitly on **`opus` at `high` effort** (via native
sub-agent if `opus` is available natively, otherwise via `$scode-harness-shellout`). The review prompt must carry the
checkout root (filled in at run time), the commit range or bookmark to review, the private findings file path in your
scratch directory, and this full charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named findings file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
> state.

Address every valid finding in the owning PR before moving on.

At step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11), after all code PRs are complete:

1. Run the whole-stack **spec-compliance review** once across `<stack-base>..<stack-tip>` (never per-PR at step 8).
2. Because this stack changes user-visible text, run one holistic **user-facing text review** across
   `<stack-base>..<stack-tip>` on `gemini-4-neon` at `high` effort via Antigravity per
   `.agents/user-facing-text-review.md`, folding accepted wording fixes into their owning PRs and updating affected unit
   tests.

## Decision logging and unattended fallback

- Log consequential implementation choices in `log.md` with a scannable `DECISION` label and the alternatives
  considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation, not even
  an optional question or offer. Decide routine implementation forks within the agreed scope and log them as `DECISION`.
- If you hit a genuine blocker—such as a material scope expansion, weakened guarantee, omitted required behavior, or an
  unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer"—
  push all consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step 10. Things the
  maintainer should know and possible follow-ups belong in the delivery report, not as questions or blocks.

## Dependencies

None.

## Done criterion

This goal is done when every PR in the linear stack exists as an open draft PR and has passed its `opus` (`high`) review
gate, all three kept findings (`installer-network-failure-says-http-000.md`, `unsupported-login-shell-not-mentioned.md`,
`startup-alert-names-no-way-out.md`) are removed from `efforts/user-experience-tweaks/` and its `INDEX.md`, this plan's
entry is removed from `TODO.md` in the last code PR, and the latest `## Decisions` entry (if any) is satisfied.
Delivering the report is the executor's closing step (step 11), not part of the goal.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `CONTRACT/global.md` `R-3EAYV`, `R-EF0DR`: bash and zsh remain the only supported login shells (do not edit
  `CONTRACT/global.md`); other login shells are warned about, not refused by the installer.
- `CONTRACT/global.md` `R-0GZCQ`: every failed operation surfaces a concrete, actionable error whose advice works for
  the failure shown (identifying a stuck supervisor via `ps`, never `desktop-supervisor.json`, escalating from `kill` to
  `kill -9` after a minute because a supervisor stuck in shutdown ignores further SIGTERM signals, and advising
  unsupported login-shell users to log out and back in after switching shells).
- `CONTRACT/global.md` `R-RKENV`: the `:` program-folder refusal names the folder and stays clear and intact without
  retry or reinstall advice.
- `CONTRACT/session-creation.md` `R-0Q0JE`: a login-PATH refusal explains which failure happened and what to do, and
  gives the limit on timeout.
- `CONTRACT/durability-and-upgrades.md` `R-5519D`: a supervisor restart or kill never interrupts its sessions (basis for
  reassuring the user when advising `kill -9`).
- `CONTRACT/install-local.md` `R-RXPZT`, `R-8QWNH`: the standalone installer remains macOS Apple-silicon only (platform
  refusal before any download or file change), and Linux desktop startup refusals never direct users to the Mac-only
  installer.
- `CONTRACT/install-local.md` `R-5M9VZ`, `R-1JJ7G`: the Mac installer's closing report keeps the `~/Applications`
  location advice and `~/.local/bin/farhelm uninstall` command.
- `CONTRACT/install-local.md` `R-3SHMM`, `R-B85A8`, `R-ZEF7X`, `R-63H9W`: `install.sh` keeps `curl -q`, HTTPS-only
  `get.farhelm.io`, SHA256SUMS verification, no fallback source, and ignores `FARHELM_RELEASE_BASE_URL`.
- `CONTRACT/install-local.md` `R-B2P89`: a successful `/latest` answer still selects the latest stable release
  regardless of anything printed to stderr, and `FARHELM_VERSION` keeps its meaning.
- `CONTRACT/install-local.md` `R-GD5AH`, `R-C7RX7`: `docs/install_uninstall.md` stays updated in the same change, in
  user-facing terms, for user-visible installer behavior changes.
- `CONTRACT/app-updates.md` `R-2GE82`: missing-version refusals stay one sentence each (`bundled_farhelm` is untouched
  and not wrapped by generic startup advice).
- `CONTRACT/helm-connection.md` `R-K4T2F`: an ended embedded helm keeps its own title (`HELM_ENDED`) and message.
- `CONTRACT/desktop-chrome-and-ui.md` `R-KGYTX`, `R-XQ4XS`: a launch beside an open app refuses at the app lock with its
  own text, and a missing-Wayland launch prints one stderr line and exits 1 before anything starts.
- `SHARED/release-site.md` `R-H8H0A`, `R-GX8S1`: the installer keeps the release site's fixed paths and has no fallback
  source.
- `SHARED/updater-installer.md` `R-92E25`, `R-EET3F`, `R-YSM2V`: the permanent updater-to-installer environment
  interface (`FARHELM_VERSION`, `FARHELM_INSTALL_SUMS_FILE`, optional `FARHELM_INSTALL_EXPECT`) is unchanged.
- `packaging/installer/INTERNALS.md` `R-AZEA4`: the older-release handoff's order, checks, version pin, and exit status
  stay untouched (`bundle.rs` is untouched, so `R-C22GX`, `R-GAM94`, and `R-HYEXX` remain intact).
- `crates/farhelm-desktop/CONTRACT.md` `R-SY6RS`: startup refusals never stop a running supervisor.
- `crates/farhelm-desktop/INTERNALS.md` `R-CK10S`: an ended embedded helm keeps its own title and message.
- `crates/farhelm-desktop/INTERNALS.md` `R-H3HCV`: login-PATH lookup refusals keep the 30-second bound, shell path, exit
  status, OS spawn error when applicable, bounded single-line control-escaped stderr, a remedy fitting the failure
  (keeping the shell/temporary-folder remedy on `Failure::Start`), and timeout limit, without stdout or environment
  contents.
- `crates/farhelm-desktop/INTERNALS.md` `R-CDH7S`: the serving-wait timeout refusal still gives the last probe error.
- `crates/farhelm-desktop/INTERNALS.md` `R-M2ZZ2`: escalating from plain `kill` (SIGTERM) to `kill -9` (SIGKILL) matches
  how Farhelm stops a wedged supervisor after `ORDERLY_STOP_GRACE`.
- `crates/farhelm-desktop/INTERNALS.md` `R-93MYF`, `R-X4HJ6`: version-skew recovery steps are unchanged and need no
  reboot; stuck-lock advice accounts for a user service that may restart a stopped process.
- `crates/farhelm-supervisor/src/installation/CONTRACT.md` `R-8TBZK`, `R-5CNBG`: `desktop-supervisor.json` identifies
  the app's own recorded supervisor and is never presented as proof of which process holds `supervisor.lock`.
- `crates/farhelm-supervisor/src/service/core/CONTRACT.md` `R-SKQ6W`: state-directory claim waiting behavior is
  unchanged, and the timeout error still names `supervisor.lock` and a still-shutting-down predecessor.
- `crates/farhelm/CONTRACT.md` `R-99TQH`: the supervisor's final error keeps its `Error: ` form on stderr and fits well
  within the desktop alert's 1024-byte excerpt cap.
- `INTERNALS.md` `R-7NVTN`, `R-AZJV7`: no new start-up sweeps, inter-process locks, PID-walking machinery, or advice
  relying on a stored process number that may be stale.

### Must change

- **`R-8A7GJ` (`crates/farhelm-desktop/CONTRACT.md`) — routine module contract update (no maintainer gate):**
  - **Current summary:** "Pre-window desktop refusals print one `farhelm-desktop: ...` stderr line and exit 1 (plus
    Console and critical alert on macOS)."
  - **Proposed summary:** "Pre-window desktop refusals print one `farhelm-desktop: ...` stderr line and exit 1. On macOS
    the line also goes to Console, and a critical alert shows it without that prefix. The internal startup failures
    listed in detail also say to open Farhelm again and, only on a Mac, how to install the latest version."
  - **Current detail:** "The line is plain text. On macOS it also goes to Console and to a critical native alert."
    (followed by "Why: ...").
  - **Proposed detail:** Keep the "Why" paragraph and replace the first paragraph with: "The line is plain text. These
    internal startup failures add plain advice to open Farhelm again and, on macOS only (R-8QWNH), how to install the
    latest version: the window failing to open, the embedded helm not becoming ready or ending early, the local
    supervisor not serving or connecting in time, and a managed supervisor exiting without a quoted error. Every other
    refusal keeps its own text."
  - **`enforced_by`:** Add the new internal startup refusal formatting test beside
    `native_refusal_commands_escape_each_surface_exactly`.
- **`R-WEQAE` (`crates/farhelm-desktop/INTERNALS.md`) — routine module internals update (no maintainer gate):**
  - **Current last summary sentence:** "If that supervisor exits during startup, the refusal names the log and quotes
    the error it wrote, if any."
  - **Proposed last summary sentence:** "If that supervisor exits during startup, the refusal names the log and quotes
    the error it wrote, if any. If it doesn't answer or connect in time, the refusal names the log."
  - **Current detail sentence:** "When there is none, as after a panic or a kill, or the log cannot be read, the refusal
    only names the log."
  - **Proposed detail sentence:** "When there is none, as after a panic or a kill, or the log cannot be read, the
    refusal names the log without quoting an error and adds the advice in R-8A7GJ."
  - **`enforced_by`:** Add the tests for both managed-supervisor startup timeouts.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No — no helm–supervisor wire messages, framing, hello, streams, or stored launches
  change.
- **`R-6D400` (terminal and agent host wire):** No — no terminal-host or agent-host wire frames, client tags, adoption,
  replay, or checkpoints change.
- **`R-RDJKN` (release site and web):** No — `scripts/install.sh` requests the same paths on `get.farhelm.io` and
  changes only local error formatting (`SHARED/release-site.md` inspected; `R-H8H0A`, `R-GX8S1`, and `R-K4KPC`
  unaffected).
- **`R-ZM4W8` (persisted state):** No — no database schema, file format, state-directory layout, or stored default
  changes.
- **`R-QMPWJ` (running sessions):** No — no running-session handoff, forwarder behavior, or moved/deleted paths change.
- **`R-C5698` (installer and updater layout):** Yes (inspected; no layout or handoff change) — touches
  `scripts/install.sh` (bundle code in `bundle.rs` is not touched). Inspected `SHARED/mac-bundle-layout.md`,
  `SHARED/updater-installer.md`, `SHARED/release-site.md`, `CONTRACT/install-local.md`, and `CONTRACT/app-updates.md`:
  nothing written to `Farhelm.app`, the forwarder, the ownership record, the release marker (`R-C22GX`), or the updater
  handoff (`R-92E25`) changes.
- **Older/newer component wire, persisted format, or default:** No.
- **Survives restart or running session after update:** No.
- **Installer/updater layout, Mac bundle, or release site:** No (only installer stdout/stderr diagnostics and
  `docs/install_uninstall.md` change; layout and updater handoff are unchanged, verified under `R-C5698`).
- **CLI surface agents are taught or agent terminal output:** No.
- **Outbound connection, credential flow, trust decision, or destructive action:** No (`curl -q`, HTTPS-only pinning,
  and checksum verification are unchanged; the unreachable-only diagnostic retry hits the same URL; `https_proxy` and
  `CURL_CA_BUNDLE` already work with `curl -q`; Farhelm itself stops no additional process).
- **Per-harness or per-provider branch outside maps:** No (the bash/zsh check is about login shells, not session
  harnesses).
- **Short UI operations (`.agents/spec-compliance-review.md`):** No — no in-app GUI dialog or async UI operation is
  added or modified; `install.sh` is a synchronous CLI script and pre-window startup refusals exit immediately.

Execution-time spec-compliance review runs once for the whole stack at `plans/.agents/executing.md`, "Executing one
plan", step 11, governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
