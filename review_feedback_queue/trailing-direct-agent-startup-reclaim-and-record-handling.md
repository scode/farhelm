# Direct-agent startup orphan reclaim races pending scope cleanups, omits timeouts, and skips stale or unreadable records

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

During supervisor startup, orphaned agent-host reclamation races with retrying pending scope cleanups, runs without
deadline timeouts, and never settles or removes stale unbacked `.host` records. Separately, Restart's earlier-host
settlement silently skips unreadable or newer-version agent launch records instead of failing closed.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### Startup runs reclaim_orphaned_agent_hosts concurrently with retry_pending_scope_cleanups without excluding pending-cleanup sockets (R-3QJK3), and stale agent launch records of record-only sessions are never cleared (R-QGMNC)

Reviewer record `g15/f6` (finding); location:
crates/farhelm-supervisor/src/service/core.rs:8537-8541,crates/farhelm-supervisor/src/service/core/host_reclaim.rs:684-688,crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:207-210
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: On supervisor startup, the agent-host orphan reclaim runs concurrently with the deleted-session Restart
cleanup retry and connects with take-over to the same agent host socket that the cleanup retry is trying to shut down,
risking cutting off the retry and leaving the deleted session's agent host and scope alive until a future restart;
additionally, after a database rollback, stale agent-host launch records are never removed once their host ends.
**Details**: Two defects at the startup reclaim / cleanup boundary:

1. **Concurrent take-over race violating `R-3QJK3`**: In `crates/farhelm-supervisor/src/service/core.rs:8537-8541`,
   `serve()` runs
   `tokio::join!(self.reclaim_orphaned_hosts(reclaim_budget), self.reclaim_orphaned_agent_hosts(reclaim_deadline), self.retry_pending_scope_cleanups(reclaim_deadline))`.
   For terminal hosts, `host_reclaim.rs:653-656` reads `self.store.pending_scope_cleanups()` and excludes those records
   and sockets so `reclaim_orphaned_hosts` never interferes with `retry_pending_scope_cleanups`
   (`host_launch/INTERNALS.md` R-3QJK3: "host reclaim leaves its record and socket to the retry"). By contrast,
   `reclaim_orphaned_agent_hosts` (`direct_agents.rs:2152-2220`) does NOT read `pending_scope_cleanups()` and connects
   with take-over (`AgentConnection::connect_with`) to EVERY socket in `<state>/agents/` not in `self.sessions` (which
   is empty for a deleted session!). While `retry_pending_scope_cleanups` (`host_restart.rs:997-1007` ->
   `settle_failed_direct_restart_host` -> `settle_recorded_agent_host` -> `end_agent_host`) is concurrently connecting
   to and shutting down that exact same agent host, `reclaim_orphaned_agent_hosts`'s take-over connection kills the
   retry's connection (`ClientError::Closed`), causing `settle_failed_direct_restart_host` to fail, skip the scope
   sweep, and leave both the host and the pending cleanup obligation active until another supervisor restart. (It also
   races `remove_ended_socket` if the host just exited.)
2. **Stale record-only agent launch records never cleared (violating `R-QGMNC`)**: `host_handover/CONTRACT.md:207-210`
   (`R-QGMNC`) promises "the start after the host ends clears its record. ... An agent host whose session only its
   launch records know is left running the same way, without the warning." However, `host_reclaim.rs:684-688` skips
   every file where `is_agent_launch_record(&path)` is true, and `reclaim_orphaned_agent_hosts`
   (`direct_agents.rs:2152-2220`) only scans `<state>/agents/` sockets and never removes any `.host` launch record under
   `<state>/launch/`. Thus a record-only agent launch record stays in `<state>/launch/` forever even after its agent
   host ends (and keeps that session ID in `recorded_session_ids()` indefinitely).

Fix: (1) Either run `retry_pending_scope_cleanups` after `reclaim_orphaned_agent_hosts` or have
`reclaim_orphaned_agent_hosts` collect pending scope cleanups' recorded sockets (and hold/coordinate `host_scan`) and
skip them per `R-3QJK3` (note: `reclaim_orphaned_agent_hosts` lives in `direct_agents.rs`, g16). (2) Settle/remove
record-only stale agent launch records whose host is confirmed gone (matching `host_reclaim.rs`'s `RecordKind::Unbacked`
behavior) or update `R-QGMNC` if intentionally omitted. **possible_cover**: none **proposed_drop**: none

### reclaim_orphaned_agent_hosts races with retry_pending_scope_cleanups, omits deadline timeouts, and never settles/removes stale unbacked agent .host records

Reviewer record `g16/f5` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:2152-2245
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: On supervisor startup, orphaned agent-host cleanup races pending restart-scope cleanup via takeover connects,
can overshoot the startup reclaim budget on unresponsive sockets, and never settles or removes stale `.host` launch
records whose sessions and hosts are gone (leaving them on disk indefinitely). **Details**:

