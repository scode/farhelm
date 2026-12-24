# No test checks that ending an agent's host hangs up the agent's whole process group

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent's background host is stopped, the programs the agent started are supposed to be told to stop along with
it. No test would notice if a later build told only the agent and left its helpers running, or signaled a process number
that no longer belongs to the agent. The code is correct today.

## Details

Bucket: `other`. A test gap; the shipped behavior is right by source reading.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-5/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `crates/agent-host/TESTING.md`, "Running it", excludes the `delete -` mutants in
`Host::hang_up` and `kill_child_group` and says "Whether the tests would catch them is not known." That records the
doubt for one half without accepting the gap, and it does not mention the guard for a reaped child.

Location: `crates/agent-host/tests/host_lifecycle.rs:996`, `ending_the_host_hangs_up_the_child`.

`R-QKWRB` (`crates/agent-host/CONTRACT.md`) promises that `Shutdown` and SIGTERM send "SIGHUP to the child's process
group if it has not reaped the child" and that it "goes only to a child not yet reaped". `Host::hang_up`
(`crates/agent-host/src/host.rs:368-378`) does so with `kill(-(self.child), SIGHUP)` under `child_exit.is_none()`.

- The only positive test runs a shell that execs `/bin/sleep`, so the group has one member and signaling the single pid
  (dropping the minus sign) passes.
- `shutdown_does_not_wait_for_the_child` has a lone child that ignores the signal.
- The only test with a surviving descendant of a reaped child,
  `the_exit_is_reported_while_a_descendant_holds_the_pipes`, never asserts the descendant's fate after the host ends, so
  removing the `child_exit` guard passes too.
- The unit tests in `src/host.rs` do not help: the step-driven harness never calls `run`, whose end sends the signal
  (its comment at `host.rs:2147-2150` says so), and no test there looks at a child or descendant after the host ended.
- Supervisor and end-to-end tests that mention an agent host's hangup (`service/core/tests/direct_agents.rs` around
  8612, 9021, 9097 and 9153) use agents that ignore SIGHUP on purpose, so they do not depend on who got the signal.

The start-failure path is covered (`src/spawn.rs`, `an_abandoned_start_ends_the_childs_process_group`, with a background
job), which shows the shape. The supervisor's own sweep would soften a regression in the first half.

Fix: give the child a background job that reads and writes no pipe, record both pids, and require both to end after
`Shutdown` and after SIGTERM. Add a case where the child has exited, a descendant in its group lives on, and `Shutdown`
leaves that descendant running.

Confidence: confirmed by source analysis; no mutation was run.
