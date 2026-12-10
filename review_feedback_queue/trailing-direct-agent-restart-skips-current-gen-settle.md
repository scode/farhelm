# Direct-agent Restart skips settling the current generation's launch record when no runtime is held

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

When restarting a directly integrated agent session for which the supervisor holds no live runtime (for example after a
crash during a prior launch or restart before confirmation), Restart skips settling the current generation's launch
record. Its host is never ended and an in-flight starter is never fenced, leaking the host process and letting two
agents run concurrently on the same conversation and workspace. Bucket uncertain between `highest` and `high`.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### settle_earlier_agent_hosts skips current_generation when no runtime is held, leaving its starter unfenced and host un-ended on Restart

Reviewer record `g16/f2` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1105-1108
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest (uncertain between high and
highest: an unfenced starter or live agent host for `current_generation` can run a second agent concurrently on the same
conversation and working directory, or bypass R-HADPJ's newer-Farhelm refusal, risking loss/corruption of user work;
recording `highest` per unattended priority-bucket guidance) **Confidence**: confirmed **TLDR**: When restarting a
directly integrated agent session whose supervisor holds no live runtime for it (for example after a crash during a
previous launch or restart before confirmation), Restart skips settling the current generation's launch record. Its host
is never ended and an in-flight starter is never fenced, leaking the host process and allowing a concurrent agent to run
alongside the restarted one. **Details**:

- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1088-1126` (`settle_earlier_agent_hosts`), when
  `running` is `None` (`old` in `restart_direct_session` is `None`, e.g., after reload sees an empty `terminal_address`
  at `service/core.rs:7527-7553` following an interrupted restart/create or after `publishable_direct` returned `None`),
  lines 1105-1108 execute:
  ```rust
  if running.is_none() && generation == current_generation {
      earlier.running = Some(generation);
      continue;
  }
  ```
- This skips `settle_recorded_agent_host` for `current_generation` altogether.
- Later in `restart_direct_session` (`direct_agents.rs:1971-1985`), the post-publish cleanup only ends the old host
  inside `if let Some(old) = &old { ... }`. Because `old` is `None`, `current_generation`'s agent host is never
  contacted, its first-stage starter is never fenced, and its launch record is never removed (even though
  `earlier.running` was set to `Some(generation)`).
- Concrete failure route:
  1. A direct-agent session has a captured conversation and enters Restart (or reload after an interrupted Restart whose
     `begin_relaunch_named` cleared `terminal_address` and whose `spawn_direct_agent_in_host` wrote `<id>.<gen>.host`
     and started the first stage or agent host before the supervisor exited).
  2. On reload (`service/core.rs:7527-7553`), `row.terminal_address` is empty, so `entry.direct` is `None`, while
     `launch/<id>.<gen>.host` exists on disk.
  3. A Restart (or named Restart with) runs `restart_direct_session` with `old = None`, so `running = None`.
  4. `settle_earlier_agent_hosts` skips `current_generation` instead of settling it, violating
     `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-RZ3CE ("settles the session's agent launch
     records newer than its held host (all of them when it holds none); a start that cannot be settled refuses the
     Restart with nothing stopped") and `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832.
  5. Any in-flight first-stage starter for `current_generation` is never fenced and can spawn a second agent resuming
     the same conversation alongside the new Restart; any running or unreadable/newer-Farhelm agent host for
     `current_generation` is neither refused nor ended, leaking the host process until a later Restart or Delete.
- How to verify: construct a direct-agent session with `entry.direct = None` and a live agent host recorded in
  `<id>.<entry.generation>.host`; invoke `restart_direct_session` and observe that the host at
  `<id>.<entry.generation>.host` is neither settled before launch nor ended afterward, and its launch record remains on
  disk.
- Fix: remove the `if running.is_none() && generation == current_generation` early-continue branch in
  `settle_earlier_agent_hosts` so that when `running` is `None`, _every_ agent launch record of the session (including
  `current_generation`) is settled via `settle_recorded_agent_host` before anything starts, matching R-RZ3CE.
  **possible_cover**: none **proposed_drop**: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules; triage can lower to `high` if the unfenced
concurrent-agent/R-HADPJ bypass window is judged sufficiently rare.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f2` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 3
