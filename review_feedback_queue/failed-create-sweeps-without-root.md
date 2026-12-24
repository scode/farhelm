# A create that fails after its agent started can leave that agent running with no session

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If starting a session fails after its agent is already running (for example, the database write that confirms the launch
fails), Farhelm removes the session and reports the failure. Without systemd containment (macOS, or Linux with no usable
user manager), an agent that Farhelm cannot recognize by its marker and that ignores the hangup keeps running, with no
session left to stop it from.

## Details

Bucket: `other`. The missing process root is confirmed, but no shipped agent was shown to hide its marker and also
ignore a hangup. If one does, or a common wrapper causes it, this is `highest`: an agent keeps running with no session
to stop it from.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-direct-3/l1`, `sup-core-3/l6`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: Possible cover: the FILTER.md filter 'Harm whose route is not established in shipped code'
may hold, since no agent with both properties was found; R-KQHJK does say that a wrapper may scrub the environment.
R-C927G accepts survivors only where a sweep error was reported, and here the sweep reports success.

Location: `crates/farhelm-supervisor/src/service/core.rs:12749`. From reading the source; nothing was executed.

`launch_reserved` handles a failed ConfirmRunning by calling `reap_process_tree` with None as the root, then
`end_unpublished_launch` (`core.rs:12749`), and on success removes the row. The branch for a create that lost to a
Delete does the same (`core.rs:12692`). For a direct agent, `end_unpublished_launch`
(`service/core/direct_agents.rs:1920`) closes the runtime and shuts the host down; the host only closes the pipes and
sends SIGHUP to the child's group, and its docs say a child that also ignores SIGHUP is the client's to end
(`crates/agent-host/src/host.rs`, `hang_up`). Nothing sweeps after that. The MayRemain path has the same gap:
`start_direct_create` ends the host with plain `end_agent_host`, and the later sweep passes None. A failed Restart pins
the child first (`end_agent_host_rooted`, `direct_agents.rs:2845`). The terminal-agent create passes None in the same
places.

Answer on shipped agents, from source: none was found that does both, and the repository cannot rule it out. The only
direct agent is Antigravity, run as `agy acp`. The host ignores SIGHUP, but `child_after_fork`
(`crates/agent-host/src/spawn.rs`) resets signals to their defaults before exec, so the agent does not inherit that. The
launch shim puts the marker in the environment before it execs the agent. Searches of CONTRACT, docs, .agents,
`agent_kind`, service and `launch.rs` found no statement that a shipped agent hides its environment or ignores a hangup.
How these third-party programs handle SIGHUP is not visible here.

A user's configuration can supply both: a direct launch keeps the user's Wrapper prefix (R-X38P6; `compile_direct`,
`crates/farhelm-helm/src/launches.rs:731`), and a wrapper may start the agent with a cleaned environment and hangup
ignored. R-KQHJK names a wrapper that scrubs the environment. A direct agent must also outlive the end of its input,
which was not established for `agy`.

Verify by reading those call sites. Fix: pin the child (or take the runtime's pinned child) before ending the host, and
sweep from that root before removing the row.

Suggested bucket: other. The leftover would be a running agent process, but it takes a failed create, an unscoped launch
and an agent or wrapper with both properties; no shipped agent was shown to have them. If one does, this would be
highest.

Confidence: likely. The missing root is confirmed from source; the unverified premise is an agent, with or without a
wrapper, that is unmarked and survives both the hangup and the end of its input.

Possible cover: R-SB991 and R-KQHJK name only Stop, Restart and Delete, so they do not require this of a create. R-MP3CE
disclaims a strong guarantee for programs that ignore SIGHUP when their terminal host is killed with SIGKILL, which is
not this case. R-C927G accepts survivors of a failed create only where a sweep or scope kill was unconfirmed; here the
sweep reports success. R-VWAAM's accepted gap is for detached descendants, not the agent itself. R-XJFA6 (two rare
faults) might be argued.

A second reviewer confirmed the gap for terminal and direct agents and adds:

- The root is available at this point. HostStatus carries `child_pid` and `child_start`, pinned at adoption
  (`crates/farhelm-supervisor/src/hosts/terminal.rs:667-681`), and Stop, Restart and Delete use it. The direct agent's
  failed Restart passes its pinned child (`service/core/direct_agents.rs:3727-3734`). R-KQHJK gives the reason: "on a
  launch with no confirmed scope only a root reaches that foreground tree".
- With no root and no scope, only the environment marker finds a process, so the sweep can return Ok while seeing
  nothing, and the error does not mention the leftover.
- The row goes only if the later `delete_session` write succeeds after ConfirmRunning failed. If the database is still
  failing, the row is published as Launching and Delete stays available.
- The branch for a create that lost to a Delete (`core.rs:12669`) has the same gap, but create and Delete both hold
  directory admission (R-7B71B), and no shipped route into it was found.
- The host-start failure branch (`core.rs:12524`) also passes None. A host that was never read gives no root by
  R-VWAAM's own text, though one adopted and then refused could.
- Fix: read the runtime's pinned child before the sweep, pass it as the root, and keep the row when it cannot be
  examined, as Stop does. No test fails a create's confirmation with an unmarked child.
- R-MP3CE asks for no significant complexity for programs that ignore a hangup, but passing a root already held is
  cheap.
