# Rolling back a create whose agent host started too slowly doesn't identify the agent before ending it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a direct agent's session takes too long to start, Farhelm gives up, ends what it started and removes the session.
Unlike a failed Restart, it doesn't first note which process the agent is. On a Mac, or a Linux machine without systemd
scopes, an agent that ignores the end signal and hides its session marker could keep running with no session to stop it
from.

## Details

Bucket: `other`. The missing step and the slow start that leads to it are established. A surviving agent also needs to
ignore the hangup and hide its marker, which nobody has shown. An agent shown to do both would make this highest, since
its process would be left running with no session.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-direct-2/c5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md's 'Harm whose route is not established in shipped code' may cover the harm:
nobody has shown an agent that both ignores the hangup and hides its session marker. R-VWAAM
(CONTRACT/process-cleanup.md) accepts that 'detached descendants Farhelm cannot identify escape cleanup on unscoped
launches', and says that 'A host never read to pin its child gives no root, so then only markers reach the tree', which
comes close to describing this. R-KQHJK treats the same case as worth handling for a failed Restart and says nothing
about creates.

Location: `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1755`

When starting an agent host fails with `HostLeft::MayRemain`, a create and a Restart clean up differently:

- The create calls `end_agent_host` (`direct_agents.rs:1755`). Its rollback then sweeps with no root:
  `reap_process_tree` gets `None` in the `FailedStart::Terminal` arm (`crates/farhelm-supervisor/src/service/core.rs`,
  about 12524).
- A failed Restart calls `end_agent_host_rooted` (`direct_agents.rs`, about 3680), which pins the host's child over the
  same connection before ending the host, and gives that process to the sweep. The comment there says why: ending the
  host only hangs up the agent's process group, so 'on a launch with no confirmed scope an agent that ignored the
  hangup, or its unmarked tree, is reached only from that root (R-KQHJK, R-SB991)'.

That reason applies to a create as well. If the sweep finds nothing, the session row is removed and nothing refers to
the agent any more.

A terminal agent's create has the same gap (`FailedStart::Terminal` in `crates/farhelm-supervisor/src/service/core.rs`):
it ends a host that may remain with `end_launch_host(None, ...)` and sweeps with no root. So does a terminal host that
reported ready but could not be adopted (`AdoptError::Unavailable`). A create that fails after its host was adopted is
not affected: it roots its sweep at the adopted host's child.

How `MayRemain` arises: the first stage did not report ready within 20 seconds and then either could not be reaped, or
the host did not end within the five-second cleanup (`crates/farhelm-supervisor/src/hosts/spawn.rs:72-77`, `581-621`). A
slow or stuck start is enough. macOS launches never have a scope.

What is not established is an agent that survives. It must ignore the hangup and also keep its session marker from being
read, or the sweep finds it by the marker. A start abandoned before its report also kills the child's whole process
group with SIGKILL (`kill_child_group`, `crates/agent-host/src/spawn.rs`), which narrows it further.

Rules: R-KQHJK (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`) names Stop, Restart, Delete and a failed
Restart's new host, not a create, so its letter is not broken. Its reason, that an agent or a wrapper 'may scrub its
environment or have it withheld', covers creates too.

How to verify: a create whose start reports `MayRemain` with a child that ignores SIGHUP and has no marker, with scopes
unavailable; check whether the child is gone when the create returns.

Fix: use `end_agent_host_rooted` in the create and pass the root to the rollback's sweep, or add the exception to
R-KQHJK with its reason.

Confidence: the difference and the slow-start step are confirmed from source. The surviving agent is unproven, and
nothing was executed.
