# Failed direct-agent Restart sweeps before ending a live host and rolls back even when cleanup failed

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

When restarting a directly integrated agent fails while starting the new host, Farhelm sweeps the new agent's process
tree before shutting down a host that may still be running, and still rolls the session back to its previous launch even
when the process sweep failed — violating the rule that only a cleanly confirmed failure restores the previous launch,
and hiding sweep or shutdown failures from the error message.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### restart_direct_session failed-spawn unwind sweeps before ending a remaining host and restores the previous launch even when the sweep fails (violates R-C0AHZ / R-0GZCQ)

Reviewer record `g16/f14` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1824-1891
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: When restarting a directly integrated agent fails while starting the new host, Farhelm sweeps the new agent's
process tree _before_ shutting down a host that may still be running, and still rolls the session back to its previous
launch even when the process sweep failed — violating the rule that only a cleanly confirmed failure restores the
previous launch, and hiding sweep/host-shutdown failures from the error message. **Details**:

- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1824-1891` (`restart_direct_session`'s `Err(failure)`
  unwind path), compared with the terminal-host counterpart `unwind_failed_host_relaunch`
  (`crates/farhelm-supervisor/src/service/core/host_restart.rs:773-838`):
  1. **Wrong order (sweep before ending remaining host)**: Lines 1825-1833 run `reap_process_tree` on `scope` _before_
     lines 1854-1865 end `HostLeft::MayRemain { socket }`. While the host is still running (or its first/second stage is
     still starting its child), `reap_process_tree` can see an empty scope before the child/descendant spawns, and
     `end_agent_host` at line 1856 only sends `SIGHUP` without a post-shutdown sweep or starter fence
     (`confirm_failed_restart_host_gone`).
  2. **Treats unconfirmed sweep as definitive (violates R-C0AHZ)**: Lines 1866-1882 decide definitive-vs-ambiguous
     solely on `remaining` (`HostLeft::MayRemain` failing `end_agent_host`), ignoring `swept.is_err()`. When
     `reap_process_tree` returns `Err(why)` (replacement processes may still be running in `scope`) and `remaining` is
     `None`, line 1879 still calls `restore_after_failed_direct_restart` (`Store::abort_relaunch`), restoring the
     previous launch and outcome in `supervisor.db` and `self.sessions` even though replacement processes were not
     confirmed gone. This violates `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, R-C0AHZ ("Only a definitive
     relaunch failure (nothing outside the database left running) restores the previous launch; every other outcome
     keeps the replacement").
  3. **Swallows sweep and host-shutdown errors (violates R-0GZCQ)**: Neither `swept`'s `Err(why)` (line 1841) nor
     `end_agent_host`'s `Err(why)` (line 1859) is attached to the returned error at line 1891
     (`return Err(error.context("starting the restarted agent's host"))`); both are only logged via `warn!`.
- How to verify: compare `direct_agents.rs:1824-1891` against `host_restart.rs:789-837`.
- Fix: end `HostLeft::MayRemain { socket }` (and fence its starter/record so no second stage can bind) _first_; only if
  that succeeds, remove unconsumed launch files and then run `reap_process_tree`; if either ending the host or
  `reap_process_tree` fails, keep the replacement launch as ambiguous (`Launching`) rather than calling
  `restore_after_failed_direct_restart`, and attach the cleanup failure detail to the returned error.
  **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f14` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 23
