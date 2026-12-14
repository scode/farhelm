# Adopted unconfirmed direct agent whose confirmation write fails stays Unknown on exit and loses its host on Stop

Reviewed commit: 3973e39b34385c2ac0db024c13797e15df6d204a

## TLDR

If the supervisor adopts an unconfirmed direct-agent launch after a crash or timeout and the database confirmation write
fails, the session stays stuck in Unknown even after the agent exits, and Stop or launch errors can drop its recorded
host address.

## Details

Bucket: `high`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Adopted unconfirmed direct agent whose confirmation write failed stays Unknown on exit and loses its host address on Stop or launch errors

Reviewer record `agent-run-adopt/f1` (finding, log line 9); location:
`crates/farhelm-supervisor/src/service/status.rs:297`.

Revision (Turn 2): verified Delete/Restart/SentinelError downstream paths and updated suggested bucket from `other` to
`high` with explicit bucket rationale. Confirmed that guarded Delete is NOT bypassed (so this does NOT cross into
`highest`): `still_alive_for_delete` (`core.rs:14736-14765`) settles `<session>.<gen>.host` in `session_hosts`
(`session_hosts.rs:449-473`) and `earlier_direct_run_alive` (`session_hosts.rs:980-990`) refuses guarded Delete while
`info.child_exit.is_none()`. Confirmed also that `SentinelError` (`status.rs:818`) requires `dead_or_absent`, so item 2
only hits after the agent exits/vanishes. Because normal exit wedges the session at `Unknown`, normal Stop + restart
permanently strands the final transcript (`R-0HQSX`, `R-T7E3N`, `R-HQJ57`), and a Stop failure/crash after
`StopRequested` + restart shows a still-running agent as `Exited` (`terminal_missing: true`) with no runtime (causing
guarded Delete to refuse and, when a conversation was captured, advise a Restart that sweeps it via
`direct_restart_may_stop(None)` without working-agent confirmation), this fits `high` as a severe rare failure (triage
may lower to `other` given the SQLite confirmation-write failure precondition). Reviewed commit:
3973e39b34385c2ac0db024c13797e15df6d204a Suggested bucket: high Confidence: confirmed proposed_drop: none
possible_cover: none Caveats: Triggering this requires a prior SQLite confirmation write failure (or a read-only reload)
when adopting an unconfirmed direct agent, followed by the agent exiting, hitting a launch failure, being stopped, or
`serve()` running its second reload. Bucket uncertainty: `high` vs `other` depends on how heavily triage weights
follow-on states after a SQLite write failure (the commit explicitly supports and tests continuing after a
`ConfirmRunning` write failure); confirmed NOT `highest` because `session_hosts` + `earlier_direct_run_alive` still
reads `<session>.<gen>.host` and refuses guarded Delete while the agent runs, and Stop only writes `StopRequested` after
user-initiated Stop. TLDR: When Farhelm recovers a directly integrated agent whose startup confirmation could not be
saved to the database, the session gets stuck showing Unknown if the agent finishes, and if the session is stopped or
records a launch error before the next restart, the next supervisor restart fails to reattach to the agent host
(permanently losing UI access to its final transcript, or showing a still-running agent as Exited if Stop failed
mid-way). Details: Commit 3973e39b34385c2ac0db024c13797e15df6d204a explicitly adopts a verified unconfirmed direct agent
host even when `Transition::ConfirmRunning` fails to write (in `Supervisor::reload_sessions_with_hosts` at
`crates/farhelm-supervisor/src/service/core.rs:7241-7265`, `7692-7728` and
`Supervisor::recover_unconfirmed_direct_launch` at
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1949-2006` at HEAD / lines `1666-1759` at
`3973e39b34385c2ac0db024c13797e15df6d204a`; also `R-HQJ57` in
`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`), publishing `entry.direct = Some(handle)` while
leaving `entry.run.outcome = LastOutcome::Launching` and `terminal_address = ""` in SQLite. Four downstream paths in the
supervisor break on this state:

1. Dead-launch classification (`crates/farhelm-supervisor/src/service/status.rs:297` in `session_status` and `:649` in
   `observation`, at `3973e39b3`; `:294` and `:662` at HEAD `ed4d8a9e4`): both match
   `(LastOutcome::Launching, Some(state)) if state.dead` to `SessionStatus::Unknown` and `observation` -> `None`,
   because for a terminal host an ambiguous restart's fallback terminal might belong to an earlier generation. For a
   direct agent (`entry.direct.is_some()`), `R-HQJ57` guarantees the adopted host was verified for the current launch
   generation, never an earlier one. Consequently, if the agent exits (or had already exited before recovery), the
   session stays stuck at `Unknown` instead of `Exited { exit_code }`, and the ticker never records the exit even after
   SQLite becomes writable again.

2. Missing `terminal_address` on `SentinelError` (`crates/farhelm-supervisor/src/service/status.rs:855-862` at
   `3973e39b3`, `:868-875` at HEAD; and `crates/farhelm-supervisor/src/service/handlers.rs:1093-1100`, `:1160-1167` at
   HEAD): `Transition::SentinelError.address` only extracts `entry.terminal.as_ref().map(|t| t.recorded_address())` and
   ignores `entry.direct`. If a launch sentinel, wrapper failure, or interrupted checkout preparation commits once
   SQLite is writable (when `dead_or_absent`), the row moves to `LastOutcome::Error` with `terminal_address = ""`. On
   the next supervisor start, `awaits_confirmation` (`direct_agents.rs:226-230`) returns `false` (it requires
   `Launching`) and `HostName::parse(&row.terminal_address)` returns `None`, so the agent host is never re-adopted
   (`terminal_missing: true`, final transcript unreachable, violating `R-HQJ57` and `R-T7E3N`), and `failed_before_host`
   (`direct_agents.rs:552-557` at HEAD) misclassifies the row as having failed before any host started.

3. Missing `terminal_address` on `Stop` (`crates/farhelm-supervisor/src/service/handlers.rs:1062-1178` and
   `crates/farhelm-supervisor/src/service/sweep.rs:2170-2215`): because `entry.direct.is_some()`,
   `terminal_less_launch_may_be_live` (`core.rs:5672-5681`) is `false`, so Stop proceeds and commits `StopRequested` and
   then `StopCompleted` (or `ObservedExit`), none of which carry a `terminal_address` (`Transition::address` at
   `store.rs:613-620`). That moves the row out of `Launching` to `StopRequested` or `Exited` while leaving
   `terminal_address = ""`. On the next supervisor restart, `awaits_confirmation` is `false` (only `Launching` matches)
   and `terminal_address` is empty, so reload starts no runtime for the agent host: an ended agent permanently loses
   access to its final transcript (`R-0HQSX`, `R-T7E3N`, `R-HQJ57`), and if Stop failed its sweep or crashed after
   `StopRequested`, the still-running agent is listed as `Exited { exit_code: None }` with `terminal_missing: true`
   (`status.rs:324-326`) and no runtime (guarded Delete still refuses via `session_hosts` / `earlier_direct_run_alive`,
   and when a conversation was captured advises Restart, which sweeps it via `direct_restart_may_stop(None)` without
   working-agent confirmation).

4. Second reload in `serve()` (`crates/farhelm-supervisor/src/service/core.rs:7241-7265`, `7635-7638`, `8651-8679`): if
   constructor reload adopted an unconfirmed direct agent while `transition_many` failed transiently, `serve()` passes
   that runtime in `held_direct`, setting `kept = true`. Line 7246 (`&& !kept`) then skips re-trying
   `Transition::ConfirmRunning` even if SQLite is now writable, and line 7635 omits the row from `launched`, leaving any
   pending create reservation unsettled.

Verification: trace a unit test modelled on `a_recovered_launch_whose_confirmation_fails_is_confirmed_at_the_next_start`
where after lifting the SQLite trigger the agent exits or Stop runs (or `serve()` runs its second reload):
`session_status` stays `Unknown`, `observe_entry` returns `transition: None`, and after Stop + supervisor restart
`published_runtime` is `None`.

Fix: (a) allow `session_status` and `observation` to report/record `Exited` (via `Transition::RediscoveredExit` carrying
`entry.direct`'s socket name when `entry.direct.is_some()` and `outcome == Launching`), since `entry.direct` is always
current-generation verified; (b) populate `Transition::SentinelError.address` from `entry.direct`'s socket name as well
as `entry.terminal`; (c) confirm or carry `entry.direct`'s socket name when `Stop` transitions an unconfirmed direct
launch (or also allow `awaits_confirmation` to recover `StopRequested` with an empty address); and (d) in
`reload_sessions_with_hosts`, still push `ConfirmRunning` (and insert into `launched`) when `kept` holds a verified
runtime for a row that still `awaits_confirmation`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `agent-run-adopt/f1` (finding), group `agent-run-adopt`, findings log line 9
