# Supervisor reload skips unconfirmed direct-agent launch records, stranding live agents

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If the supervisor crashes or restarts after starting a directly integrated agent's host during Create or Restart before
the database confirmation write finishes (or after a keyed retry or an ambiguous failed Restart), reload never checks
the session's agent-host launch records. The running agent stays stranded and unreachable, and a subsequent Restart
kills that live agent. Bucket uncertain between `highest` (`g15/f3`) and `high` (`g16/f9`).

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Supervisor reload never reads agent-host launch records when terminal_address is empty, stranding live direct-agent hosts across crashes, keyed retries, or ambiguous restarts

Reviewer record `g15/f3` (finding); location:
crates/farhelm-supervisor/src/service/core.rs:7523-7557,11005-11011,12414-12423 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest (uncertain between `highest`
and `high`: requires a supervisor crash/restart or DB confirm failure between host start and `ConfirmRunning`, or an
ambiguous failed Restart, so recording the higher bucket per priority-bucket rules because once triggered it strands a
live running agent process unadoptable even across supervisor restarts, and a subsequent Restart kills it via
`settle_earlier_agent_hosts`, losing the running turn and transcript) **Confidence**: confirmed **TLDR**: If the
supervisor crashes or restarts after starting a directly integrated agent's host during Create or Restart (before the
database confirmation write completes, after a keyed retry replays an interrupted create, or after an ambiguous failed
Restart), the supervisor never adopts the running agent host even after restarting — leaving the session permanently
unreachable (`terminal_missing`) while the agent keeps running unattended, and running Restart then kills that live
agent host. **Details**: In `crates/farhelm-supervisor/src/service/core.rs:7523-7557` (`reload_sessions_with_hosts`),
`TerminalKind::AgentHost` rows only start a runtime when `HostName::parse(&row.terminal_address)` is `Some(name)`:

```rust
match (kept, crate::hosts::HostName::parse(&row.terminal_address)) {
    (Some(handle), _) => Some(handle),
    (None, Some(name)) if owns_state_dir => { /* start_reloaded_runtime */ }
    (None, _) => None,
}
```

However, `row.terminal_address` is empty (`""`) in SQLite in five real states while a live agent host is already running
and recorded in `<state>/launch/<id>.<generation>.host`:

1. A crash during Create after `spawn_direct_agent_in_host` writes `<id>.0.host` and starts the host, before
   `ConfirmRunning` commits `terminal_address`.
2. A keyed retry of #1 (`core.rs:10536-10540`): `direct_launch_evidence` finds the live host at `<id>.0.host` and
   returns `LaunchEvidence::Present`, causing `settle_and_replay` to mark the reservation `Created` and return
   `Ok(SessionInfo)` to the caller without adopting the host or writing `terminal_address`. Unlike terminal hosts
   (`host_launch/CONTRACT.md` R-JBGB5: "a restarted supervisor's reload adopts it by its tag"), even restarting the
   supervisor still leaves `direct: None`!
3. A failed DB `confirm_launch` where `end_unpublished_launch` fails (`core.rs:12414-12423`): `retained_terminal()`
   closes `direct.handle` and returns `None`, and `publish_retained_launch` (`core.rs:11005-11011`) sets `direct: None`
   with `terminal_address = ''`, so neither this supervisor nor a restarted one adopts the still-running host.
4. A crash during Restart after `begin_relaunch_named` (`crates/farhelm-supervisor/src/store.rs:5003`) sets
   `terminal_address = ''` and increments `generation`, and `spawn_direct_agent_in_host` writes `<id>.<generation>.host`
   and starts the new host, before `ConfirmRunning` commits `terminal_address` (or if `ConfirmRunning` fails at
   `direct_agents.rs:1922-1926`, followed by a supervisor restart).
5. An ambiguous failed Restart (`direct_agents.rs:1884-1888`, `publish_ambiguous_direct_restart`), which leaves
   `terminal_address = ''` in SQLite and keeps the session on the new generation, followed by a supervisor restart.

Unlike `TerminalKind::Host` (which checks the row's own generation launch record and earlier recorded generations per
`host_handover/INTERNALS.md` R-PJ6RK, R-PQ01D, R-HQJ57, R-H2XE3, adopts the host, and confirms `terminal_address`),
`reload_sessions_with_hosts` never checks `<state>/launch/<id>.<row.generation>.host` (or earlier records) for
`TerminalKind::AgentHost`, and skips all reload classification for `AgentHost` rows (`core.rs:7110`). The restarted
supervisor publishes `direct: None`, making the live agent unattachable and invisible (no transcript, no pending
permission requests), violating `CONTRACT/direct-agents.md` R-RRTQ6 and `host_launch/CONTRACT.md` R-JBGB5. If the user
then invokes Restart, `restart_direct_session` sees `old = None`, calls `settle_earlier_agent_hosts`, and shuts down the
live agent host recorded in `<id>.<row.generation>.host`.

