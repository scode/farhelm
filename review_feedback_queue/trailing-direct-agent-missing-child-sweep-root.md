# Stop, Restart, and Delete pass no process-tree sweep root for directly integrated agents

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

On macOS and on Linux without a systemd user manager, Stop, Restart, and Delete of a directly integrated agent do not
pass the agent child as a sweep root, so foreground child processes whose environment is withheld or scrubbed (or that
ignore SIGHUP) can keep running after Farhelm reports the session stopped or deleted — and Restart can start a second
concurrent agent on the same conversation and workspace. Bucket uncertain between `highest` (`g17/f3`) and `high`
(`g16/f8`).

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Direct-agent Stop and Restart pass no pinned child kill root to reap_process_tree (violates R-KQHJK on macOS and non-systemd Linux)

Reviewer record `g16/f8` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1245-1275
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high (would move to `highest` if an
agent or user-configured wrapper prefix scrubs `FARHELM_SESSION_ID`/`FARHELM_AGENT_ID` on macOS or non-systemd Linux,
allowing Restart to launch a second concurrent agent on the same conversation and working directory) **Confidence**:
confirmed **TLDR**: On macOS and Linux hosts without a systemd user manager, stopping or restarting a directly
integrated agent cannot kill processes that do not carry Farhelm's session environment variables (such as a hung login
shell before the launch shim runs, or any wrapper/subprocess that clears its environment), because Farhelm never pins
the agent host's child PID as a kill root. **Details**:

- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:765-805` (`spawn_direct_agent_in_host`), the agent
  host's child is started with `host_child_env(...)`, which omits `FARHELM_SESSION_ID` and `FARHELM_AGENT_ID` (per
  R-TSAJ6). Those markers are only injected later once the login shell invokes `launch-shim`
  (`crates/farhelm-supervisor/src/launch.rs:1665`).
- On macOS (including the desktop app's own local host) and non-systemd Linux, `entry.scope` is `None`, so
  `reap_process_tree` relies on `roots` plus the environment-marker scan.
- For terminal hosts, `HostTerminal` pins the host's child process from `Info` at adoption and exposes `sweep_root(pid)`
  and `leftover_child_root()`, satisfying `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-KQHJK ("Stop and Delete
  take their kill root from the child as pinned at adoption, re-checked against the process table; Stop and Restart do
  too when only that pinned child still runs").
- For direct agents:
  1. `crates/farhelm-supervisor/src/service/handlers.rs:953-982` (`handle_stop_session`) derives `alive_identity` and
     `leftover_identity` solely from `entry.terminal`, passing `None` into `stop_live_agent` (line 1019) and
     `reap_process_tree` (line 1196) whenever `entry.direct` is used.
  2. `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1245-1275` (`sweep_before_direct_restart`) passes
     `None` as `roots` to `reap_process_tree` (line 1264).
  3. `agent-host`'s `InfoReply` already supplies `child_pid` and `child` status specifically for client-side process
     cleanup (`crates/agent-host/CONTRACT.md`, R-6Z86Z), yet `DirectAgentHandle` does not pin or expose it.
- Concrete failure route: on macOS (where `entry.scope` is `None`), a direct-agent session is stuck in its login shell
  (before `launch-shim` sets `FARHELM_SESSION_ID`) or runs behind a wrapper prefix / subprocess that clears
  `FARHELM_SESSION_ID`. Calling Stop leaves the agent host running (by design, R-BYFGV) and runs `reap_process_tree`
  with empty scopes and `roots = None`, finding no marked processes and returning `Ok(())` (reporting "stopped by user")
  while the agent/shell process continues running inside the host. On Restart, `sweep_before_direct_restart` returns
  `Ok(())` without stopping that process and starts a new agent host resuming the same conversation.
- How to verify: inspect `handlers.rs:953-982`, `direct_agents.rs:1250-1275`, and `service/teardown.rs:563-570` (Delete
  likewise receives no pinned root from `entry.direct`, relying on `end_recorded_agent_hosts`'s SIGHUP only).
- Fix: pin the agent host's `child_pid` at adoption in `DirectAgentHandle` (mirroring `HostTerminal::sweep_root` /
  `leftover_child_root`), and pass that verified `(pid, start)` root into `stop_live_agent`, `handle_stop_session`'s
  dead-branch reap, `sweep_before_direct_restart`, and `teardown.rs`. **possible_cover**: none **proposed_drop**: none

### Delete, Stop, and Restart pass no sweep root for a directly integrated agent's child process, leaving SIP-masked or env-scrubbed descendants alive on unscoped hosts

Reviewer record `g17/f3` (finding); location: crates/farhelm-supervisor/src/service/teardown.rs:320 (commit e527fe255).

**Turn 2 synthesis confirmation**: Re-verified all premises, line numbers, and spec rules end-to-end; bucket remains
`highest` and confidence remains `confirmed`.

**No spec rule accepts this gap**:

- `CONTRACT/process-cleanup.md` R-VWAAM promises that unscoped cleanup covers processes still descended from the
  session's host child ("A server that stays in the foreground under the agent remains in the terminal's process tree
  and is still reaped"); R-EWWP0 and R-TC54G accept escaping only for _detached_ descendants whose environment cannot be
  read, never for foreground in-tree descendants.
- `CONTRACT/process-cleanup.md` R-SB991 explicitly promises that an agent ignoring SIGHUP "is reaped with what it
  started by Stop, Restart and Delete, even unscoped", from the agent process identified when taking up the host.
- `CONTRACT/sessions-delete.md` R-W1MDY (updated in this commit) promises a directly integrated agent gets the same
  process-tree cleanup as a terminal agent before its agent host ends.
- `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md` R-W3ZFV explicitly relies on the pinned child PPID closure
  for macOS 26+ Apple platform binaries (such as `/bin/zsh` login shells or foreground Apple tools whose environment
  `KERN_PROCARGS2` withholds): "the PPID closure still reaps it in-tree". R-E9QT5, R-5FYAM, and `sweep/CONTRACT.md`
  R-PEZB3 require pinning the host's child as sweep root; `R-75GZX` accepts missing a sweep root only when a recorded
  host answers nothing, not when `agent-host` answered `Info` with `child_pid` (`crates/agent-host/CONTRACT.md` R-6Z86Z,
  R-BEYC2).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest **Confidence**: confirmed
**TLDR**: On macOS and on Linux without a systemd user manager, Stop, Restart, and Delete of a directly integrated agent
can leave foreground child processes running (including login shells and Apple platform binaries whose environment macOS
withholds, or any child/MCP tool that scrubs its environment, or an agent ignoring SIGHUP), even after the supervisor
reports the session stopped or deleted — and Restart can launch a second concurrent agent against the same
conversation/workspace. **Details**: `agent-host`'s `InfoReply` exposes `child_pid`, yet `direct_agent` never reads or
pins `child_pid`, and every cleanup caller passes zero agent sweep roots:

- **Delete** (`crates/farhelm-supervisor/src/service/teardown.rs:320-345, 558-566`): `root_identity` inspects only
  `entry.terminal` (`None` for direct agents) and `session_hosts.rs:263` skips agent-host records; afterwards
  `end_recorded_agent_hosts` (`teardown.rs:606`) sends `Shutdown`, which delivers only a single `SIGHUP` to the child's
  process group and does not wait (`crates/agent-host/CONTRACT.md` R-QKWRB), so any child ignoring `SIGHUP` or in a new
  process group/session survives Delete.
- **Stop** (`crates/farhelm-supervisor/src/service/handlers.rs:953-982, 1019, 1193`): `alive_identity` and
  `leftover_identity` inspect only `entry.terminal`, and Stop keeps the agent host alive (R-0HQSX), so no `SIGHUP` is
  sent either.
- **Restart** (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1262-1269, 1825-1832`):
  `sweep_before_direct_restart` and failed-restart cleanup both pass `None` as sweep roots.

Fix: Pin `InfoReply.child_pid` with its process start-time at adoption in `DirectAgentRuntime` (mirroring
`HostTerminal::pinned_child_root`) and over settled connections in `session_hosts`, and pass those pinned roots to
`reap_process_tree` in Delete (`teardown.rs`), Stop (`handlers.rs`), and Restart (`direct_agents.rs`).
**possible_cover**: none **proposed_drop**: none

### Triage notes

`g17/f3` suggested `highest`; `g16/f8` suggested `high` (noting it moves to `highest` if an agent or wrapper scrubs env
markers on macOS/non-systemd Linux). Recorded in `highest` per unattended bucket-uncertainty rules.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f8` (finding, duplicate), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 10
- `g17/f3` (finding, verified), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 16
