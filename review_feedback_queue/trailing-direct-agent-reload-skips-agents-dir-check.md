# Direct-agent reload and startup cleanup connect through the agents socket directory without checking its permissions or symlink safety

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

When reloading directly integrated sessions on startup or retrying failed direct-Restart cleanup, the supervisor
connects to sockets inside `<state dir>/agents` without verifying that the directory is owned by the user, mode 0700,
and not a symlink — bypassing the socket-directory security check that terminal hosts enforce. Bucket uncertain between
`highest` and `other` depending on parent state-directory permissions.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Direct-agent reload and startup cleanup connect through <state dir>/agents without checking existing_agents_dir (mode 0700, owner, no symlink), bypassing R-9Q4QD

Reviewer record `g15/f10` (finding); location:
crates/farhelm-supervisor/src/service/core.rs:7535-7545,crates/farhelm-supervisor/src/service/core/host_restart.rs:997-1007
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest (uncertain between `highest`
and `other` depending on parent state-dir permissions, so recording the higher bucket per priority-bucket rules because
`R-9Q4QD` explicitly defines `<state dir>/agents` mode 0700 / owner / non-symlink as the cross-user security boundary
and `hosts/client.rs` does not check peer UID on connect) **Confidence**: confirmed **TLDR**: When reloading directly
integrated sessions on startup (or retrying a deleted session's failed direct Restart cleanup), the supervisor connects
to sockets inside `<state dir>/agents` without checking that `<state dir>/agents` is a private 0700 non-symlink
directory owned by the user, bypassing the socket-directory security check that terminal hosts enforce. **Details**:
`crates/farhelm-supervisor/src/hosts/CONTRACT.md` `R-9Q4QD` states:

> "Host sockets live in `<state dir>/hosts`, created with mode 0700, and agent host sockets in `<state dir>/agents`,
> held to the same rules. A directory there that is not exactly 0700, belongs to another user, or is not a directory (a
> symlink included) is refused, not repaired. Why: its permissions are the only boundary a host has, and a looser one
> may already have let someone in."

Because `hosts/client.rs:1387-1462` (`attempt`) never verifies the listening peer's UID on connect, `existing_hosts_dir`
/ `existing_agents_dir` is the sole enforcement of that local cross-user boundary. Terminal hosts call
`existing_hosts_dir` on reload (`discover_hosts` in `hosts/registry.rs`) and on failed-restart cleanup
(`host_restart.rs:1189`). However:

1. In `crates/farhelm-supervisor/src/service/core.rs:7535-7545` (`reload_sessions_with_hosts`),
   `TerminalKind::AgentHost` rows build the socket path with `name.socket_in(&crate::hosts::agents_dir(&state))` and
   pass it directly to `direct_agents::start_reloaded_runtime` without ever calling
   `crate::hosts::existing_agents_dir(&state)`. If `<state dir>/agents` is a symlink, owned by another user, or has
   looser permissions (e.g. `0777` where another local user could plant a socket at `<state dir>/agents/<name>`), the
   supervisor connects to it and adopts it as the session's agent host (sending user prompts and trusting its
   checkpoint/permission prompts).
2. Similarly, in `host_restart.rs:997-1007` (`retry_pending_scope_cleanups` -> `settle_failed_direct_restart_host` ->
   `AgentLaunchRecord::socket_in` in `direct_agents.rs:149-153`), the agent-record path bypasses `existing_agents_dir`
   (unlike the terminal-record sibling `settle_failed_restart_host` at `host_restart.rs:1189`, which calls
   `existing_hosts_dir` first). (Note: `direct_agents.rs::AgentLaunchRecord::socket_in` is in g16;
   `direct_launch_evidence`, `settle_earlier_agent_hosts`, and `end_recorded_agent_hosts` all go through `socket_in`
   too.)

How to verify: Replace `<state dir>/agents` with a symlink or `chmod 0755 <state dir>/agents` before restarting
`Supervisor` with a stored `agent_host` row; observe `start_reloaded_runtime` connects through the refused directory
shape instead of refusing before contacting any socket.

Fix: Validate `crate::hosts::existing_agents_dir(&state)` in `reload_sessions_with_hosts` before starting any reloaded
direct-agent runtime (refusing/skipping with a warning if the directory has a refused shape), and validate
`existing_agents_dir` inside `AgentLaunchRecord::socket_in` (or before connecting in `settle_failed_direct_restart_host`
and `direct_agents.rs`). **possible_cover**: none **proposed_drop**: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules because R-9Q4QD defines `<state dir>/agents`
mode/owner/non-symlink verification as a cross-user security boundary and the socket client does not check peer UID on
connect; triage can lower it if parent state-directory permissions already prevent cross-user tampering on all supported
layouts.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g15/f10` (finding, verified), group `g15-direct-agent-supervisor-core-and-hosts`, findings log line 15
