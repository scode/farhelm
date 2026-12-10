# Direct-agent Restart swallows a database error while saving the new host address and reports success

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If saving the restarted direct-agent host's socket address to the supervisor database fails during Restart, the
supervisor still ends the old host and reports Restart as succeeded. The session's new host address is never saved, so
after the next supervisor restart the running agent is stranded while you were told Restart succeeded.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### restart_direct_session swallows ConfirmRunning database error, returning Ok(SessionInfo) while leaving terminal_address unpersisted and ending the old host

Reviewer record `g16/f13` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1922-1986
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: If saving the restarted direct-agent host's socket address to the supervisor database fails during Restart,
the supervisor still ends the old host and reports Restart as succeeded (`Ok`). The session's new host address is never
saved, so after the next supervisor restart the running agent is stranded while the user was told Restart succeeded.
**Details**:

- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1894-1986` (`restart_direct_session`), when
  `self.store.transition(&id, generation, Transition::ConfirmRunning { address })` fails with `Err(error)`:
  - Lines 1922-1926 only log a `warn!` and set `outcome = LastOutcome::Launching`.
  - Lines 1943-1960 publish the new entry to `self.sessions` with `outcome = LastOutcome::Launching`.
  - Lines 1971-1984 end the previous agent host and remove its launch record.
  - Line 1986 returns `self.with_checkout_metadata(info).await` — i.e., `Ok(SessionInfo)`, reporting `RestartSession` as
    a clean success to the helm and GUI.
- Compare with the terminal-host counterpart `relaunch_into_host`
  (`crates/farhelm-supervisor/src/service/core/host_restart.rs:355-390`), which publishes the new host as `Launching`,
  ends the old host, and **returns
  `Err(RelaunchFailure::published(error.context("confirming the relaunch in the database; the agent is running and the session lists as unknown until the next observation")))`**.
- Violates `CONTRACT/global.md`, R-0GZCQ ("Every failed operation surfaces a concrete, actionable error in the client,
  and a dialog never closes as though a failed operation succeeded").
- Compounded with `f9` (`service/core.rs:7527-7553`), because `ConfirmRunning` failed, `row.terminal_address` remains
  empty `""` in `supervisor.db`; once the supervisor restarts, reload sets `entry.direct = None`, stranding the new live
  agent host even though the old host was already ended and the user received a successful Restart reply.
- How to verify: inspect `direct_agents.rs:1922-1986` alongside `host_restart.rs:355-390`.
- Fix: after publishing the entry as `LastOutcome::Launching`, dropping `spawning`, hinting, and ending the old host,
  propagate the `ConfirmRunning` error with the same "relaunch published, confirmation failed" context as
  `host_restart.rs:386-389` instead of returning `Ok(info)`. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f13` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 21
