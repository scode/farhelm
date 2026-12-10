# Stopping an already-exited direct-agent session drops its exit code and launch-failure classification

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

Clicking Stop on a directly integrated agent session whose agent has already exited (for example to close its shell
tabs, or before the background tick records its exit) records the exit without an exit code and skips never-started
launch or wrapper-failure classification, losing the real error or exit status.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### handle_stop_session dead-or-absent branch ignores entry.direct, dropping direct-agent exit codes, sentinel addresses, and wrapper-failure classification

Reviewer record `g16/f7` (finding); location: crates/farhelm-supervisor/src/service/handlers.rs:1040-1126 (commit
e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: Clicking Stop on a directly integrated agent session whose agent has already exited (for example, to close its
shell tabs or before the background tick records its exit) records the exit with no exit code and skips never-started
launch/wrapper failure classification, losing the real error or exit status. **Details**:

- In `crates/farhelm-supervisor/src/service/handlers.rs:919-932`, `handle_stop_session` was updated to read
  `entry.direct` to compute `direct_running`, and line 1015 branches on `if alive_pid.is_some() || direct_running`.
- However, when the direct agent has _already_ exited (`direct_running == false`, `alive_pid == None`,
  `entry.terminal == None`, `entry.direct == Some(direct)`), execution enters the dead-or-absent `else` branch at line
  1023, which was NOT updated for `entry.direct`:
  1. Line 1044 (`SentinelError.address`): reads `entry.terminal.as_ref().map(|t| t.recorded_address().to_owned())`
     (always `None` for direct agents instead of the agent host's socket name).
  2. Line 1056 (`StopRequested` arm): reads `let exit_code = entry.terminal.as_ref().and_then(|host| host.exit_code());`
     (always `None` instead of reading `direct.status().core.and_then(|c| c.exit).and_then(|e| e.code)`).
  3. Lines 1080-1125 (`Ok(None)` arm): sets `let dead = probe == TerminalProbe::Dead;` (always `false` because `probe`
     only inspects `entry.terminal`, yielding `TerminalProbe::Gone`) and
     `let exit_code = entry.terminal.as_ref().and_then(|host| host.exit_code());` (always `None`). Because `dead` is
     `false`, `wrapper_failure_detail(..., final_state && dead, exit_code)` skips wrapper-failure classification and
     commits `Transition::ObservedExit { exit_code: None, .. }` instead of `SentinelError` (for a launch that failed
     before reaching the shim) or `ObservedExit { exit_code: Some(code), .. }`.
- Compare with `observe_entry` in `crates/farhelm-supervisor/src/service/status.rs:723-793`, which derives
  `terminal_dead` and `exit_code` uniformly via `entry_evidence(entry)` (handling both `entry.direct` and
  `entry.terminal`).
- How to verify: have a direct-agent session whose agent exits with a non-zero code (or whose login shell / wrapper
  fails before consuming the launch spec), then call `StopSession` before the ticker runs; observe
  `ObservedExit { exit_code: None }` committed instead of `ObservedExit { exit_code: Some(code) }` or `SentinelError`.
- Fix: derive `dead`, `exit_code`, and recorded address from `entry.direct` as well as `entry.terminal` (e.g., via
  `super::status::entry_evidence(&entry)` / a small helper on `SessionEntry`) in the dead-or-absent branch of
  `handle_stop_session` (and note the analogous `entry.terminal`-only exit-code/address/excerpt reads in
  `service/sweep.rs:2199`, `service/status.rs:821`, and `service/launch_artifacts.rs:63`). **possible_cover**: none
  **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f7` (finding, verified), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 9
