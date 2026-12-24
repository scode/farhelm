# A terminal agent's failed Restart can leave the new agent running beside the restored old run

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user restarts a session whose agent runs in a terminal. The new agent starts, but Farhelm cannot connect to its
terminal and gives up. Without systemd containment, a new agent that Farhelm cannot recognize by its marker and that
ignores the hangup keeps running while Farhelm shows the old, stopped run again. The next Restart can then start a
second agent beside it on the same conversation.

## Details

Bucket: `other`. The missing process root is confirmed, but no shipped agent was shown to hide its marker and also
ignore a hangup. If one does, this is `highest`: an untracked agent runs beside the next Restart on the same
conversation.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-direct-3/l9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: the FILTER.md filter 'Harm whose route is not established in shipped code'
may hold for the same reason as the bucket. R-KQHJK and R-VWAAM describe a host never read as giving no root; they do
not say why a host that answers with its tag is not read.

Location: `crates/farhelm-supervisor/src/service/core/host_restart.rs:797`. From reading the source; nothing was
executed.

`unwind_failed_host_relaunch` ends a host that may remain with `end_launch_host(None, ...)` (`host_restart.rs:797`).
With no runtime that goes to `end_host_tagged_for`, which checks the tag and shuts the host down; its documented
contract says nothing of the child, and it returns no process root. Ending a host only hangs its child up
(`host_launch.rs`, `end_launch_host` docs). The sweep that follows passes None as the root (`host_restart.rs:822`), so
it reaches only scoped or marked processes. If it reports success, the failure is definitive and `core.rs:14083` calls
`abort_relaunch`. The route is `AdoptError::Unavailable` after a host reported ready (`host_launch.rs:673`), or
`SpawnError::MayRemain`. A direct agent's failed Restart handles the same state by pinning the child first
(`end_agent_host_rooted`, `direct_agents.rs:2845`), and its docs give this reason. R-C0AHZ lets only a failure with
nothing left running outside the database restore the old run.

The direct path keeps a much narrower form. A start that ends as `SpawnError::Abandoned` counts as `HostLeft::Nothing`
(`direct_agents.rs:1677`), so it is swept with no root. The host starts its child before it reports ready. If the report
finds no reader, the host kills the child's group with SIGKILL and reaps it (`agent-host/src/spawn.rs`, `report_ready`),
which is safe. Only a host whose report was written just as the first stage was killed at its deadline is shut down with
a plain hangup by `end_unreported_host`.

How to verify: compare `host_restart.rs:797-834` with `direct_agents.rs:3678-3735`.

Fix: pin the child over the verified connection before ending the host, and sweep from it, as the direct path does.

Suggested bucket: other. It needs a failed connection to a host that started, an unscoped launch, and an agent or
wrapper that hides the marker and ignores the hangup. If a shipped agent does both, this would be highest.

Confidence: likely. The missing root is confirmed from source; the unverified premise is such an agent.

Possible cover: R-KQHJK and R-VWAAM say a host never read to pin its child gives no root, so only markers reach the
tree. That describes the limit for a host that could not be read; it does not say why a host that answers with its tag
is not read. R-SB991 speaks of the agent identified when the supervisor took up the host, which never happened here.