- Revision note (Turn 2): expanded `f5` after cross-checking `host_reclaim.rs:684-688` (coordinating with `g15` `f6`).
- Three defects in `reclaim_orphaned_agent_hosts`
  (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2152-2245`):
  1. **Concurrent takeover race with `retry_pending_scope_cleanups`**: At `service/core.rs:8537-8541`,
     `reclaim_orphaned_hosts`, `reclaim_orphaned_agent_hosts`, and `retry_pending_scope_cleanups` run concurrently in
     `tokio::join!`. While `host_reclaim.rs:99-102` excludes sockets named by `pending_scope_cleanups`,
     `reclaim_orphaned_agent_hosts` skips only `held` sockets (sessions on `self.sessions`) and calls
     `AgentConnection::connect_with(&socket, ClientDeadlines::default())` (line 2199) _before_ checking
     `stored`/`recorded`. Because `connect_with` always takes over, it can disconnect `retry_pending_scope_cleanups`
     (`host_restart.rs:997-1008` -> `end_agent_host`) mid-`Info` or mid-`Shutdown`, causing `ConnectionClosed` and
     deferring cleanup to the next restart.
  2. **Stale unbacked agent `.host` records never settled or removed**: `host_reclaim.rs:684-688` explicitly skips agent
     launch records (`if super::is_agent_launch_record(&path).await { continue; }`) with the comment
     `"whose reclaim is direct_agents' own"`. However, `reclaim_orphaned_agent_hosts` only scans `<state>/agents/`
     sockets and reads `recorded_session_ids()` by filename (lines 2225-2245); it never settles unbacked agent `.host`
     records or removes them once their hosts are gone (unlike `host_reclaim.rs:91-98` for terminal hosts). Stale agent
     `.host` files therefore remain in `<state>/launch/` forever and keep their `session_id` permanently in
     `recorded_session_ids()`.
  3. **Unbounded per-socket I/O against `deadline`**: `reclaim_orphaned_agent_hosts` checks `Instant::now() >= deadline`
     only at loop top (line 2188) without wrapping `connect_with`/`shutdown` in `tokio::time::timeout_at(deadline, ...)`
     (nor isolating panics in a spawned task as `reclaim_orphaned_hosts` does per R-S9BVK), so a stalled socket can
     overshoot `deadline` by `ClientDeadlines::default()`.
- How to verify: inspect `service/core.rs:8537-8541`, `direct_agents.rs:2152-2245`, and
  `host_reclaim.rs:91-102, 684-688`.
- Fix: (1) read `pending_scope_cleanups` and skip their agent `.host` records and sockets in
  `reclaim_orphaned_agent_hosts`; (2) settle unbacked agent `.host` records (fencing starter, verifying socket gone,
  removing `.host` and stale socket file) matching `host_reclaim.rs`; (3) wrap the pass/I/O calls in
  `tokio::time::timeout_at(deadline, ...)` inside a spawned task. **possible_cover**: none **proposed_drop**: none

### settle_earlier_agent_hosts silently skips unreadable or newer-version agent launch records instead of failing closed

Reviewer record `g16/f11` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1109-1111
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If an earlier launch record of a directly integrated agent session was written in a newer format version
(e.g., after a Farhelm downgrade) or has a corrupted header line, Restart silently skips settling that launch record
instead of refusing, potentially launching a new agent beside an unsettled earlier host. **Details**:

- `read_agent_launch_record` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:159-171`) returns `Ok(None)`
  whenever the file exists but its first line does not literally equal `"farhelm launch agent-host 1"`
  (`AGENT_RECORD_HEADER`).
- In `direct_launch_evidence` (`direct_agents.rs:981-991`) and `settle_failed_direct_restart_host`
  (`direct_agents.rs:1301-1306`), callers treat `Ok(None)` on an existing file as an explicit error
  (`"is not an agent host's"`), failing closed.
- By contrast, `settle_earlier_agent_hosts` (`direct_agents.rs:1088-1126`) iterates non-tab launch records
  (`LaunchFileOf::Launch(generation)`) of a direct-agent session (which cannot have terminal-host agent launches because
  switching between direct and terminal agents is forbidden by R-2S4A6) and executes:
  ```rust
  let Some(record) = read_agent_launch_record(&path).await? else {
      continue;
  };
  ```
- If an earlier launch record `<id>.<gen>.host` carries a future format header (e.g., `farhelm launch agent-host 2`) or
  a corrupted header line, `read_agent_launch_record` returns `Ok(None)` and `settle_earlier_agent_hosts` silently skips
  it instead of refusing the Restart, violating R-RZ3CE / R-BQ832 (an unsettled earlier launch record must refuse
  Restart before anything starts).
- How to verify: plant `<id>.0.host` containing `farhelm launch agent-host 2\nsocket abcd2345\nstarter 1 1\n` beside a
  direct-agent session at generation 1; `settle_earlier_agent_hosts` returns `Ok` with `settled: []` instead of
  refusing.
- Fix: in `settle_earlier_agent_hosts`, when `read_agent_launch_record(&path).await?` returns `Ok(None)` and `path`
  still exists (not `NotFound`), return an error refusing the Restart just as `direct_launch_evidence` and
  `settle_failed_direct_restart_host` do. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f6` (finding, duplicate), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 11
- `g16/f5` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 16
- `g16/f11` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 15