Note on `host_launch/INTERNALS.md` R-HQJ57: commit `e527fe255` added to `R-HQJ57`'s detail text:

> "An `agent_host` row gets no such convergence: a launching row with no address starts no runtime, and the agent hosts
> its launch records name are ended by the session's next Restart, which settles them first (R-BQ832), or by its Delete
> (R-BYFGV)." Per `review_feedback_queue/.agents/recording.md`, a rule only accepts a behavior when its own text states
> that the behavior is accepted and why; `R-HQJ57` merely describes the omission without accepting it or giving a
> rationale, contradicts `R-JBGB5` (for retried creates) and `CONTRACT/direct-agents.md` `R-RRTQ6` (product part governs
> per `R-STXSN`), and contradicts its own summary line (logged in `f8`).

How to verify: Start a direct-agent session, run `begin_relaunch_named` + `spawn_direct_agent_in_host` (leaving
`terminal_address = ''` with `<id>.1.host` on disk), restart `Supervisor`, and observe `entry.direct.is_none()` while
the agent host is still running. Same for an interrupted keyed create where `direct_launch_evidence` returns `Present`.

Fix: During reload for `TerminalKind::AgentHost` when `row.terminal_address` is empty and `owns_state_dir` is true, read
the current generation's agent launch record `<state>/launch/<id>.<row.generation>.host` (and if its host is gone, fall
back to the newest earlier agent launch record, matching R-HQJ57), adopt it via `start_reloaded_runtime`, and confirm
`terminal_address` in the store once adopted (or when the host answers with matching tag). Also reconcile
`host_launch/INTERNALS.md` R-HQJ57, `direct_agent/INTERNALS.md` R-1PMHJ, and `hosts/CONTRACT.md` R-T7E3N.
**possible_cover**: `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` R-HQJ57 (describes the lack of
restart convergence for `agent_host` rows, but does not state it is accepted or why, does not cover keyed-retry
`R-JBGB5`, and conflicts with product rule `R-RRTQ6`) **proposed_drop**: none

### Unconfirmed direct-agent launches found by direct_launch_evidence are never adopted or given a terminal_address, permanently stranding the live agent

Reviewer record `g16/f9` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:975-1035
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: If a supervisor restarts or drops a create (or restart) of a directly integrated agent right after starting
its agent host and before recording the socket address in the database, a retried create reports success
(`SessionCreated`), yet the live running agent is permanently unattachable, listed as `Unknown` with a missing terminal,
and never adopted even across future supervisor restarts. **Details**:

- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:975-1035` (`direct_launch_evidence`), when a keyed
  create is retried after an interrupted first attempt (where `launch/<id>.0.host` was written and the agent host
  started, before `ConfirmRunning` wrote `row.terminal_address` and published the entry): `direct_launch_evidence` reads
  the launch record, connects to the live agent host, confirms its tag matches
  `(session_id, HostRole::Agent { generation: 0 })`, drops the connection without adopting it or writing
  `terminal_address`, and returns `LaunchEvidence::Present`.
- The caller (`create_session_admitted` -> `settle_and_replay` -> `replay_created_session` in
  `service/core.rs:10732-10849`) settles the reservation as `Created` and replies `SessionCreated`, without starting a
  runtime or populating `row.terminal_address`.
- Unlike terminal hosts (where `host_handover::attribute_host_rows` scans `hosts/` and reads `<id>.<gen>.host` at reload
  to adopt an unconfirmed host and commit `ConfirmRunning`/`RediscoveredExit`, satisfying `host_launch/CONTRACT.md`
  R-YZJ61 and R-JBGB5), direct-agent reload in `service/core.rs:7527-7553` ONLY looks at
  `HostName::parse(&row.terminal_address)` and never consults `<id>.<gen>.host` when `row.terminal_address` is empty.
- Concrete failure route:
  1. A keyed `CreateSession` for `AntigravityAcp` inserts the `Launching` row (`terminal_address = ""`,
     `terminal_kind = AgentHost`), writes `<id>.0.host`, starts the agent host (with its initial prompt), and the
     supervisor crashes before `ConfirmRunning`.
  2. The restarted supervisor's reload (`service/core.rs:7527-7553`) sees `row.terminal_address == ""` and constructs
     the entry with `direct: None`. `reclaim_orphaned_agent_hosts` leaves the live agent host running because the
     session is in `stored` and `recorded`.
  3. The client retries `CreateSession` with the same intent key; `direct_launch_evidence` confirms the host is live and
     returns `LaunchEvidence::Present`; the supervisor settles the reservation and replies `SessionCreated`.
  4. Because neither `direct_launch_evidence` nor reload ever adopts the host or writes `terminal_address`, the session
     stays permanently `Unknown` with `terminal_missing: true`, refuses every `Attach` with `NotFound`, and never
     recovers on subsequent supervisor restarts, even though the agent host and agent continue running. The same
     stranding occurs if a direct Restart crashes between writing `<id>.<gen>.host` / starting the new host and
     `ConfirmRunning`.
- Violates `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-JBGB5 ("A retried create that finds
  the interrupted attempt's host replays the session as created and starts nothing; that host keeps running and a
  restarted supervisor's reload adopts it by its tag") and R-YZJ61 ("Until the launch is confirmed, the launch record
  (R-RDTSP) names the socket"), and `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-T7E3N.
- How to verify: inspect `direct_agents.rs:975-1035` alongside `service/core.rs:7527-7553` (no fallback to
  `read_agent_launch_record` when `row.terminal_address` is empty).
- Fix: have reload (`service/core.rs:7527-7553`, coordinated with g15) fall back to
  `read_agent_launch_record(&LaunchArtifacts::for_launch(state_dir, &row.id, row.generation).host())` when
  `row.terminal_address` is empty (adopting and confirming `terminal_address` once the host is verified for
  `(row.id, row.generation)`), and/or have `direct_launch_evidence` adopt & confirm the discovered generation-0 host
  when it returns `LaunchEvidence::Present`. **possible_cover**: none **proposed_drop**: none

### Cross-group trace for g15 f3: status.rs and teardown.rs behavior for AgentHost rows with direct: None and outcome: Launching

Reviewer record `g17/c9` (candidate (set-aside candidate merged with finding)); location:
crates/farhelm-supervisor/src/service/status.rs:305 (commit e527fe255).

could_be_highest: no reason: refuted Recorded as cross-group trace for `g15 f3` (no separate new defect beyond `g15 f3`
and existing `g17` findings `f2`, `f3`, `f6`):

1. `service/status.rs`: `entry_evidence` (`status.rs:132-137`) falls through to `terminal_evidence(None)` ->
   `TerminalEvidence::Absent`; `session_status` (`status.rs:248-309`) hits `(LastOutcome::Launching, None)` at line 305
   and returns `(SessionStatus::Unknown, None)`; `entry_terminal_missing` (`status.rs:468-473`) returns `true` (so the
   GUI shows the session as missing a host/transcript even if the agent host is live on disk). In `observe_entry`
   (`status.rs:737-868`), `dead_or_absent = true` and `terminal_dead = false`: if a launch sentinel exists,
   `read_launch_sentinel` (`status.rs:774`) commits `Transition::SentinelError { address: None }`; otherwise
   `wrapper_failure_detail` does not trigger (`terminal_dead == false`), `settle_launch_reads` stays `false` in the same
   boot, and `observation(&LastOutcome::Launching, None)` (`status.rs:631`) returns `None`, leaving the row permanently
   in `LastOutcome::Launching` / `SessionStatus::Unknown` with `terminal_missing: true` until deleted or rebooted.
2. `service/teardown.rs` & consent: Guarded Delete (`still_alive_for_delete`, `core.rs:14170-14179`) calls
   `terminal_less_launch_may_be_live(entry)`, which returns `true` while `outcome == Launching`, so guarded Delete
   refuses (consent-safe while `Launching`, unlike non-`Launching` rows under `g17 f2`). Unconditional Delete
   (`teardown.rs:320-414, 557-618`) passes `root_identity = None` (`teardown.rs:344`), skips agent-host launch records
   in `session_hosts` (`session_hosts.rs:263`, `f2`), forces `units.require_sweep()` (`teardown.rs:413`), runs
   `reap_process_tree` with zero agent roots (`teardown.rs:563-570`, `f3`), and then runs `end_recorded_agent_hosts`
   (`teardown.rs:606`) AFTER destructive teardown (`f2`) with no verified-signal fallback (`f6`).

### Triage notes

`g15/f3` suggested `highest` (uncertain vs `high`); `g16/f9` suggested `high`; `g17/c9` originally set aside the same
issue as spec-accepted under R-HQJ57's detail edit (which contradicts R-HQJ57's summary and R-KTME5/R-SCDAF). Recorded
in `highest` per unattended bucket-uncertainty rules.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f3` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 10
- `g16/f9` (finding, duplicate), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 11
- `g17/c9` (candidate, duplicate), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 19
