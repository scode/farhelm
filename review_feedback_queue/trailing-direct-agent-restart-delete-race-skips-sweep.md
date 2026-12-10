# Direct-agent Restart racing Delete skips process sweep, pending scope cleanup, old-host shutdown, and launch-spec removal

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If a directly integrated agent session is deleted while a Restart is spawning its new host, the Restart fails to sweep
the new agent's process tree or record a pending scope cleanup, never ends the previous agent host or removes the
unconsumed launch spec (which carries the spawn credential), and hides an unconfirmed host shutdown behind a generic
conflict error. Bucket uncertain between `highest` and `high` because normal supervisor lifecycle claims serialize
Delete and Restart unless bypassed.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### restart_direct_session racing Delete (ConfirmRunning Ok(None)) skips scope/process sweep, pending scope cleanup, old-host shutdown, spec removal, and failure reporting

Reviewer record `g16/f10` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1906-1921
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high (note: leaving an untracked
agent or SIGHUP-ignoring descendant running in the working directory after Delete completed — or leaving the new host
running with only a logged warning when `end_agent_host` fails — could cross into `highest` if an agent continues
mutating files after Delete, though ordinary `end_agent_host` sends SIGHUP to the child's process group) **Confidence**:
confirmed **TLDR**: If a directly integrated agent session is deleted while a Restart is spawning its new host, the
Restart fails to sweep the new agent's process tree or save a pending scope cleanup, never ends the previous agent host
or removes the unconsumed launch spec, and hides an unconfirmed host shutdown behind a generic conflict error —
potentially leaving live processes or hosts behind for a deleted session. **Details**:

- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1906-1921`, when
  `self.store.transition(&id, generation, Transition::ConfirmRunning { .. })` returns `Ok(None)` (the session row was
  deleted while Restart was launching the new agent host), the handler only runs:
  ```rust
  drop(spawning);
  host.handle.close();
  if let Err(why) = self.end_agent_host(&host.socket, &id).await {
      warn!(session = %id, %why, "the agent host of a restart that raced a delete may still be running");
  } else {
      artifacts.remove_host_record_best_effort().await;
  }
  return Err(RequestError::new(ErrorKind::Conflict, "the session was deleted while it was being restarted").into());
  ```
- Compare with the terminal-host counterpart `tear_down_relaunch_deleted_meanwhile` in
  `crates/farhelm-supervisor/src/service/core/host_restart.rs:846-920` (and with `restart_direct_session`'s own
  `Err(failure)` arm right above it at `direct_agents.rs:1825-1848`):
  1. **No process-tree/scope sweep**: It never calls `reap_process_tree` on the new generation's `scope` and
     `SweepTarget::AgentOnly`. Ending the agent host only sends `SIGHUP` to the child's process group
     (`crates/agent-host/CONTRACT.md`, R-QKWRB); any descendant that ignores `SIGHUP` or moved to its own session/group
     survives Delete untracked.
  2. **No pending scope cleanup (`R-TTSY5`)**: Because no sweep runs, it never calls `leave_failed_direct_restart_scope`
     / `record_pending_scope_cleanup(id, generation)` when a scoped launch cannot be confirmed empty — and if
     `end_agent_host` succeeded it immediately removes the `.host` record anyway.
  3. **Previous host (`old`) not ended**: Unlike `host_restart.rs:892-900`, it never checks/ends `old` (or removes
     `earlier.running`'s record) if Delete missed it.
  4. **Unconsumed launch files left on disk**: It never calls `artifacts.remove_deleted_relaunch_fail_closed(...)` to
     clean up the new generation's unconsumed spec (which contains the spawn credential), waypoint, and handoff files.
  5. **Swallowed cleanup failure (`R-0GZCQ`)**: If `end_agent_host` fails, it only logs a `warn!` and still returns the
     generic `"the session was deleted while it was being restarted"` conflict without telling the caller what survived
     (contrast `host_restart.rs:911-918`).
- Note: Under normal supervisor serialization, Delete and Restart share the session's lifecycle claim, so racing
  `ConfirmRunning` requires a Delete that bypassed or ran around the lock (e.g. a concurrent process/direct store
  deletion or crash recovery) — the exact scenario `Ok(None)` exists to handle and that `host_restart.rs:846-920`
  handles completely.
- How to verify: inspect `direct_agents.rs:1906-1921` alongside `host_restart.rs:846-920` and
  `direct_agents.rs:1825-1848`.
- Fix: mirror `tear_down_relaunch_deleted_meanwhile`: sweep the new generation's `scope` + `AgentOnly` tree (recording
  `record_pending_scope_cleanup(id, generation)` if scoped and sweep fails, and keeping the `.host` record if the sweep
  failed), close `host.handle` and end `host.socket`, end `old` if still answering, call
  `artifacts.remove_deleted_relaunch_fail_closed(&mut teardown)`, and include any `teardown` failures in the returned
  `RequestError` message. **possible_cover**: none **proposed_drop**: none

### Triage notes

`g16/f10` suggested `high` and noted the `highest` boundary (an untracked SIGHUP-ignoring descendant or failed host
shutdown continuing to mutate files after Delete, plus an unconsumed launch spec holding the spawn credential left on
disk). Recorded in `highest` per unattended bucket-uncertainty rules; triage can lower to `high` because ordinary Delete
and Restart share the session lifecycle claim.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f10` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 14
