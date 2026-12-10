# Drift tests, OMP child helper, and screen_status helper have three test-tooling gaps

Reviewed commit: c077ca07355ee7dc386d6da49e49b9c09bb02aa8

## TLDR

Test tooling only (no user-facing impact). The `subagent_rejection` native-phase polling loop omits agent liveness and
refusal checks; `omp-child.py` stops escalating to `SIGKILL` once its direct child PID is reaped, leaving process-group
survivors; and `screen_status::Session::idle_after` omits the trust-flag assertions documented in its contract.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### subagent_rejection native_phase polling loop omits agent liveness and refusal checks

Reviewer record `g02/f1` (finding); location:
crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs:788-827 (commit 01255e1a3).

**Reviewed commit**: 01255e1a36a18c43ab95a29cccaeff0616717ab8 (verified at tip c077ca07355ee7dc386d6da49e49b9c09bb02aa8)
**Suggested bucket**: other (maintainer tooling diagnostic latency / failure classification) **Confidence**: confirmed
**TLDR**: In the live subagent-rejection drift test, if the agent CLI exits or shows an error during the
up-to-180-second wait for a backgrounded native subagent, the test does not notice and stalls for the full 3-minute
timeout before reporting a generic missing-script/missing-witness timeout instead of the agent exit or refusal.
**Details**: In `crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs:788-827`, `native_phase` runs a
polling loop up to `NATIVE_LIMIT` (`TURN_LIMIT`, 180s) waiting for `NATIVE_WITNESS` and `native_witnessed(...)`. Unlike
every other wait loop in the file and module (`wait_for_file` at lines 706-725, `wait_until_settled` in
`drift/mod.rs:818-819`, `wait_for_reply` in `drift/mod.rs:1015`), this loop calls `settled_snapshot(env, id).await?`
(which reads the session row and reconciles reports, without checking `term.host.liveness()` or screen refusals) and
never calls `term.check(&screen, true).await?`. If the agent crashes or exits while a backgrounded subagent is expected
to run (or prints a refusal), the loop keeps polling for 180 seconds and fails with `the delegated native.sh never ran`
or `no witness (...)` rather than failing immediately with the agent's exit status or refusal. Verified by source
inspection of `subagent_rejection.rs:624-632,788-827` and `drift/mod.rs`. Fix: call
`term.check(&term.host.screen_tail(SCREEN_BYTES).to_lowercase(), true).await?;` on each iteration of the `native_phase`
loop. **possible_cover**: none **proposed_drop**: none

### omp-child.py stops escalating to SIGKILL once the direct child PID is reaped, leaving surviving process-group members

Reviewer record `g02/f2` (finding); location:
crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs:479-490 (commit 01255e1a3).

**Reviewed commit**: 01255e1a36a18c43ab95a29cccaeff0616717ab8 (verified at tip c077ca07355ee7dc386d6da49e49b9c09bb02aa8)
**Suggested bucket**: other (maintainer tooling cleanup helper; session Delete scope teardown still acts as outer
backstop on systemd hosts) **Confidence**: confirmed **TLDR**: In the live subagent-rejection drift test's OMP helper
script, if the nested `omp` process exits on SIGTERM while a child process it spawned in the same process group ignores
SIGTERM, the helper treats cleanup as complete without sending SIGKILL to the remaining process group, contrary to its
documented guarantee that nothing it starts outlives it. **Details**: In
`crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs:479-490` (`OMP_HELPER_SOURCE`), the `finally`
block iterates `for sig in (signal.SIGTERM, signal.SIGKILL) if pid else ():`, sends `os.killpg(pid, sig)`, polls
`os.waitpid(pid, os.WNOHANG)[0]` up to 30 times, and breaks out of BOTH loops as soon as `pid` is reaped
(`else: continue` / `break`). Because `waitpid(pid, WNOHANG)` only observes the direct child `pid` (the process-group
leader) and not descendants in process group `pid`, if `omp` exits promptly on `SIGTERM` while a grandchild (e.g. a Bun
worker or reporter subprocess) in process group `pid` stays alive, `omp-child.py` skips the `SIGKILL` iteration and
returns while that descendant is still running (contradicting lines 431-435: `Nothing it starts outlives it (R-NVVVC)`
and `.agents/test-authoring.md` child-lifetime cleanup). On Linux hosts with a systemd user manager, the enclosing
session's `Delete` still tears down the launch scope at the end of the test, preventing permanent leaks, though
surviving grandchildren can outlive `omp-child.py` during the remainder of the test. Verified by source inspection of
`subagent_rejection.rs:431-493`. Fix: after reaping `pid` on `SIGTERM`, probe `os.killpg(pid, 0)` (or wait until
`killpg(pid, 0)` raises `ProcessLookupError`) and escalate to `os.killpg(pid, signal.SIGKILL)` if any member of the
process group still exists (catching `ChildProcessError` on `waitpid` if `pid` was already reaped). **possible_cover**:
none **proposed_drop**: none

### screen_status::Session::idle_after omits the trust-flag assertions documented in its contract

Reviewer record `g02/f3` (finding); location: crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs:804-820
(commit 37e0b863e).

**Reviewed commit**: 37e0b863ea2ead8a019c17996067fe78ef34f54f (verified at tip c077ca07355ee7dc386d6da49e49b9c09bb02aa8)
**Suggested bucket**: other (maintainer tooling test assertion gap) **Confidence**: confirmed **TLDR**: In the live
screen-status drift test, the post-turn Idle check omits the assertions that neither workspace-trust flag is raised,
even though its docstring states it checks Idle the same way as `Session::idle`. **Details**: In
`crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs:678-693`, `Session::idle` asserts
`seen.reading == anchored(ScreenState::Idle) && seen.status == SessionStatus::Idle && !seen.workspace_trust_prompt && !seen.claude_trust_prompt`.
At lines 804-820, `Session::idle_after` documents
`The turn over: Idle as [Self::idle] reads it, with the turn's evidence present`, but its predicate checks only
`seen.reading == anchored(ScreenState::Idle) && seen.status == SessionStatus::Idle` plus optional `reply`/`finished`,
omitting `!seen.workspace_trust_prompt && !seen.claude_trust_prompt`. A regression leaving a trust flag stuck true after
a turn (e.g. after Claude's Bash approval or AskUserQuestion dialog, or Muse's turn) would pass `idle_after` undetected.
Verified by source inspection of `screen_status.rs:678-693,804-820`. Fix: include
`&& !seen.workspace_trust_prompt && !seen.claude_trust_prompt` in `Session::idle_after` (or extract a shared
`is_idle(seen: &Observation) -> bool` helper used by both). **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g02/f1` (finding, verified), group `g02-drift-tests`, findings log line 1
- `g02/f2` (finding, verified), group `g02-drift-tests`, findings log line 2
- `g02/f3` (finding, verified), group `g02-drift-tests`, findings log line 3
