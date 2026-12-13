# Fix direct-agent Stop, Restart, Delete, reclaim, and pipe-inheritance lifecycle bugs

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `direct-agent-supervisor-lifecycle`
- Dependencies: runs after `plans/queue/agent-run-cleanup.md`, `plans/queue/acp-failed-session-uninstall.md` (do not
  start until every listed plan has landed and left `plans/queue/INDEX.md`).

## The goal

Execute the 10 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/direct-agent-supervisor-lifecycle/01-direct-agent-delete-cannot`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-delete-cannot-signal-stopped-host.md`
   (`review_feedback_queue/trailing-direct-agent-delete-cannot-signal-stopped-host.md`)
2. PR 02 (`plan/direct-agent-supervisor-lifecycle/02-direct-agent-stop-dead`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-stop-dead-drops-exit-code.md`
   (`review_feedback_queue/trailing-direct-agent-stop-dead-drops-exit-code.md`)
3. PR 03 (`plan/direct-agent-supervisor-lifecycle/03-direct-agent-restart-swallows`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-restart-swallows-confirm-db-error.md`
   (`review_feedback_queue/trailing-direct-agent-restart-swallows-confirm-db-error.md`)
4. PR 04 (`plan/direct-agent-supervisor-lifecycle/04-direct-agent-restart-unwind`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-restart-unwind-order-wrong.md`
   (`review_feedback_queue/trailing-direct-agent-restart-unwind-order-wrong.md`)
5. PR 05 (`plan/direct-agent-supervisor-lifecycle/05-direct-agent-mac-keep`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-mac-keep-version-inherits-pipes.md`
   (`review_feedback_queue/trailing-direct-agent-mac-keep-version-inherits-pipes.md`)
6. PR 06 (`plan/direct-agent-supervisor-lifecycle/06-direct-agent-startup-reclaim`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-startup-reclaim-and-record-handling.md`
   (`review_feedback_queue/trailing-direct-agent-startup-reclaim-and-record-handling.md`)
7. PR 07 (`plan/direct-agent-supervisor-lifecycle/07-direct-agent-host-connection`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-host-connection-and-shutdown-bugs.md`
   (`review_feedback_queue/trailing-direct-agent-host-connection-and-shutdown-bugs.md`)
8. PR 08 (`plan/direct-agent-supervisor-lifecycle/08-direct-agent-supervisor-status`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-supervisor-status-and-exit-bugs.md`
   (`review_feedback_queue/trailing-direct-agent-supervisor-status-and-exit-bugs.md`)
9. PR 09 (`plan/direct-agent-supervisor-lifecycle/09-direct-agent-supervisor-tab`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-supervisor-tab-restart-lock-bugs.md`
   (`review_feedback_queue/trailing-direct-agent-supervisor-tab-restart-lock-bugs.md`)
10. PR 10 (`plan/direct-agent-supervisor-lifecycle/10-restart-link-recheck`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-restart-link-recheck.md` (`review_feedback_queue/trailing-restart-link-recheck.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-direct-agent-delete-cannot-signal-stopped-host.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6) for both bundled reviewer records (`g16/f6` and `g17/f6`): 1.
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1437-1485` (`Supervisor::end_agent_host`): - Connects
  with `AgentConnection::connect_with(socket, ClientDeadlines::default())`, checks
  `agent_host_tag_refusal(&info.tag, session_id)`, calls `connection.shutdown().await`, and on `Ok(())` immediately
  calls `self.remove_ended_socket(socket).await` and returns `Ok(())`. - `AgentConnection::shutdown()`
  (`crates/farhelm-supervisor/src/hosts/agent_client.rs:469-482`) returns `Ok(true)` on `Goodbye` and `Ok(false)` on EOF
  after flushing `Shutdown`; it does NOT wait for the agent host process to exit (contrary to `hosts::stop::shut_down` /
  `R-SCC4F`: "A `Goodbye` or a closed connection is not enough"). So Delete can remove launch records and the DB row
  while the agent host is still alive and holding its socket. - If `connect_with` returns
  `Err(ConnectError::Busy { peer } | ConnectError::Unavailable { peer, .. })` (e.g., a `SIGSTOP`-stopped or wedged agent
  host), or if `connection.shutdown().await` fails even after `agent_host_tag_refusal` proved session ownership (with
  `connection.peer()` available via `super::client::connect`), `end_agent_host` returns `Err(...)` with no fallback to
  verified process signaling (`terminate_verified` / `hosts::stop::signal`), even though `hosts::stop` already supports
  verified signaling for agent hosts (`crates/agent-host/CONTRACT.md` R-B3W16, `--socket <abs path>`). - Unlike terminal
  hosts (`crates/farhelm-supervisor/src/service/session_hosts.rs`, `host_launch.rs:774-860`), `DirectAgentRuntime`
  tracks no adopted `HostProcess`. 2. Spec contradiction in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`: -
  `R-FYA95` summary (lines 92-93) promises "`Shutdown`, else the verified signal to the adopted process, never whatever
  now serves the socket" with no agent-host qualification; `R-FYA95` detail (lines 258-261) merely describes that an
  agent host has no adopted process and is never signalled, without declaring an accepted gap or rationale. - `R-JTD92`
  (summary lines 90-91, detail lines 237-244) promises unconditional Delete signals a recorded socket's known process
  without a sweep root, with no agent-host exception even in detail. - `R-1P2ZG` ("Undeletable until a person acts",
  lines 329-335) omits stopped/unresponsive agent hosts, and `CONTRACT/sessions-delete.md` `R-K3WPG` promises Delete
  removes the session in any state. 3. Plan check: `plans/queue/agent-run-cleanup.md` PR 03
  (`trailing-direct-agent-delete-skips-recorded-hosts.md`) explicitly states "Keep terminal-only signaling separate" and
  does not add verified signaling or exit confirmation for agent hosts.
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: Farhelm's standalone host-stop command already
  performs verified process signaling on agent hosts using the same socket argument check as terminal hosts, so reusing
  that mechanism plus waiting for real process exit closes both the permanently-undeletable bug and the premature-exit
  race cleanly while making the Delete rules consistent.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Align direct-agent host termination with terminal hosts and resolve the spec contradiction in
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`: - Track the adopted `HostProcess` on the direct-agent
  runtime (from peer credentials / verified `--socket <path>` command line, matching terminal hosts). - In
  `Supervisor::end_agent_host` (and Delete's agent-host teardown), after sending `Shutdown` to a verified host, wait up
  to `END_WAIT` for the host process (or socket) to actually be gone before removing the socket file and reporting
  success (`R-SCC4F`). - Fall back to verified signaling (`terminate_verified` / `hosts::stop::signal`) when `Shutdown`
  fails or the proven host lingers, and on unconditional Delete when a recorded agent-host socket does not answer
  usefully (`R-JTD92`, `R-FYA95`), while continuing to refuse foreign or unreadable tags (`R-EEMBV`, `R-HADPJ`). -
  Update `R-FYA95` detail in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` to reflect verified signaling and
  exit confirmation for agent hosts, and add regression tests for a stopped (`SIGSTOP`) or lingering agent host on
  unconditional Delete. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-direct-agent-stop-dead-drops-exit-code.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6): -
  `crates/farhelm-supervisor/src/service/handlers.rs:919-932,1015-1126` (`handle_stop_session`): computes
  `direct_running` from `entry.direct`, and branches on `if alive_pid.is_some() || direct_running`. When the direct
  agent has already exited (`direct_running == false`, `entry.terminal == None`, `entry.direct == Some(direct)`), it
  enters the `else` branch (line 1023) which only reads `entry.terminal` and `probe`: 1. Line 1044
  (`SentinelError.address`): `entry.terminal.as_ref().map(|t| t.recorded_address().to_owned())` — always `None` for
  direct agents. 2. Line 1056 (`StopRequested` arm):
  `let exit_code = entry.terminal.as_ref().and_then(|host| host.exit_code());` — always `None`. 3. Lines 1080-1125
  (`Ok(None)` arm): `let dead = probe == TerminalProbe::Dead;` (always `false` since `probe` only probes
  `entry.terminal`, giving `TerminalProbe::Gone`) and `exit_code` is always `None`. Thus
  `wrapper_failure_detail(..., final_state && dead, exit_code)` skips never-started wrapper classification and commits
  `Transition::ObservedExit { exit_code: None, .. }` instead of `SentinelError` or
  `ObservedExit { exit_code: Some(code), .. }`. - Confirmed analogous `entry.terminal`-only omissions noted by the
  reviewer: - `crates/farhelm-supervisor/src/service/sweep.rs:2199` (`stop_live_agent` reads
  `entry.terminal.as_ref().and_then(|host| host.exit_code())`). -
  `crates/farhelm-supervisor/src/service/status.rs:821-824` (`observe_entry` `SentinelError.address` reads only
  `entry.terminal`). - `crates/farhelm-supervisor/src/service/launch_artifacts.rs:63` (`append_launch_excerpt` returns
  early when `entry.terminal` is `None`, omitting the stderr excerpt that `R-2SM19` and `R-NB4RF` require for direct
  agents). - Existing shared helper `entry_evidence` (`crates/farhelm-supervisor/src/service/status.rs:132-165`) already
  models `entry.direct` uniformly with `entry.terminal` (`dead: true`, `exit_code: exit.code` when `core.exit` is
  present, `Absent` when `Link::Gone`), and `direct_agent_running` (`direct_agents.rs:201-209`) returns `Some(false)`
  only when `Link::Gone` or `core.exit.is_some()`. - Contradicts `R-JDZK3` and `R-2SM19`
  (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`), `R-NB4RF` and `R-HD3P3`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), and `R-N0Z5E`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`). Basis: All three `clearly_settled` conditions hold: (a)
  Explicit rules with no `open-question:`: - `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `R-JDZK3`: "a processed
  exit record is an exit, with its exit code". - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-N0Z5E`:
  "The runtime's status takes the precedence terminals' does, with R-BDDCN's exception for its own failure report, so an
  exit keeps the stop annotation and exit code the session's record holds." -
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `R-2SM19`: "A launch that never started is classified, and quoted
  from the emulator's screen (a directly integrated agent's from its stderr), only after the host's exit record has been
  processed." - `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, `R-NB4RF` & `R-HD3P3`: "A directly
  integrated agent's agent host has no screen; its excerpt is the last lines of the agent's stderr (R-8SQ2T)." / "Only
  the background observer and an already-dead Stop classification request the quote, and only after proving the shape of
  a never-started launch". (b) Current code directly contradicts them (`handlers.rs:1044,1056,1080,1097,1111`,
  `sweep.rs:2199`, `status.rs:821-824`, `launch_artifacts.rs:63` only read `entry.terminal`). (c) Fix follows directly
  from existing `entry_evidence` and direct-agent runtime status/stderr-tail with no design choice, no spec change, and
  overturning no deliberate code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Recorded under the clearly-settled rule (`R-JDZK3`, `R-2SM19`, `R-NB4RF`, `R-HD3P3`, `R-N0Z5E`):
  - Update `handle_stop_session`'s dead-or-absent branch (`crates/farhelm-supervisor/src/service/handlers.rs:1023-1126`)
    to derive `dead`, `exit_code`, and recorded host address from `entry.direct` as well as `entry.terminal` (reusing
    `status::entry_evidence` / a small helper on `SessionEntry`). - Update the sibling `entry.terminal`-only reads in
    `service/sweep.rs:2199` (exit code), `service/status.rs:821-824` (recorded address), and
    `service/launch_artifacts.rs:63` (`append_launch_excerpt` quoting direct-agent stderr tail per
    `R-2SM19`/`R-NB4RF`). - Add focused regression tests covering Stop on an already-exited direct-agent session with a
    non-zero exit code and with an unconsumed launch spec (wrapper failure with stderr excerpt). - Size gate: ~100 lines
    of diff (code, tests, docs, excluding `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment); if execution
    exceeds this gate, block and return the item to the user. If execution reveals significant complexity the plan
    didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
    Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-direct-agent-restart-swallows-confirm-db-error.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6): - In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1999-2092` (`restart_direct_session`): - When
  `self.store.transition(&id, generation, Transition::ConfirmRunning { address: host.name.as_str().to_string() })`
  returns `Err(error)`, lines 2027-2031 only log `warn!` and set `outcome = LastOutcome::Launching`. - Lines 2048-2090
  publish the new entry with `outcome = LastOutcome::Launching`, drop `spawning`, hint, and end the old agent host. -
  Line 2091 returns `self.with_checkout_metadata(info).await` — i.e., `Ok(SessionInfo)`, reporting `RestartSession` as a
  clean success. - Compare with the terminal-host counterpart `relaunch_into_host`
  (`crates/farhelm-supervisor/src/service/core/host_restart.rs:355-390`), which publishes the new host as
  `LastOutcome::Launching`, drops `spawning`, ends the replaced host, and returns
  `Err(RelaunchFailure::published(error.context("confirming the relaunch in the database; the agent is running and the session lists as unknown until the next observation")))`. -
  Directly violates `CONTRACT/global.md` `R-0GZCQ`: "Every failed operation surfaces a concrete, actionable error in the
  client, and a dialog never closes as though a failed operation succeeded (best-effort exceptions in detail)."
  Confirming a relaunch is not one of `R-0GZCQ`'s best-effort exceptions. - Does not match
  `review_feedback_queue/FILTER.md` ("Rare, self-correcting glitches..." explicitly excludes "success reported for an
  operation that failed"; "Session status and history..." does not cover reporting clean success for a failed mutation
  that closes a dialog as succeeded). - Note on compounding effect: `plans/queue/agent-run-cleanup.md` PR 02
  (`trailing-direct-agent-reload-skips-launch-records.md`) fixes reload finding an unconfirmed direct-agent host from
  its launch record after a supervisor restart, which mitigates the later stranding, but PR 02 does NOT fix
  `restart_direct_session` swallowing the DB error and returning `Ok`. Basis: All three `clearly_settled` conditions
  hold: (a) `CONTRACT/global.md`, `R-0GZCQ` states in so many words (no `open-question:`): "Every failed operation
  surfaces a concrete, actionable error in the client, and a dialog never closes as though a failed operation succeeded
  (best-effort exceptions in detail)." Confirming a restart in the supervisor store is not a best-effort exception. (b)
  Current code (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2027-2031,2091`) contradicts `R-0GZCQ` by
  logging `warn!` and returning `Ok(SessionInfo)`. (c) The fix follows directly from `R-0GZCQ` and the terminal-host
  counterpart in `host_restart.rs:355-390` with no design choice, no spec change, and overturning no deliberate choice
  in code.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Recorded under the clearly-settled rule (`CONTRACT/global.md`, `R-0GZCQ`): - In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`restart_direct_session`, lines 1999-2092), capture the
  `Err(error)` from `Transition::ConfirmRunning`, keep publishing the new direct-agent entry as
  `LastOutcome::Launching`, dropping `spawning`, hinting, and ending the previous host, and then return
  `Err(error.context("confirming the relaunch in the database; the agent is running and the session lists as unknown until the next observation"))`
  matching `crates/farhelm-supervisor/src/service/core/host_restart.rs:355-390`. - Add a focused regression test
  verifying that a `ConfirmRunning` store error during direct-agent Restart publishes the new host as `Launching`, ends
  the old host, and returns an error rather than `Ok`. - Size gate: ~100 lines of diff (code, tests, docs, excluding
  `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment); if execution exceeds this gate, block and return the
  item to the user. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-direct-agent-restart-unwind-order-wrong.md`

- Outcome: `fix code`.
- Assessment: Confirmed on current main (04a8d5a6): - In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1904-1997` (`restart_direct_session`'s failed-spawn
  unwind), compared against `unwind_failed_host_relaunch`
  (`crates/farhelm-supervisor/src/service/core/host_restart.rs:773-838`): 1. **Wrong order (sweep before ending
  remaining host)**: lines 1930-1938 run `super::reap_process_tree` on `scope` BEFORE lines 1959-1970 end
  `HostLeft::MayRemain { socket }` via `self.end_agent_host(&socket, &id)`. It also never fences the launch record's
  starter (`fence_starter` / `confirm_failed_restart_host_gone`) before deciding no host remains. A still-running host
  or second stage can spawn a child after the sweep saw an empty scope. 2. **Treats unconfirmed sweep as definitive
  (violates `R-C0AHZ`)**: lines 1971-1995 branch solely on `remaining` (`None` vs `Some(socket)`), ignoring
  `swept.is_err()`. When `reap_process_tree` fails and `remaining` is `None`, line 1984 still calls
  `self.restore_after_failed_direct_restart(entry, generation, &claim.prior)` (`Store::abort_relaunch`), restoring the
  previous launch in `supervisor.db` and `self.sessions` even though replacement processes in `scope` were not confirmed
  gone. This directly contradicts `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, `R-C0AHZ` ("Only a
  definitive relaunch failure (nothing outside the database left running) restores the previous launch; every other
  outcome keeps the replacement"). 3. **Swallows cleanup failures from the returned error (violates `R-0GZCQ`)**: lines
  1946-1948 (`swept` error) and 1964-1966 (`end_agent_host` error) only log `warn!`; line 1996 returns
  `Err(error.context("starting the restarted agent's host"))` without attaching either cleanup failure. - Note: keeping
  the failed launch record on disk (`R-BQ832` / `R-SQ6T4`) is deliberate for direct agents and stays unchanged;
  `publish_ambiguous_direct_restart` (`direct_agents.rs:2210-2241`) only needs `socket: Option<&Path>` so an unconfirmed
  sweep with no remaining host socket still publishes the replacement launch as `LastOutcome::Launching` (with
  `leave_failed_direct_restart_scope` recorded when `scope.is_some()`). Basis: All three `clearly_settled` conditions
  hold: (a) Explicit rules with no `open-question:`: - `crates/farhelm-supervisor/src/service/core/CONTRACT.md`,
  `R-C0AHZ`: "Only a definitive relaunch failure (nothing outside the database left running) restores the previous
  launch; every other outcome keeps the replacement." - `CONTRACT/global.md`, `R-0GZCQ`: "Every failed operation
  surfaces a concrete, actionable error in the client, and a dialog never closes as though a failed operation
  succeeded." (b) Current code (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1930-1996`) directly
  contradicts both rules (sweeps before ending/fencing a remaining host, rolls back even when `reap_process_tree` fails,
  and drops both cleanup errors from the returned error). (c) Fix follows directly from `R-C0AHZ`, `R-0GZCQ`, and
  `unwind_failed_host_relaunch` (`host_restart.rs:773-838`) with no design choice, no spec change, and overturning no
  deliberate choice in code (preserving `R-BQ832`/`R-SQ6T4`'s launch-record retention).
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Recorded under the clearly-settled rule (`R-C0AHZ`, `R-0GZCQ`, `R-BQ832`): - In
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`restart_direct_session` unwind, lines 1904-1997): 1.
  End `HostLeft::MayRemain { socket }` (and fence the launch record's starter so no second stage can bind) FIRST, before
  removing unconsumed launch files and running `reap_process_tree`. 2. Treat either a failed host end/fence OR a failed
  `reap_process_tree` as an ambiguous relaunch failure: keep the replacement launch under `generation` as
  `LastOutcome::Launching` (extending `publish_ambiguous_direct_restart` to take `Option<&Path>`), record
  `leave_failed_direct_restart_scope` when `scope.is_some()`, and NEVER call `restore_after_failed_direct_restart`
  (`R-C0AHZ`). Keep the launch record on disk per `R-BQ832`/`R-SQ6T4`. 3. Attach any host-shutdown, fence, or
  process-sweep failure detail to the returned error (`R-0GZCQ`), matching `host_restart.rs:789-838`. - Add focused
  regression tests verifying the unwind order, that a failed process sweep keeps the replacement launch as ambiguous
  rather than rolling back, and that cleanup errors appear in the returned error. - Size gate: ~100 lines of diff (code,
  tests, docs, excluding `TRIAGE_OUTCOMES.md`, queue removal, and changelog fragment); if execution exceeds this gate,
  block and return the item to the user. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 05: `trailing-direct-agent-mac-keep-version-inherits-pipes.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-supervisor/src/service/core/direct_agents.rs:695-715 and
  781-785, spawn_direct_agent_in_host runs prepare_launch (wrapping the login shell in
  session_hold::held_window_command, `farhelm internal hold <spec> -- ...`, in the macOS versioned bundle layout) and
  then wraps that command outside it in launch::protocol_stdio_command (`farhelm internal agent-stdio -- ...`).
  launch::exec_protocol_stdio (crates/farhelm-supervisor/src/launch.rs:328-378) dup2s stdout and stdin onto
  PROTOCOL_STDOUT_FD (40) and PROTOCOL_STDIN_FD (41) without FD_CLOEXEC and execs `farhelm internal hold`.
  session_hold::run_hold (crates/farhelm-supervisor/src/session_hold.rs:150-186) calls start_keeper (lines 206-266),
  whose pre_exec closure (lines 233-256) double-forks, calls setsid, redirects 0..2 to /dev/null, and clears FD_CLOEXEC
  on lock_fd and ready_fd, but never closes or marks FD_CLOEXEC on FDs 40 and 41. Thus `farhelm internal keep-version`
  inherits both protocol pipes before launch::take_protocol_stdio (launch.rs:396-428) runs in the shim. Verified normal
  child exit is NOT blocked (crates/agent-host/CONTRACT.md R-W8GJX journals child exit independently of stdout EOF, and
  session_hold.rs:379-454 watches the watched PID via macOS kqueue EVFILT_PROC/NOTE_EXIT). While the keeper lives (100
  ms–1 s polling `.launched`, or for the whole run if best-effort mark_launched fails at session_hold.rs:127-129 or
  shell startup execs another shell per R-JFMA1), it keeps both pipe ends open, suppressing agent-host
  StreamClosed(Stdout) (R-8SQ2T) and stdin EPIPE (R-650Q4) if a live agent closes its streams without exiting. R-HRGEV
  (crates/farhelm-supervisor/src/launch/CONTRACT.md:132-145) accepts pipe inheritance only for daemons left behind by
  the user's login-shell startup files, not Farhelm's own keep-version helper. Not covered by BUGS.md, FILTER.md, or any
  unlanded plan in plans/queue/.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Closing two descriptors before exec in the Mac
  version-keeper helper is a tiny, low-risk fix that keeps Farhelm's own helper from holding protocol pipes open.) on
  the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-supervisor/src/session_hold.rs::start_keeper's pre_exec closure (lines
  233-256), close or mark FD_CLOEXEC on crate::launch::PROTOCOL_STDOUT_FD and crate::launch::PROTOCOL_STDIN_FD (ignoring
  EBADF for terminal launches and ensuring neither collides with lock_fd or ready_fd). Add regression coverage verifying
  that `keep-version` started behind `farhelm internal agent-stdio` does not inherit the parked protocol descriptors. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-direct-agent-startup-reclaim-and-record-handling.md`

- Outcome: `fix code`.
- Assessment: All 4 bundled sub-items confirmed on main (04a8d5a6) across crates/farhelm-supervisor/src/service/core.rs,
  core/direct_agents.rs, and core/host_reclaim.rs: (1) Startup takeover race (g15/f6 #1, g16/f5 #1): core.rs:8555-8559
  runs reclaim_orphaned_hosts, reclaim_orphaned_agent_hosts, and retry_pending_scope_cleanups concurrently in
  tokio::join!; unlike host_reclaim.rs:653-656, reclaim_orphaned_agent_hosts (direct_agents.rs:2257-2325) does not read
  pending_scope_cleanups() and calls AgentConnection::connect_with (take-over) at line 2305 on every socket not in
  self.sessions (empty for a deleted session), racing retry_pending_scope_cleanups and violating
  host_launch/INTERNALS.md R-3QJK3 ("host reclaim leaves its record and socket to the retry"). (2) Stale unbacked agent
  .host records never cleared (g15/f6 #2, g16/f5 #2): host_reclaim.rs:686-688 skips is_agent_launch_record(&path), and
  reclaim_orphaned_agent_hosts only scans <state>/agents/ sockets and reads recorded_session_ids() by filename without
  ever settling or removing stale .host files in <state>/launch/, contradicting host_handover/CONTRACT.md R-QGMNC ("the
  start after the host ends clears its record. ... An agent host whose session only its launch records know is left
  running the same way, without the warning"). (3) Missing per-socket deadline timeouts and panic isolation (g16/f5 #3):
  direct_agents.rs:2291-2324 only checks Instant::now() >= deadline at loop top without
  tokio::time::timeout_at(deadline, ...) around connect_with/shutdown or spawning an isolated task, contradicting
  host_handover/CONTRACT.md R-S9BVK ("what is still running at the budget is dropped, logged and left for the next
  start, as is the work of any task that panics... The agent-host reclaim (R-45HRB) runs beside it under the same
  deadline"). (4) Silent skip of corrupted or newer-version launch records on Restart (g16/f11):
  read_agent_launch_record (direct_agents.rs:161-173) returns Ok(None) whenever an existing file's first line is not
  AGENT_RECORD_HEADER, and settle_earlier_agent_hosts (direct_agents.rs:1180-1182) silently continues on Ok(None)
  instead of failing closed as direct_launch_evidence (1054-1063) and settle_failed_direct_restart_host (1372-1377) do,
  violating host_launch/CONTRACT.md R-RZ3CE and direct_agent/INTERNALS.md R-BQ832. Not covered by
  plans/queue/agent-run-cleanup.md (which explicitly forbids expanding startup cleanup, and whose PR 05 addresses only
  the current_generation exemption, not unreadable/newer-version record headers).
- Decision: Accepted Q2 per-item recommendation (`fix code`: All four sub-issues are clear violations of existing
  supervisor cleanup and Restart-safety rules, and aligning direct-agent reclaim with the terminal-host reclaim keeps
  startup cleanup predictable and safe.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Fix all 4 defects in supervisor direct-agent startup reclaim and record settlement: (1) exclude
  pending scope-cleanup sockets/records in reclaim_orphaned_agent_hosts (or serialize with retry_pending_scope_cleanups)
  per R-3QJK3; (2) settle and remove stale unbacked agent .host launch records whose host is confirmed gone per R-QGMNC
  (or explicitly narrow R-QGMNC if the maintainer prefers not to); (3) run reclaim_orphaned_agent_hosts under
  tokio::time::timeout_at(deadline, ...) in a panic-isolated task per R-S9BVK and R-45HRB; (4) fail closed in
  settle_earlier_agent_hosts when a non-tab launch record exists on disk but read_agent_launch_record returns Ok(None)
  (corrupted or newer-version header) per R-RZ3CE and R-BQ832. Add regression tests for each case. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-direct-agent-host-connection-and-shutdown-bugs.md`

- Outcome: `fix spec+code`.
- Assessment: All 3 of 3 sub-items confirmed on main (04a8d5a6): 1. (g15/f1)
  crates/farhelm-supervisor/src/hosts/agent_client.rs:301-312: AgentConnection::connect_with maps every Err(error) from
  its initial connection.info(...) to ConnectError::Unavailable { reason: Unavailable::Malformed(format!("its first Info
  failed: {error}")), peer }, even for ClientError::Timeout, Closed, Io, or Host. Current callers
  (direct_agent/runtime.rs:1936-1943, service/core/direct_agents.rs) retry all non-Gone errors and format the error
  string, so impact today is a misleading "malformed" diagnostic on timeout/close/I/O plus a latent bug if callers later
  treat Unavailable::Malformed as non-passing (as hosts/terminal.rs does). 2. (g15/f4) Two coupled issues: (a)
  crates/farhelm-supervisor/src/service/core.rs:8281-8289 (hold_settled) treats PendingPane::Direct as settled when
  status.link == Link::Closed. During stop_in_order (core.rs:17173-17199), checkpoint_hosts_for_exit sets stopping =
  true BEFORE wait_for_pending_holds runs; any late direct-agent create/Restart reaching publishable_direct
  (direct_agents.rs:1001-1010) while stopping == true has host.handle.close() called immediately even though its host is
  still alive and starting, causing hold_settled to stop waiting for `.held` prematurely. Note that
  installation/CONTRACT.md R-PZH2F simultaneously states "including ones still being created when the stop begins" and
  "or whose runtime was closed, needs no wait" (reflecting the failed-start/Delete case, not shutdown-closed runtimes),
  while R-BBM85 accepts that an unheld launch fails visibly on prune. (b) direct_agent/INTERNALS.md R-4TAK1 (and
  direct_agents.rs:44-46) states "An orderly supervisor stop closes every runtime while the terminal hosts' checkpoints
  are gathered", contradicting stop_in_order (core.rs:17190-17199), which actually runs close_direct_agents AFTER
  wait_for_pending_holds alongside close_host_terminals under HOST_CLOSE_WAIT (1 s) rather than alongside
  checkpoint_hosts_for_exit (10 s). 3. (g15/f9) crates/farhelm-supervisor/src/hosts/spawn.rs:619 and 733-769:
  end_unreported_host (shared by both Flavor::Terminal and Flavor::Agent) encodes take-over Hello + Shutdown with
  terminal_host::protocol::encode_client and terminal_host::protocol::PROTOCOL_VERSION instead of the fixed version-1
  lifecycle codec (hosts/lifecycle.rs, R-6Z86Z, R-B2T5W). Works today only because both hosts are at protocol version 1,
  with no guard against a future terminal-host protocol bump. None of the 3 sub-items is fixed on main, in BUGS.md,
  covered by FILTER.md, or covered by any unlanded plan in plans/queue/.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: All three fixes are small and straightforward, clean
  up a real spec-versus-code contradiction in orderly shutdown, and prevent a silent compatibility break when the
  terminal-host protocol version eventually bumps.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: 1. Map ClientError variants in hosts/agent_client.rs::AgentConnection::connect_with to matching
  Unavailable variants (Timeout, Closed, Io, Refused, Malformed) with unit test coverage. 2. In
  service/core.rs::hold_settled, do not treat a shutdown-induced runtime close (publishable_direct when stopping) as
  settled before the `.held` mark appears or the agent ends; update direct_agent/INTERNALS.md R-4TAK1,
  installation/CONTRACT.md R-PZH2F, and direct_agents.rs:44-46 to match stop_in_order's actual phase order (closing
  direct runtimes after wait_for_pending_holds) and distinguish shutdown-closed runtimes from failed-start/Delete
  closes. 3. In hosts/spawn.rs::end_unreported_host, encode Hello + Shutdown using the fixed version-1 lifecycle codec
  (hosts/lifecycle.rs) instead of terminal_host::protocol::PROTOCOL_VERSION. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-direct-agent-supervisor-status-and-exit-bugs.md`

- Outcome: `fix code`.
- Assessment: All 5 of 5 sub-items confirmed on main (04a8d5a6), all stemming from supervisor paths inspecting only
  entry.terminal (which is always None for direct agents whose host lives in entry.direct): 1. (g15/f11)
  crates/farhelm-supervisor/src/service/core.rs:10827-10839: replay_created_session computes terminal_missing via
  super::status::agent_terminal_missing(entry.terminal.as_ref()), unconditionally returning terminal_missing: true for
  replayed keyed creates of live direct-agent sessions. Contradicts direct_agent/CONTRACT.md R-KS6WW and
  service/core/CONTRACT.md R-NMG3V. (Note: plans/queue/agent-run-cleanup.md PR 07 fixes Restart replies, not
  replay_created_session.) 2. (g17/f1) crates/farhelm-supervisor/src/service/ticker.rs:1097-1103: publish_held_for_ended
  checks only entry.terminal.as_ref().map(|host| host.evidence()), so every live direct agent evaluates ended = true on
  the next 2 s tick after direct_agents_pass (lines 1182-1226) holds an activity advance, causing immediate per-session
  SQLite writes and hint_sessions_changed() calls instead of waiting for flush_held_activity. Contradicts
  service/status/INTERNALS.md R-3YG7J and service/status/CONTRACT.md R-R1Z4Y. Fixing publish_held_for_ended to use
  entry_evidence also requires direct_agents_pass to flush held activity promptly on Working -> Idle/Waiting transitions
  to preserve R-88N50. 3. (g17/f4) crates/farhelm-supervisor/src/service/launch_artifacts.rs:59-77:
  append_launch_excerpt checks only entry.terminal, returning detail unchanged for direct agents; service/status.rs:795
  and 818-825 then commit that excerpt-free wrapper failure as LastOutcome::Error, permanently masking
  direct.status().core.error (which carries the stderr excerpt) because status.rs:248-255 gives LastOutcome::Error
  precedence. Also confirmed in already-dead StopSession (service/handlers.rs:897-906, 1080-1115): probe is always
  TerminalProbe::Gone for direct agents, so dead is false and wrapper_failure_detail / append_launch_excerpt / exit_code
  are bypassed. Contradicts service/status/CONTRACT.md R-NB4RF, R-HD3P3, and hosts/CONTRACT.md R-2SM19. Note: CoreStatus
  (direct_agent/runtime.rs:387-402) does not currently expose the bounded stderr tail separately from core.error, so a
  small accessor on DirectAgentHandle/CoreStatus is needed. 4. (g17/f5)
  crates/farhelm-supervisor/src/service/status.rs:818-825 (and service/handlers.rs:1044-1047, 1111-1114):
  Transition::SentinelError populates address only from entry.terminal. If a direct Restart's ConfirmRunning write
  failed or an ambiguous Restart left terminal_address = '', committing SentinelError leaves terminal_address empty on
  disk so reload_sessions cannot find the still-running host by address (impacting CONTRACT/direct-agents.md R-0HQSX).
  (plans/queue/agent-run-cleanup.md PR 02 recovers unconfirmed launches from launch records on reload, but does not fix
  SentinelError omitting the socket address.) 5. (g17/f8) crates/farhelm-supervisor/src/service/sweep.rs:2199 (and
  service/handlers.rs:1056, 1097): stop_live_agent and already-dead StopSession read exit_code only from entry.terminal,
  committing StopCompleted / ObservedExit with exit_code: None even when entry.direct already observed core.exit.code
  (lost durably if the host ends or supervisor restarts before a later tick enriches it).
  (plans/queue/agent-run-cleanup.md PR 04 adds child PID sweep roots, not exit_code recording.) None of the 5 sub-items
  is fixed on main, in BUGS.md, or covered by FILTER.md or plans/queue/.
- Decision: Accepted Q2 per-item recommendation (`fix code`: All five are clear, self-contained parity bugs where
  existing supervisor logic forgot to check direct-agent runtimes, and three of them directly contradict current module
  specification rules.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Fix all five entry.terminal-only oversights for direct agents in the supervisor: 1. In
  service/core.rs::replay_created_session, compute terminal_missing using entry.direct (host_missing()) before falling
  back to entry.terminal, matching initial create and listing (R-KS6WW, R-NMG3V). 2. In
  service/ticker.rs::publish_held_for_ended, use service/status.rs::entry_evidence(entry) so live or unattributed direct
  agents are not treated as ended; in direct_agents_pass, publish held activity promptly when direct_work_starts is true
  or when direct state transitions to Idle/Waiting so R-88N50 is preserved alongside R-3YG7J and R-R1Z4Y. 3. Expose the
  bounded stderr excerpt (once core.exit is set, under the 5-line/500-byte R-J2H06 bound) from
  DirectAgentHandle/CoreStatus, quote it in service/launch_artifacts.rs::append_launch_excerpt for entry.direct
  (R-NB4RF, R-2SM19), and handle already-dead direct agents in service/handlers.rs StopSession (lines 1080-1125) for
  wrapper_failure_detail and excerpt quoting (R-HD3P3). 4. Populate Transition::SentinelError { address } in
  service/status.rs:821 and service/handlers.rs:1044,1111 from entry.direct's recorded socket name when entry.terminal
  is None (R-0HQSX). 5. Read exit_code from entry.direct (core.exit.code) as well as entry.terminal via a shared helper
  in service/sweep.rs::stop_live_agent and service/handlers.rs:1056,1097. Add focused regression tests for each of the
  five fixes. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-direct-agent-supervisor-tab-restart-lock-bugs.md`

- Outcome: `fix code`.
- Assessment: All 3 of 3 sub-items exist in code on main (04a8d5a6), with one reachability nuance in sub-item 3: 1.
  (g15/f7) Confirmed: crates/farhelm-supervisor/src/service/core.rs:14691-14704 (open_tab) admits both Link::Connecting
  and Link::Connected for direct-agent entries. Because reload starts direct runtimes asynchronously in Link::Connecting
  (and connect_with / checkpoint adoption can take up to REFUSAL_WINDOW 3 s or CONNECT_DEADLINE 5 s), calling open_tab
  during that window opens a shell tab beside a gone (restart-gap) or unreadable direct-agent host, violating
  crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md R-HHQBD ("Opening a tab requires the agent's host
  (terminal host or agent host) to still run (its program or its final screen or transcript); an ended host is the
  restart gap and an unreadable one refuses the open"). Also confirmed minor wording nit at core.rs:14665 ("agent
  terminal host" for direct agents). Fix has a design choice: bounded brief wait for Link::Connecting to settle vs
  immediate refusal while unadopted. 2. (g16/f1) Confirmed:
  crates/farhelm-supervisor/src/service/core/direct_agents.rs:2161-2202 (reopen_previous_runtime) and 2210-2241
  (publish_ambiguous_direct_restart) check !self.hosts_stopping() and call start_direct_runtime BEFORE acquiring
  self.sessions.lock().await, unlike publishable_direct (lines 1001-1010) and checkpoint_hosts_for_exit_with_slots
  (which sets stopping = true under self.sessions.lock().await). Directly violates direct_agent/INTERNALS.md R-4TAK1
  ("The stop sets `stopping` under the session map's lock before it closes anything, so a create or Restart that
  publishes a runtime afterwards must close it at publication (`publishable_direct`)"). 3. (g17/f7) Partly confirmed /
  nuanced: - Confirmed: crates/farhelm-supervisor/src/agent_kind/mod.rs:2330-2338 (IntegrationSnapshot::restart_offer)
  short-circuits StreamKind::DirectAgent to Some(_) => RestartOffer::Resume without calling accepts_stored_conversation
  (contradicting agent_kind/INTERNALS.md R-V4QDG and R-HN4DH, and leaving AgentKind::AntigravityAcp at line 2400
  unreachable dead code). - Confirmed: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1716-1724
  (restart_direct_session) uses snapshot.captured_conversation and old_status.core.conversation without filtering
  through accepts_stored_conversation / accepts_reported_conversation, and acp.rs:893-898 (opened) stores raw
  result.session_id without calling adapter.accepts_conversation (unlike new_conversation_opened for /clear at
  acp.rs:1379, which does validate). - Nuance on reachability: in shipped callers (service/core.rs:13017-13067), if
  record_direct_conversation refused to store a raw ID and no prior capture exists, snapshot.restart_offer is
  NotCaptured and core.rs refuses plain Restart and unnamed Restart with BEFORE calling restart_direct_session (while
  named Restart with uses named.conversation, not old_status.core.conversation). Thus the unvalidated in-memory fallback
  is blocked by the caller's offer gate today, though invalid/reserved stored values bypass both restart_offer and
  restart_direct_session. None of the 3 sub-items is fixed on main, in BUGS.md, covered by FILTER.md, or covered by any
  unlanded plan in plans/queue/.
- Decision: Accepted Q2 per-item recommendation (`fix code`: All three are small, clean guard fixes that bring the code
  into compliance with existing supervisor rules; waiting briefly when opening a tab on a still-connecting direct agent
  avoids spurious failures right after creating a session while still refusing gone or unreadable hosts.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: 1. In service/core.rs::open_tab (lines 14691-14704), do not admit Link::Connecting
  unconditionally (R-HHQBD): either wait briefly (bounded) on direct.subscribe_status() for Link::Connecting to resolve
  (refusing as unreadable if still connecting) or refuse Link::Connecting when unadopted; also fix the "agent terminal
  host" wording at line 14665 for direct agents. 2. In service/core/direct_agents.rs::reopen_previous_runtime (lines
  2161-2202) and publish_ambiguous_direct_restart (lines 2210-2241), check self.hosts_stopping() (or route through
  publishable_direct) while holding self.sessions.lock().await before inserting the runtime (R-4TAK1). 3. In
  agent_kind/mod.rs::IntegrationSnapshot::restart_offer (lines 2330-2338), validate captured with
  accepts_stored_conversation(self.kind, id) before returning RestartOffer::Resume (R-V4QDG, R-HN4DH), and in
  direct_agents.rs::restart_direct_session (lines 1716-1724) filter snapshot.captured_conversation with
  accepts_stored_conversation and old_status.core.conversation with accepts_reported_conversation. Add focused unit
  tests for all three guards. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

#### PR 10: `trailing-restart-link-recheck.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` `R-BQ832`
  (lines 138-149) states in so many words (no `open-question:`): "Refusals come before anything stops: a switch between
  a directly integrated agent and a terminal agent, and a runtime that cannot tell whether its agent runs. One still
  connecting or reconnecting is refused with \"try again shortly\", as Stop refuses it... One that has stopped retrying
  its host is refused with or without consent, sweeping nothing and leaving the host untouched (R-HADPJ), and the
  refusal names only what the user can do about the cause." Current code in
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1714-1769` contradicts this: 1.
  `direct_restart_may_stop(old_status.as_ref())?` is called once at line 1733 before async directory checks
  (`ensure_cwd_usable`, `ensure_cwd_identity`) and store access (`session_token`) at lines 1735-1748. 2. During those
  awaits, connection loss (`runtime.rs:2263` -> `1966-1975`) or an unusable host (`runtime.rs:1953-1961`) publishes
  `Link::Unavailable` while keeping the earlier caught-up `core` installed with `replaying == false`. 3. At line 1757,
  Restart re-samples `link = old.as_ref().map(|old| old.status().link)` and passes it to `restart_carry`
  (`direct_agents.rs:367-411`), which ONLY inspects `link` when `run.replaying` is true (line 378). When `replaying` is
  false, `restart_carry` ignores `Link::Unavailable` / `Link::Connecting` / `Link::Closed` and returns
  `Ok(run.transcript)`, proceeding to `detach_for_restart`, `old.close()`, and `sweep_before_direct_restart` (lines
  1766-1829). Not covered by `plans/queue/agent-run-cleanup.md` PR 06
  (`trailing-direct-agent-restart-drops-consent-recheck.md`), whose acceptance criteria only require rechecking working
  consent (`R-2AHS7`/`R-BB0YW`) and do not require re-enforcing `R-BQ832`'s link availability refusal (which applies
  even WITH stop consent or when `Stopped::NewerCheckpoint` holds under `R-HADPJ`). (Note: both fixes touch
  `restart_direct_session`, so execution should coordinate cleanly with `agent-run-cleanup.md` PR 06.) Meets all three
  conditions of `clearly_settled`: `R-BQ832` explicitly requires refusing connecting/reconnecting/stopped-retrying
  runtimes before stopping anything, code contradicts it on the second status sample, and calling
  `direct_restart_may_stop` on the freshly read status right before detaching/closing follows directly with no design
  choice or spec change. Bucket note: kept `other` for the narrow async timing window, with `could_be_highest: true`
  surfaced because proceeding after losing host visibility risks stopping an agent that started working without consent
  or stopping a host now owned by a newer Farhelm (`R-HADPJ`). Basis: Clearly settled under
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` `R-BQ832` (no `open-question:`): "Refusals come before
  anything stops: ... a runtime that cannot tell whether its agent runs. One still connecting or reconnecting is refused
  with \"try again shortly\", as Stop refuses it ... One that has stopped retrying its host is refused with or without
  consent, sweeping nothing and leaving the host untouched (R-HADPJ)". Current code in
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:378-410, 1756-1769` samples `old.status().link` before
  detaching/closing but skips checking it unless `run.replaying` is true. Re-running `direct_restart_may_stop` on the
  fresh status fixes this directly with no design choice or spec change. Not covered by
  `plans/queue/agent-run-cleanup.md` PR 06, which only specifies rechecking working consent (`R-2AHS7`/`R-BB0YW`).
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: In `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`restart_direct_session`),
  re-read the runtime's full `DirectStatus` right before detaching viewers and closing the old runtime (alongside
  `carried_run`), and enforce `direct_restart_may_stop` on that fresh status so `Link::Connecting`, `Link::Unavailable`
  (both retrying and `stopped: Some(_)`), and `Link::Closed` are refused per `R-BQ832` even when `run.replaying` is
  false and even with `stop_if_running: true`. Add a focused regression test covering connection loss during Restart's
  pre-detach checks while a caught-up core remains installed. Size gate: block and return to the maintainer if the diff
  exceeds about 100 lines (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`, queue removal, and changelog
  fragment). If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

Found one major cross-PR scope duplication (PR 08 sub-items 3-5 duplicate all of PR 02; under execute-outcomes.md's
one-PR-per-outcome rule, PR 02 should land the shared fixes and PR 08 should narrow its code diff to
replay_created_session and ticker.rs), four concrete reuse opportunities (hosts::stop::after_shutdown/ended/signal and
host_launch::end_adopted_process in PR 01; launch_excerpt_of_text, DirectAgentHandle accessor without mutating
golden-pinned CoreStatus, and existing status::entry_terminal_missing/entry_evidence in PR 02/08; a small shared
settle_agent_launch_record helper across PR 04/06; and hosts/lifecycle.rs fixed frames in PR 07), two close
reuse-vs-separation calls (no new in-band Shutdown RPC channel in DirectAgentHandle for PR 01; keeping top-level
agent-host reclaim separate from host_reclaim.rs for R-CZJE4 directory-failure isolation in PR 06), and three
correctness traps (never signaling unreadable agent tags in PR 01; keeping PendingPane::Direct non-owning in PR 07; and
leaving acp.rs::opened unguarded in PR 09). All product decisions are already settled in outcomes.md.

PR 01: Record adopted_process on DirectAgentHandle in direct_agent/runtime.rs::serve (only after tag_refusal passes);
generalize hosts/stop.rs::after_shutdown to Result<(), ClientError> and add shut_down_agent reusing ended/signal;
parameterize service/core/host_launch.rs::end_adopted_process; extend direct_agents.rs::end_agent_host and the
recorded-direct teardown path added by agent-run-cleanup.md PR 03 in service/session_hosts.rs (refusing
foreign/unreadable tags per end_host_tagged_for and Stopped::NewerTag, keeping agent_host_shutdown_fault
short-circuiting); update service/sweep/CONTRACT.md R-FYA95. PR 02: Add DirectAgentHandle::stderr_tail_text (leaving
CoreStatus unchanged per golden views), expose service/status.rs::entry_evidence and add SessionEntry
exit-code/recorded-address helpers, then update service/handlers.rs:1023-1126, service/sweep.rs:2199,
service/status.rs:821-824, and service/launch_artifacts.rs::append_launch_excerpt (reusing launch_excerpt_of_text). PR
03: Capture ConfirmRunning Err in direct_agents.rs::restart_direct_session:1999-2092 and return Err(error.context(...))
after publishing LastOutcome::Launching and ending the old host, matching host_restart.rs:355-390. PR 04: Extract
settle_agent_launch_record in direct_agents.rs (reusing host_launch::fence_starter + STRAY_WAIT +
AgentConnection::connect_with); reorder restart_direct_session unwind (1904-1997) to end/confirm host gone before
removing unconsumed files and running reap_process_tree, extend publish_ambiguous_direct_restart to Option<&Path>, and
attach cleanup errors matching host_restart.rs:773-838. PR 05: Set FD_CLOEXEC via libc::fcntl on
launch::PROTOCOL_STDOUT_FD and PROTOCOL_STDIN_FD in session_hold.rs::start_keeper pre_exec (skipping lock_fd/ready_fd,
ignoring EBADF). PR 06: Keep reclaim_orphaned_agent_hosts top-level isolated from host_reclaim.rs (R-CZJE4), exclude
pending_scope_cleanups() records/sockets, settle unbacked agent .host records via PR 04's settle_agent_launch_record and
host_reclaim::remove_record, wrap discovery and per-item JoinSet work in panic-isolated tasks under
tokio::time::timeout_at(deadline, ...), and fail closed on corrupt/unknown headers in read_agent_launch_record /
settle_earlier_agent_hosts. PR 07: Map ClientError to matching Unavailable variants in hosts/agent_client.rs:301-312;
expose hosts/lifecycle.rs::hello() + SHUTDOWN_FRAME for hosts/spawn.rs::end_unreported_host; add a non-owning
Arc<AtomicBool> shutdown-closed flag in PendingPane::Direct / publishable_direct for service/core.rs::hold_settled and
align direct_agent/INTERNALS.md R-4TAK1, installation/CONTRACT.md R-PZH2F, and direct_agents.rs:44-46. PR 08: Scope code
changes to the two items not already delivered by PR 02: use existing service/status.rs::entry_terminal_missing in
service/core.rs::replay_created_session:10837, and use service/status.rs::entry_evidence + publish_held_activity in
service/ticker.rs (publish_held_for_ended and direct_agents_pass); add any missing observer-path regression test for
sub-items 3-5. PR 09: Bounded wait on direct.subscribe_status() for Link::Connecting in
service/core.rs::open_tab:14665,14691-14704; move !self.hosts_stopping() and start_direct_runtime inside
self.sessions.lock().await in reopen_previous_runtime and publish_ambiguous_direct_restart; validate conversation IDs
with accepts_stored_conversation/accepts_reported_conversation in agent_kind/mod.rs::restart_offer and
direct_agents.rs::restart_direct_session (leaving direct_agent/acp.rs::opened intact). PR 10: Re-read old.status()
alongside carried_run() at the pre-detach handoff point added by agent-run-cleanup.md PR 06 in
direct_agents.rs::restart_direct_session and enforce direct_restart_may_stop(fresh_status.as_ref())?.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with
`cargo xtask records path plan/direct-agent-supervisor-lifecycle` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open
`plan/direct-agent-supervisor-lifecycle/*` PRs exist on GitHub, read the entire log, all open
`plan/direct-agent-supervisor-lifecycle/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against
GitHub (GitHub is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`,
"Executing one plan", step 7 before doing new work. If neither exists, this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/direct-agent-supervisor-lifecycle/*` PRs when resuming, after a
  careful rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/direct-agent-supervisor-lifecycle/<nn>-<short-name>` (for example
  `plan/direct-agent-supervisor-lifecycle/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/direct-agent-supervisor-lifecycle/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/direct-agent-supervisor-lifecycle executor -m 'push <bookmark>'`), then
  push the bookmark, and log the pushed commit ID in `plan/direct-agent-supervisor-lifecycle`'s `log.md`
  (`plans/.agents/executing.md`, step 9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-direct-agent-supervisor-lifecycle-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/direct-agent-supervisor-lifecycle` record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/direct-agent-supervisor-lifecycle`'s `log.md` as they happen with
a scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/direct-agent-supervisor-lifecycle/*` PRs (open, not ready,
not merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/direct-agents.md CONTRACT/global.md CONTRACT/sessions-delete.md crates/agent-host/CONTRACT.md crates/farhelm-supervisor/src/agent_kind/mod.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/INTERNALS.md crates/farhelm-supervisor/src/hosts/CONTRACT.md crates/farhelm-supervisor/src/hosts/agent_client.rs crates/farhelm-supervisor/src/hosts/spawn.rs crates/farhelm-supervisor/src/launch.rs crates/farhelm-supervisor/src/launch/CONTRACT.md crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/service/core/CONTRACT.md crates/farhelm-supervisor/src/service/core/direct_agents.rs crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md crates/farhelm-supervisor/src/service/core/host_restart.rs crates/farhelm-supervisor/src/service/handlers.rs crates/farhelm-supervisor/src/service/launch_artifacts.rs crates/farhelm-supervisor/src/service/session_hosts.rs crates/farhelm-supervisor/src/service/status.rs crates/farhelm-supervisor/src/service/status/CONTRACT.md crates/farhelm-supervisor/src/service/sweep.rs crates/farhelm-supervisor/src/service/sweep/CONTRACT.md crates/farhelm-supervisor/src/service/ticker.rs crates/farhelm-supervisor/src/session_hold.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part sessions-delete
python3 -B scripts/spec-for --part sessions-restart
python3 -B scripts/spec-for --part sessions-lifecycle
python3 -B scripts/spec-for --part process-cleanup
python3 -B scripts/spec-for --part durability-and-upgrades
```

### Must honor

- R-0GZCQ (CONTRACT/global.md): Every failed operation surfaces a concrete error and never closes a dialog as succeeded.
- R-7NVTN (INTERNALS.md): No new unapproved start-up sweeps or inter-process locking beyond approved R-45HRB and
  R-TTSY5.
- R-K3WPG (CONTRACT/sessions-delete.md): Delete removes the session and its stored state in any state.
- R-W1MDY (CONTRACT/sessions-delete.md): Delete gives a live direct agent its grace, confirms the tree gone, and ends
  its host before removing the row.
- R-5519D (CONTRACT/durability-and-upgrades.md): Orderly supervisor restarts never interrupt running sessions.
- R-75ND8 (CONTRACT/sessions-restart.md): Restart preserves the session's conversation and never silently starts fresh.
- R-2AHS7 (CONTRACT/sessions-restart.md): Supervisor re-checks working consent before stopping an agent on Restart.
- R-KZ016 (CONTRACT/sessions-restart.md): Definitive failed Restart keeps the previous host; ambiguous failure does not
  restore the old run.
- R-NDD3T (CONTRACT/session-status-row.md): Direct-agent status vocabulary matches product definitions.
- R-RSKP3 (CONTRACT/session-status-row.md): Exited sessions preserve their actual exit code when known.
- R-ZKTPS (CONTRACT/session-status-row.md): User stops commit accurate stop annotations.
- R-20VZQ (CONTRACT/session-status-row.md): Pending stop excludes terminal-based launch error inference while preserving
  direct shim failure reports.
- R-158VX (CONTRACT/session-creation.md): Failed direct-agent protocol start/stream loss shows Error even after exit;
  startup Stop stays Exited.
- R-XSS0B (CONTRACT/terminal-core.md): Never-started launch excerpt stays bounded to last 5 nonblank lines and 500
  escaped UTF-8 bytes.
- R-6EZDQ (CONTRACT/process-cleanup.md): Stop, Restart, and Delete reap session-owned descendants within containment
  limits.
- R-A2RY0 (CONTRACT/process-cleanup.md): Unconfirmed cleanup fails visibly rather than claiming cleanup succeeded.
- R-TMNM3 (CONTRACT/process-cleanup.md): Cleanup counts as confirmed only when every mechanism used confirms it.
- R-R9RPJ (CONTRACT/host-operation-waits.md): Terminal I/O and attaches never wait on management operations or bounded
  waits.
- R-1QVQG (CONTRACT/host-operation-waits.md): Session status and listings never wait on management operations.
- R-66XZH (crates/terminal-host/CONTRACT.md): Host protocol only grows and fixed v1 lifecycle exchange works with every
  shipped host.
- R-906SP (crates/terminal-host/CONTRACT.md): Every client keeps working with every shipped host version.
- R-SCC4F (crates/farhelm-supervisor/src/hosts/CONTRACT.md): A host counts as stopped only once its process or socket is
  confirmed gone, not on Goodbye/EOF alone.
- R-J8B55 (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Unresponsive host fallback sends SIGTERM, SIGCONT, then
  SIGKILL after 5 s.
- R-BY6RJ (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Verified signals re-check start identity and trailing
  `--socket <path>` before every signal.
- R-ESHTV (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Connect errors classify accurately into Gone, Busy, and
  Unavailable variants.
- R-B2T5W (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Host shutdown uses the fixed version-1 lifecycle codec
  independent of later terminal-host versions.
- R-JDZK3 (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Processed exit record yields an exit with its exit code.
- R-2SM19 (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Never-started direct-agent launch errors quote stderr only
  after the exit record is processed.
- R-VH7R6 (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Already-dead Stop waits briefly for the exit record and
  records shim sentinels immediately without quoting.
- R-CXYPQ (crates/farhelm-supervisor/src/hosts/CONTRACT.md): Direct-agent hold wait counts any `.held` mark at the
  launch's path.
- R-HRGEV (crates/farhelm-supervisor/src/launch/CONTRACT.md): Parked protocol descriptors 40 and 41 reach only the
  agent, never Farhelm's keep-version helper.
- R-HWJTJ (crates/farhelm-supervisor/src/launch/CONTRACT.md): Launch errors classify from shim sentinels or full
  never-started wrapper shape, never raw exit codes.
- R-ABQ2M (crates/farhelm-supervisor/src/launch/CONTRACT.md): Pending user Stop excludes inferred launch errors while
  still admitting direct shim sentinels.
- R-J7NRA (crates/farhelm-supervisor/src/launch/INTERNALS.md): Sentinel-less launch error requires the full evidence
  shape (owned dead host, unconsumed spec, no sentinel).
- R-R602C (crates/farhelm-supervisor/src/installation/CONTRACT.md): Mac version-keeper stays detached with `/dev/null`
  streams and session markers.
- R-N0Z5E (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Direct-agent runtime status keeps stop annotations
  and exit codes in precedence order.
- R-KS6WW (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): `terminal_missing` is false while a direct-agent
  host/runtime serves the session.
- R-8SQ2T (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Stdout EOF without exit within 5 s reports Error
  quoting bounded stderr lines.
- R-HADPJ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): Unreadable checkpoints leave the agent host running
  and untouched.
- R-1PMHJ (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md): Reload adopts `agent_host` rows from their recorded
  socket address.
- R-NMG3V (crates/farhelm-supervisor/src/service/core/CONTRACT.md): `SessionInfo::terminal_missing` reflects the agent
  host on create replays as well as creates and listings.
- R-C0AHZ (crates/farhelm-supervisor/src/service/core/CONTRACT.md): Only a definitive relaunch failure (nothing left
  running outside the DB) restores the previous launch.
- R-F9K19 (crates/farhelm-supervisor/src/service/core/CONTRACT.md): `RestartOffer::Resume` requires a valid accepted
  captured conversation ID.
- R-HHQBD (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Opening a shell tab requires the agent
  host to still be running; gone is restart gap and unreadable refuses.
- R-RZ3CE (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Restart settles newer launch records
  fail-closed before stopping anything.
- R-BB0YW (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Restart re-checks working consent after
  settling earlier records.
- R-5S878 (crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md): Restart ends the old host once the new
  launch is published, including when only confirmation DB write failed.
- R-RZQAY (crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md): Failed Restart unwind confirms
  replacement host ended before removing unconsumed launch files and sweeping.
- R-SQ6T4 (crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md): Pending Restart scope cleanup is
  recorded only when the session was deleted meanwhile.
- R-3QJK3 (crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md): Host reclaim leaves pending Restart
  scope-cleanup records and sockets to the startup retry.
- R-QGMNC (crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md): Record-only agent hosts stay running
  without warning, and the start after the host ends clears its record.
- R-S9BVK (crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md): Startup reclaim runs within its shared
  60 s budget with panic isolation and never blocks supervisor startup.
- R-ZBTJ4 (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md, not routed): Agent-host startup
  reclaim runs concurrently with terminal reclaim and pending-cleanup retry after second reload.
- R-BDDCN (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Direct-agent failure reports rank below recorded
  launch errors and above exits (yielding to startup Stop).
- R-RRR6Z (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Live direct-agent activity advances obey the
  one-minute quantum.
- R-88N50 (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Idle, waiting, and ended rows flush activity
  promptly without quantum lag.
- R-J2H06 (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Never-started excerpt joins lines with `|` within
  the 500-byte bound.
- R-NB4RF (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Never-started direct-agent excerpt quotes the
  launch's stderr after its exit record is processed.
- R-HD3P3 (crates/farhelm-supervisor/src/service/status/CONTRACT.md): Only background observer and already-dead Stop
  request the excerpt; listings and live Stop never quote.
- R-3YG7J (crates/farhelm-supervisor/src/service/status/INTERNALS.md): Live direct agents hold steady working activity
  drift for the fleet-wide flush and flush immediately on hinting transitions or exit.
- R-M9NRD (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md): Unreadable or unrecognized launch-record format
  headers fail closed.
- R-EEMBV (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md): Recorded socket serving a foreign session's host
  refuses Delete and touches nothing.
- R-V4QDG (crates/farhelm-supervisor/src/agent_kind/INTERNALS.md): Stored conversation IDs pass
  `accepts_stored_conversation` and reported IDs pass `accepts_reported_conversation`.
- R-HN4DH (crates/farhelm-supervisor/src/agent_kind/INTERNALS.md): Plain conversation ID paths reject all reserved
  locator prefixes through the shared check.
- R-STXSN (INTERNALS.md): Resolve module-vs-product discrepancies in favor of the product contract rather than weakening
  Delete/Restart promises.
- R-48XTJ (INTERNALS.md): Keep per-harness conversation validation and direct-agent dispatch in exhaustive harness homes
  with no ad-hoc harness branches in shared code.
- R-S6GA7 (INTERNALS.md): Keep Stop, Delete, and Restart execution on server-owned tasks so client disconnect never
  leaves sweeps or unwinds half done.
- R-CWTPV (INTERNALS.md): Fix multi-step Restart unwind ordering directly rather than patching around disconnect cleanup
  per step.
- R-R73TB (INTERNALS.md): Map ClientError variants to hosts::Unavailable case by case with recorded rationale, never via
  a blanket mapping.
- R-AC1JV (INTERNALS.md): Keep agent-host and helper stdout/stderr hygiene intact when closing parked protocol FDs in
  start_keeper.
- R-AZJV7 (INTERNALS.md): Track adopted agent-host identity via HostProcess (pid + start token) and --socket
  verification, never carrying a bare PID across async waits.
- R-7NVTN (INTERNALS.md): Keep PR 06's startup reclaim strictly within the approved R-45HRB / R-QGMNC scope, adding no
  new startup sweeps or inter-process locks.
- R-0GZCQ (CONTRACT/global.md): Surface ConfirmRunning DB errors and Restart unwind cleanup errors to callers rather
  than returning Ok or hiding failure details.
- R-VVQ91 (CONTRACT/global.md): Keep stored launch excerpts bounded (5 lines / 500 bytes) and preserve durable session
  exit/address metadata.
- R-Y06B7 (CONTRACT/global.md): Preserve supervisor authority over agent hosts and host survival across supervisor
  restarts and orderly shutdown.
- R-DCCV6 (CONTRACT/global.md): Do not add filesystem-failure recovery machinery beyond surfacing errors and keeping
  ambiguous Restart launches unrolled-back.
- R-2N1JJ (CONTRACT/global.md): Keep any open_tab wait for Link::Connecting strictly bounded so a slow/wedged host
  cannot stall other work.
- R-0T985 (CONTRACT/global.md): Continue refusing foreign or unreadable agent-host tags before signaling on Delete.
- R-GB343 (CONTRACT/direct-agents.md): Refuse opening shell tabs beside a gone or unreadable direct-agent host without
  breaking normal shell tabs beside live direct agents.
- R-0STE1 (CONTRACT/direct-agents.md): Keep startup-failure, dead-stream, and exited status reporting accurate for
  direct agents.
- R-TVR0D (CONTRACT/direct-agents.md): Keep quoted stderr excerpts plain host-supplied text so GUI surfaces escape them
  via HostText (R-07RYQ, R-67S0N).
- R-RRTQ6 (CONTRACT/direct-agents.md): Preserve live direct-agent turns across supervisor restarts, orderly shutdown,
  and macOS version holds.
- R-0HQSX (CONTRACT/direct-agents.md): Record entry.direct's socket address in Transition::SentinelError so
  post-exit/post-failure transcripts remain viewable after reload.
- R-CGZ9J (CONTRACT/harness-antigravity.md): Publish Waiting transitions promptly and validate protocol conversation IDs
  before offering or reusing them on Restart.
- R-5M4P1 (CONTRACT/notifications-alerts.md): Flush held direct-agent activity promptly on Waiting transitions so
  waiting alerts and sounds (R-5TEBF, R-E7RV8) are not delayed.
- R-MSEN9 (CONTRACT/destructive-consent.md): Keep destructive consent scoped strictly to what was shown on screen across
  Stop, Delete, and Restart.
- R-9BG71 (CONTRACT/destructive-consent.md): Keep guarded Delete refusing unreadable agent hosts, Stop's live-agent
  guard ahead of dead classification, and Restart refusing on lost link visibility.
- R-SBZ3E (CONTRACT/destructive-consent.md): Ensure consent and link-visibility refusals stop, delete, or relaunch
  nothing.
- R-A4QZ1 (CONTRACT/destructive-consent.md): Keep leftover background-job reaping on Stop/Delete of an already-exited
  direct agent within containment limits.
- R-B6ZV0 (CONTRACT/sessions-lifecycle.md): Keep Stop ending the direct-agent process tree and tabs while leaving the
  session and its post-exit transcript intact.
- R-CBH9A (CONTRACT/sessions-lifecycle.md): Keep shell tabs unaffected by direct-agent Restart or self-exit.
- R-Y0HXW (CONTRACT/sessions-lifecycle.md): Continue refusing Stop on an unconfirmed launch with no terminal or
  direct-agent host (including PR 04's ambiguous socket: None Restart).
- R-0B625 (CONTRACT/sessions-lifecycle.md): Keep Restart with available for protocol-resumable direct launches even when
  an invalid stored capture is rejected (R-1DHJ0, R-CTR2H).
- R-6S5D7 (CONTRACT/sessions-lifecycle.md): Preserve working-agent consent checks on Restart and Restart with (R-19H3A).
- R-ZW3YM (CONTRACT/session-view.md): Report terminal_missing accurately on replayed direct-agent creates so live
  sessions never show a false recovery card.
- R-8TS0Q (CONTRACT/session-list.md): Flush direct-agent work-start and Working -> Idle/Waiting transitions promptly so
  sort buckets (R-PFCSP, R-9G8S1, R-JD8ES) stay accurate while throttling steady busy ticks.
- R-19ZMS (CONTRACT/install-local.md): Keep macOS per-version locks (lock_fd/ready_fd, R-KRH2Q) intact when closing
  protocol FDs in start_keeper and waiting for .held during shutdown.
- R-8TA7N (CONTRACT/hosts-provisioning.md): Keep hosts::stop exit confirmation intact for remote uninstall when reusing
  it in Delete.
- R-CRBR1 (CONTRACT/agent-cli-core.md): Keep supervisor Restart revalidation (R-B9YFG) and agent Delete/Stop guards
  (R-XSZ2K, R-YJHT6, R-WEFWM) enforced identically for CLI/agent callers.
- R-JEEEJ (crates/farhelm-helm/src/sessions/CONTRACT.md): Keep PR 01's teardown wait (END_WAIT) and PR 09's open_tab
  Link::Connecting wait well within the helm's 20 s host reply bound (R-MBRDM, R-9DAVH, R-19PR4).
- R-BQP53 (crates/gui/farhelm-gui/src/session_pane/CONTRACT.md): Return Err on ConfirmRunning DB failure so a failed
  Restart never falsely dismisses the recovery card or closes the Restart dialog.
- R-0GZCQ (CONTRACT/global.md): Surface concrete errors for failed Restarts (ConfirmRunning DB error in PR 03; host-end,
  fence, and sweep cleanup errors in PR 04), never returning Ok on failure.
- R-Y06B7 (CONTRACT/global.md): Keep agent hosts outliving supervisor restarts and the supervisor authoritative over its
  own host's sessions.
- R-VVQ91 (CONTRACT/global.md): Keep durable session metadata (exit_code, terminal_address, launch rollback invariants)
  accurate on the supervisor.
- R-0T985 (CONTRACT/global.md): Keep local tag-identity guards intact before acting on an agent host during Delete and
  startup reclaim.
- R-X0VQ2 (CONTRACT/global.md): Keep diagnostic logs available for process lifecycle, reconnects, and resume attempts.
- R-STXSN (INTERNALS.md): Keep module specs reconciled with product parts (CONTRACT/sessions-delete.md R-K3WPG).
- R-48XTJ (INTERNALS.md): Keep per-harness conversation validation in exhaustive dispatch in
  crates/farhelm-supervisor/src/agent_kind/mod.rs with no harness branches in shared code.
- R-S6GA7 (INTERNALS.md): Keep accepted Stop, Restart, and Delete work on server-owned tasks.
- R-CWTPV (INTERNALS.md): Keep server-owned execution rather than adding disconnect-cleanup patches.
- R-R73TB (INTERNALS.md): Translate ClientError to Unavailable case by case in AgentConnection::connect_with with
  recorded reasoning at the translation site.
- R-AZJV7 (INTERNALS.md): Track start-identity-pinned HostProcess on DirectAgentRuntime and verify --socket <abs path>
  before signaling; never store a bare PID across async waits.
- R-7NVTN (INTERNALS.md): Keep PR 06 strictly inside the already-approved agent-host startup reclaim (R-45HRB) with no
  new startup sweeps or inter-process locks/ownership markers.
- R-6Z86Z (crates/agent-host/CONTRACT.md): Use the fixed version-1 lifecycle codec (hosts/lifecycle.rs) in
  end_unreported_host and ask Info before Shutdown when inspecting a host.
- R-B3W16 (crates/agent-host/CONTRACT.md): Match agent-host processes by argv ending in --socket <abs path> during
  verified signaling.
- R-W8GJX (crates/agent-host/CONTRACT.md): Close or set FD_CLOEXEC on PROTOCOL_STDOUT_FD and PROTOCOL_STDIN_FD in
  keep-version so it cannot suppress StreamClosed(Stdout).
- R-QKWRB (crates/agent-host/CONTRACT.md): Wait for actual agent-host exit (not merely Goodbye/EOF) before removing the
  socket file on Delete, and remove the leftover socket after verified SIGKILL.
- R-P9XSW (crates/agent-host/CONTRACT.md): Preserve back-to-back version-1 Hello(take_over=1) + Shutdown in
  end_unreported_host.
- R-BEYC2 (crates/agent-host/CONTRACT.md): Map Info reply and Error failures accurately in
  AgentConnection::connect_with.
- R-2EFTN (crates/agent-host/CONTRACT.md): Close PROTOCOL_STDIN_FD in keep-version so a closed agent stdin still raises
  EPIPE promptly.
- R-D5JYH (crates/agent-host/CONTRACT.md): Make no unrequested changes to crates/agent-host/ or its permanent
  protocol/fixtures.
- R-5T2HF (crates/farhelm-proto/CONTRACT.md): Keep SessionInfo.last_activity_at accurate under direct-agent activity
  throttling and state-transition flushes.
- R-0QZ1T (crates/farhelm-proto/CONTRACT.md): Flush held direct-agent activity promptly when direct_work_starts is true
  so last_work_started_at stays timely.
- R-GHG95 (crates/farhelm-proto/CONTRACT.md): Introduce no wire-incompatible changes without a protocol bump.
- R-CWSC0 (crates/farhelm-proto/src/launch/CONTRACT.md): Keep direct-agent launches resuming over their protocol without
  a resume command while requiring a valid captured conversation for plain Restart.
- R-HJEGZ (crates/farhelm-proto/src/grid/CONTRACT.md): Keep shell tabs as grid attachments beside live direct_agent
  sessions.
- R-AVBFC (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md, not routed): Keep agent-host startup
  reclaim mirrored on the approved terminal-host reclaim.
- R-S3JXN (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md, not routed): Keep a session known to
  reclaim when present in the store or in a launch record by file name.
- R-SZKEH (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md, not routed): Leave pending Restart
  scope-cleanup launch records and sockets to the startup retry (R-3QJK3) and never contact held session-map sockets.
- R-XA5BZ (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md, not routed): Reclaim nothing when the
  store is unreadable/empty, the launch directory cannot be listed whole, or the agent socket directory cannot be
  opened.
- R-BJ60B (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md, not routed): Settle record-only agent
  .host launch records (regular files only) before removing confirmed-gone sockets and records.
- R-0P9V7 (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md, not routed): End readable orphan agent
  hosts over the connection that read their tag without signaling unreadable hosts.
- R-ZBTJ4 (crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md, not routed): Run agent-host reclaim
  once per serve after the second reload and before binding the socket, under the spawn fence.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-FYA95` in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > A directly integrated agent's agent host has no adopted process to signal: Delete connects to it, checks that its
  > tag names this session, and asks it to shut down over that connection, which hangs up the agent's process group. A
  > host whose tag names another session or cannot be read is neither shut down nor signalled, and the session is kept
  > for a retry.

- **Approved / planned new text:**

  > A directly integrated agent's agent host is ended the same way: its runtime tracks the adopted process, and Delete
  > sends `Shutdown` to a host whose tag names this session and waits for the host process (or socket) to end
  > (`R-SCC4F`), falling back to the verified signal to the adopted process (or, on unconditional Delete of an
  > unresponsive recorded socket, its known process per `R-JTD92`) when `Shutdown` fails or the host lingers. A host
  > whose tag names another session or cannot be read is neither shut down nor signalled, and the session is kept for a
  > retry.

#### 2. `R-JTD92` in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Something at a recorded socket that does not answer usefully (stopped, wedged, busy, another protocol, or a valid
  > `Info` with a tag this build cannot read, which nothing but the socket's name ties to the record), whose process is
  > known (the connection's peer credentials, or the process naming the socket): a guarded Delete refuses, since whether
  > its program runs cannot be told; an unconditional Delete ends that process with the verified signal after the sweep,
  > without connecting again, and gives the sweep no root, so the program is reached by the marker sweep, the scope kill
  > and its hangup. One whose process is not known: Delete refuses.

- **Approved / planned new text:**

  > Something at a recorded socket that does not answer usefully (stopped, wedged, busy, another protocol, or for a
  > terminal host a valid `Info` with a tag this build cannot read, which nothing but the socket's name ties to the
  > record), whose process is known (the connection's peer credentials, or the process naming the socket): a guarded
  > Delete refuses, since whether its program runs cannot be told; an unconditional Delete ends that process with the
  > verified signal after the sweep, without connecting again, and gives the sweep no root, so the program is reached by
  > the marker sweep, the scope kill and its hangup. One whose process is not known: Delete refuses. A recorded agent
  > host that answers with a valid `Info` whose tag this build cannot read stays refused even on unconditional Delete
  > (`R-FYA95`, `R-BQ832`).

#### 3. `R-1P2ZG` in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Known gap: these keep a session undeletable until a person deals with them: a record that cannot be read or decoded;
  > a record whose socket serves another terminal's host; a recorded host whose process is not known, whose command line
  > the verified signal rejects (it does not end with `--socket` and that socket's path), or that survives SIGKILL; and
  > a recorded host whose child runs but cannot be read to pin it.

- **Approved / planned new text:**

  > Known gap: these keep a session undeletable until a person deals with them: a record that cannot be read or decoded;
  > a record whose socket serves another terminal's host; a recorded agent host answering with a tag this build cannot
  > read; a recorded host whose process is not known, whose command line the verified signal rejects (it does not end
  > with `--socket` and that socket's path), or that survives SIGKILL; and a recorded host whose child runs but cannot
  > be read to pin it.

#### 4. `R-BYFGV` in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Ending a host asks it to shut down, which hangs up the agent's process group; a host whose tag names another session
  > or cannot be read is never shut down, and the session is kept for a retry.

- **Approved / planned new text:**

  > Ending a host asks a verified host to shut down (which hangs up the agent's process group) and waits for its process
  > or socket to end (`R-SCC4F`), falling back to the verified signal to the adopted process (or, on unconditional
  > Delete of an unresponsive recorded socket, its known process per `R-JTD92`, `R-FYA95`) when `Shutdown` fails or the
  > host lingers; a host whose tag names another session or cannot be read is never shut down or signalled, and the
  > session is kept for a retry.

#### 5. `R-BQ832` in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Delete ends a recorded host only when its tag reads as this session's, so a refusal names Delete exactly then: for a
  > checkpoint a newer Farhelm wrote, updating Farhelm on that machine or deleting the session; for a tag of a newer
  > version, updating Farhelm only; for another session's tag or one this build does not trust (not Farhelm's,
  > malformed, version 0), the cause and that Farhelm leaves that host running, with no way out; for any other cause,
  > deleting the session. Stop refuses it the same way.

- **Approved / planned new text:**

  > Delete ends a recorded host when its tag reads as this session's or, on unconditional Delete, when the recorded host
  > does not answer usefully (`R-FYA95`, `R-JTD92`), and still refuses foreign or unreadable tags, so a refusal names
  > Delete exactly then: for a checkpoint a newer Farhelm wrote, updating Farhelm on that machine or deleting the
  > session; for a tag of a newer version, updating Farhelm only; for another session's tag or one this build does not
  > trust (not Farhelm's, malformed, version 0), the cause and that Farhelm leaves that host running, with no way out;
  > for any other cause, deleting the session. Stop refuses it the same way.

#### 6. `R-CKFZJ` in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > The startup sweep of the launch directory keeps every host record, whoever owns it, agent-host records included. A
  > record of a session not on record stays too: it keeps that session known to the startup reclaim of orphaned hosts,
  > which removes it only once its host is gone. The agent-host reclaim counts such a session as known too, and leaves
  > its record (R-45HRB).

- **Approved / planned new text:**

  > The startup sweep of the launch directory keeps every host record, whoever owns it, agent-host records included. A
  > record of a session not on record stays too: it keeps that session known to the startup reclaim of orphaned hosts,
  > which removes it only once its host is gone. The agent-host reclaim counts such a session as known too, settling its
  > record and removing it once its host is confirmed gone (R-45HRB, R-QGMNC).

#### 7. `R-45HRB` in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > This is the maintainer-approved agent-host case of R-7NVTN, mirroring the terminal-host reclaim (R-AVBFC). Known is
  > the terminal reclaim's rule (R-S3JXN): a row or create reservation in any state, or a launch record by its file
  > name, so a database that went backwards costs no running agent (R-ZS4XF); a database that knows no session at all,
  > or a launch directory that cannot be listed whole, reclaims nothing. The sockets the session map's runtimes hold are
  > never connected to, because a connection would take the host over from its runtime. A host that cannot be read (no
  > answer, busy, another protocol, a tag this build cannot read) is left alone (R-3PDFZ); a socket nothing serves is
  > removed. The checkpoint is not read: the tag alone says whose a host is, so a checkpoint this build cannot read
  > never makes a host look orphaned. The pass is bounded by the startup deadline and leaves the rest for the next
  > start.

- **Approved / planned new text:**

  > This is the maintainer-approved agent-host case of R-7NVTN, mirroring the terminal-host reclaim (R-AVBFC). Known is
  > the terminal reclaim's rule (R-S3JXN): a row or create reservation in any state, or a launch record by its file
  > name, so a database that went backwards costs no running agent (R-ZS4XF); a database that knows no session at all,
  > or a launch directory that cannot be listed whole, reclaims nothing. Launch records and sockets of pending Restart
  > scope cleanups are left to the startup retry (R-3QJK3). Launch records of record-only sessions are settled like
  > terminal records (R-QGMNC): a live or unreadable host is left, and once nothing serves the socket its socket file
  > and record are removed. The sockets the session map's runtimes hold are never connected to, because a connection
  > would take the host over from its runtime. A host that cannot be read (no answer, busy, another protocol, a tag this
  > build cannot read) is left alone (R-3PDFZ); a socket nothing serves is removed. The checkpoint is not read: the tag
  > alone says whose a host is, so a checkpoint this build cannot read never makes a host look orphaned. The pass runs
  > in a panic-isolated task bounded by the shared startup deadline (R-S9BVK) and leaves unfinished work for the next
  > start.

#### 8. `R-4TAK1` in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-4TAK1: An orderly supervisor stop closes every runtime while the terminal hosts' checkpoints are gathered and
  >   leaves every agent host running, with no final checkpoint; a runtime published after the stop began is closed at
  >   publication.

- **Approved / planned new text:**

  > - R-4TAK1: An orderly supervisor stop closes every runtime after the pending-hold wait (alongside the final
  >   terminal-host close) and leaves every agent host running, with no final checkpoint; a runtime published after
  >   `stopping` is set is closed at publication.

#### 9. `R-PZH2F` in `crates/farhelm-supervisor/src/installation/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > On an orderly stop the supervisor waits up to three seconds for the agent terminals and directly integrated agents'
  > agent hosts it started to show a `held` mark, a terminal's naming its host child's pid (R-CXYPQ), including ones
  > still being created when the stop begins. A directly integrated agent's mark is not matched against a pid, because
  > its runtime holds the host's only connection; any mark at its launch's path counts, and an agent that ended, or
  > whose runtime was closed, needs no wait.

- **Approved / planned new text:**

  > On an orderly stop the supervisor waits up to three seconds for the agent terminals and directly integrated agents'
  > agent hosts it started to show a `held` mark, a terminal's naming its host child's pid (R-CXYPQ), including ones
  > still being created when the stop begins. A directly integrated agent's mark is not matched against a pid, because
  > its runtime holds the host's only connection; any mark at its launch's path counts, and an agent that ended, or
  > whose runtime was closed because the launch failed or was deleted, needs no wait. A runtime closed at publication
  > only because the orderly stop had already begun still waits for its mark or end up to the three-second bound.

### Planning spec-compliance findings carried into execution

- PR 01: Add explicit module-spec edits for R-JTD92, R-1P2ZG (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md),
  R-BYFGV, and R-BQ832 (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md) alongside the planned R-FYA95 edit so
  verified signaling, exit confirmation, and unreadable-tag refusal for agent hosts agree across all Delete and Restart
  specs.
- PR 06: Change PR 06 to include explicit module-spec edits for R-CKFZJ
  (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md) and R-45HRB
  (crates/farhelm-supervisor/src/direct_agent/INTERNALS.md) to reflect settling and removing stale record-only agent
  launch records once their host is confirmed gone (matching R-QGMNC), leaving pending scope-cleanup records/sockets to
  R-3QJK3, and enforcing the R-S9BVK timeout/panic-isolation boundary.
- PR 06: Add crates/farhelm-supervisor/src/service/core/host_reclaim.rs to the plan's spec-for path list (fixing the
  unrouted host_handover/INTERNALS.md gap), and implement sub-item (1) by excluding pending scope-cleanup
  records/sockets in reclaim_orphaned_agent_hosts rather than serializing with retry_pending_scope_cleanups so R-ZBTJ4
  stays true.
- PR 01 and PR 07: Carry the three already-planned module-spec edits (R-FYA95 in PR 01; R-4TAK1 and R-PZH2F in PR 07) as
  explicit steps in the goal file.
- PR 02 and PR 08: Coordinate the overlapping entry.terminal-only fixes in handlers.rs, sweep.rs, status.rs, and
  launch_artifacts.rs (and CoreStatus stderr tail exposure) so PR 02 and PR 08 do not duplicate work across the stack.
- Add crates/farhelm-supervisor/src/service/core/host_reclaim.rs (routes host_handover/INTERNALS.md: R-AVBFC, R-S3JXN,
  R-SZKEH, R-XA5BZ, R-BJ60B, R-0P9V7, R-ZBTJ4), crates/farhelm-supervisor/src/installation/CONTRACT.md (edited by PR 07;
  routes its three blast-radius dependents), and crates/farhelm-supervisor/src/direct_agent/runtime.rs (modified by PR
  01 & PR 08) to the plan's spec-for path list.
- Manifest honesty: add "direct-agents" to implements in crates/farhelm-supervisor/src/service/sweep/CONTRACT.md (and
  "sessions-restart" per spec-for check warning on service/sweep.rs),
  crates/farhelm-supervisor/src/service/status/CONTRACT.md, crates/farhelm-supervisor/src/launch/CONTRACT.md (and
  "terminal-tabs" per launch.rs warning), crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md,
  crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md, and
  crates/farhelm-supervisor/src/installation/CONTRACT.md.
- Manifest honesty: add "process-cleanup", "session-creation", and "sessions-lifecycle" to implements in
  crates/farhelm-supervisor/src/service/CONTRACT.md (flagged by spec-for check warnings on service/handlers.rs, which PR
  02 and PR 08 edit).
- Manifest honesty: add "direct-agents" to parts in SHARED/running-sessions.md (already lists crates/agent-host and
  crates/farhelm-supervisor/src/direct_agent as participants and covers direct-agent checkpoints in R-A2BX8).
- In PR 07 (AgentConnection::connect_with), record the case-by-case error-translation reasoning from ClientError to
  Unavailable at the translation site per R-R73TB, and keep updated comments scoped to local mechanism with rule-ID
  citations rather than restating cross-module contracts.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** No. None of PR 01-10 changes any helm-supervisor control message, framing, hello
  negotiation, grid or direct-agent stream format, or SessionLaunch wire type.
- **R-6D400 (terminal and agent host wire):** Yes (client-side compliance fix; no host wire, tag, or checkpoint format
  change). PR 07 switches end_unreported_host to the fixed version-1 lifecycle codec (R-6Z86Z) and fixes
  AgentConnection::connect_with Info error mapping (R-BEYC2); PR 01 relies on R-B3W16 and R-QKWRB for verified signaling
  and exit wait. Caught by automatic trigger agent-host-wire.
- **R-RDJKN (release site and web):** No. No PR touches get.farhelm.io, farhelm.io, updater fetches, or the feedback
  endpoint.
- **R-ZM4W8 (persisted state):** Yes (existing-column population and launch-record handling fixes; no schema or format
  change). PR 02/08 populate exit_code and SentinelError terminal_address for direct agents; PR 03 surfaces
  ConfirmRunning DB errors; PR 04 stops abort_relaunch rollback on failed sweep (R-C0AHZ); PR 06 settles stale unbacked
  .host records and fails closed on unknown headers (R-QGMNC, R-BJ60B, R-RZ3CE); PR 09 validates stored conversation IDs
  (R-V4QDG). host_handover/INTERNALS.md was missed by routing because host_reclaim.rs was omitted from planned paths.
- **R-QMPWJ (running sessions):** Yes (hardens compatibility with older/newer running agent hosts and stored
  conversations). PR 05 stops keep-version inheriting direct-agent protocol pipes; PR 06 fails closed on newer-version
  launch records and keeps R-3PDFZ/R-S3JXN intact; PR 07 fixes Mac shutdown hold waits and uses the permanent version-1
  lifecycle codec (R-6Z86Z); PR 09 rejects invalid stored conversation IDs while keeping valid ones resumable; PR 10
  re-checks link state so a host owned by a newer Farhelm (R-HADPJ) is never stopped. Caught by automatic trigger
  running-sessions.
- **R-C5698 (installer and updater layout):** No. PR 05 and PR 07 operate inside the existing Mac session-hold mechanism
  without changing the bundle layout, forwarder, Running record, installer, updater, or uninstall contracts (verified
  against installation/CONTRACT.md and its three dependents).
- **Wire/protocol/persisted format, field meaning/default, or snapshot fixture:** Yes (client-side compliance and
  existing-column population fixes only; no wire message, protocol version, DB schema, checkpoint format, or golden
  fixture changes). Covered by R-6D400 and R-ZM4W8.
- **What survives a restart of helm, supervisor, or desktop app, or what a running session needs after an update:** Yes.
  PR 06 fixes direct-agent startup reclaim across supervisor restarts; PR 07 fixes Mac orderly-stop hold waits
  (R-PZH2F); PR 08 preserves terminal_address on SentinelError so failed transcripts survive supervisor restart
  (R-0HQSX); PR 09 guards open_tab against unadopted post-restart Link::Connecting runtimes (R-HHQBD) and fixes the
  shutdown stopping lock check (R-4TAK1). Caught by routing except host_handover/INTERNALS.md and
  installation/CONTRACT.md dependents (fixed by adding host_reclaim.rs and installation/CONTRACT.md to planned paths).
- **Installer/updater layout, Mac bundle, or release site:** No. Covered by R-C5698 and R-RDJKN.
- **CLI surface agents are taught, or what an agent sees in its terminal:** No. No CLI command, flag, or agent-taught
  output changes; PR 05 only closes leaked protocol pipe FDs (40/41) in keep-version so an ACP agent's streams close
  cleanly.
- **Outbound connection, credential flow, trust decision, or destructive action:** Yes (destructive action: PR 01 adds
  verified process signaling fallback for stopped/wedged agent hosts on unconditional Delete, keeping tag-refusal guards
  R-EEMBV/R-HADPJ intact; PR 04 and PR 10 tighten destructive Restart guards). No outbound connection, credential flow,
  or trust relaxation. Caught by routing.
- **Per-harness or per-provider branch outside AGENTS.md Code rules:** No. PR 09 moves direct-agent conversation
  validation into exhaustive per-harness dispatch in crates/farhelm-supervisor/src/agent_kind/mod.rs (R-48XTJ); all
  other PRs branch on StreamKind / entry.direct / host flavor, never individual harnesses or providers.

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.
