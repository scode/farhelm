# Several process-cleanup tests never reach the cleanup they describe on machines with systemd

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a session is stopped, restarted or deleted, Farhelm must also end the background programs it started. On Macs, and
on Linux machines without a systemd user session, it finds them by a process scan. Several tests say they check that
scan, but on an ordinary Linux developer machine systemd ends the programs first and the scan is never needed. A break
in it could leave programs running on those other machines while the tests stay green.

## Details

Bucket: `other`. Test gap only. The untested path is the only cleanup on Macs and on Linux hosts without a systemd user
manager, but no product defect is shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `e2e-sessions-3/f3`, `e2e-hosts-3/l3`, `e2e-sessions-3/f1`, `e2e-sessions-3/f2`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: `R-YQ043` and `R-V41AF` accept and describe scope-only cleanup in the product. They do not
accept tests that claim to check the sweep and never reach it.

One root cause affects several tests. `harness()` leaves systemd scopes on by design (`SupervisorSeams::default()`,
`crates/farhelm/tests/e2e/harness.rs:1867`, `2055`). On a Linux machine with a usable user manager the kill of the
launch's or tab's scope then ends every process, and `reap_process_tree_with_sweep`
(`crates/farhelm-supervisor/src/service/sweep.rs:1529` onward) returns before the portable sweep (the marker scan and
the parent-process walk); a tab close does run it in a second pass, but only once the processes are already dead. These
tests claim to check that portable sweep. It is the only cleanup on Macs and on Linux hosts without a usable systemd
user manager. Tests of the fallback elsewhere turn scopes off themselves (`session_lifecycle.rs:4018`, `4078`;
`marker_model.rs:108`).

One fix pattern covers them all: use `scopeless_seams()` and assert that the launch recorded no scope, keeping a scoped
sibling where the scoped path is worth a test.

### Stop of a wrapper session (`wrapper_launch.rs:831`)

`stopping_a_wrapper_session_reaps_the_wrapper_and_the_agent` (`wrapper_launch.rs:829-873`) says it asserts four levels
because checking fewer 'would let a sweep that stopped descending' pass (docs, about 808-815). It uses harness() (line
831), whose default seams enable scopes (`crates/farhelm/tests/e2e/harness.rs:1867`, 2055). All four processes are in
the launch scope, so `kill_scope` ends them and `reap_process_tree_with_sweep` returns before the portable sweep
(`crates/farhelm-supervisor/src/service/sweep.rs:1529` onward).

How to verify: read those paths.

Fix: disable scopes and assert that the launch recorded none, as the Stop tests in `session_lifecycle.rs` do. Source
conclusion only; nothing was executed. Limit: when a scoped Stop is what the user gets, the test still proves the tree
ends; and an unscoped sweep would find these processes by marker as well as by descent, so even unscoped it may not
isolate descent.

Reviewer's suggested bucket: other. Test gap only.

Confidence: confirmed for scoped hosts by source reading.

Possible cover: R-YQ043 and R-V41AF describe the scope-only path; neither covers the test's claim.

### Closing, stopping and deleting with a tab's detached process (`terminal_tabs.rs:618`)

`closing_a_tab_kills_its_shell_and_daemonized_child_and_nothing_else` (`terminal_tabs.rs:623`) says of its daemon that
'only the tab's own marker scan can' reach it (618-619). It uses harness(), so SupervisorSeams::default() with
ScopeManager::systemd() (`service/core.rs:1267`). With a user manager the tab has its own scope, and setsid plus a
double fork do not leave a cgroup. `close_host_tab` (`service/core/host_tabs.rs:1033`) sweeps twice, at 1068 and 1109.
The first pass kills the scope, daemon included, and skips the portable sweep once the scope is confirmed (R-V41AF,
R-JYC0E). The second finds the scope already gone and does run the marker sweep, but the daemon is already dead. A
selection that reaches too little therefore passes. The same holds for the tab half of `assert_stop_closes_tab_tree`
(812), which closes tabs through that path, and for `deleting_a_session_takes_its_tabs_and_their_daemonized_descendants`
(1247), described at 1241 as 'the other side of the marker split': Delete reaps once (`service/teardown.rs:612`) and
skips the sweep when every scope is confirmed.

What IS covered: a close whose selection reaches too much is caught even with systemd, because the second sweep would
kill the agent and the other tab. `restarting_the_agent_leaves_a_tab_attached_running_and_unswept` (1141) alone does not
show that the reap 'subtracts tab processes' (1138), since its single scoped reap skips the sweep, but
`host_relaunches.rs:313` shows it for the tab's shell with scopes disabled. Marker selection is unit tested against real
processes (`service/sweep.rs:3508`). `host_tabs.rs:1004` closes, stops and deletes with scopes disabled, but its jobs
are deliberately unmarked and found from the pinned child. The scopes-disabled marker tests (`session_lifecycle.rs:4014`
and 4072, `marker_model.rs:104`) cover agent and session-marked processes, not a tab's. Every use of
`write_daemon_script`, the marked detached tab daemon, is in a test with default or required scopes.

How to verify: read the two `sweep_for_close` calls and `reap_process_tree_with_sweep` (`service/sweep.rs:1529`).

Fix: run the close, stop and delete tests with `scopeless_seams()`, keeping the scope-gated siblings for the other half.
In addition, `marker_model.rs:29` `an_agent_wearing_an_ambient_tab_marker_and_its_own_tab_are_stopped` uses default
scopes, while its neighbour at 104 disables them for this reason.

Reviewer's suggested bucket: other (coverage gap with good piecewise coverage; no product defect shown).

Confidence: confirmed from source; not executed.

Possible cover: none. R-YQ043 accepts scope-only cleanup in the product; it does not concern what these tests claim.

### Stop of an agent with an ambient tab marker (`marker_model.rs:33`)

This test has a second defect: its agent never wears the marker at all.

`an_agent_wearing_an_ambient_tab_marker_and_its_own_tab_are_stopped` (`marker_model.rs:29-86`) sets FARHELM_TAB_ID
through `launch_env` (line 37) and says it would catch a return to the exclusion-based design, under which a process
with a tab marker escaped Stop (docs, lines 13-27). Two things defeat that. (1) The launch shim builds the agent command
with `launch_child_command` -> `preparation_child_command` -> `scrub_preparation_authority`, which calls
`env_remove`(TAB_ID_ENV_VAR) (`crates/farhelm-supervisor/src/launch.rs:2518-2527`; intent stated at 1645-1649). The
agent and its reparented daemon therefore carry only the session and agent markers, and an exclusion-based sweep would
claim them too. Only the process before that exec carries the ambient marker, and the test waits for FAKE-AGENT READY
before Stop. (2) The harness keeps default scopes (lines 33-41). On a scoped host `reap_process_tree_with_sweep` returns
after a confirmed scope kill without running the marker sweep (`crates/farhelm-supervisor/src/service/sweep.rs:1529`
onward). The next test in the file disables scopes and asserts none was recorded for this reason. The test asserts
neither the agent's environment nor the mechanism used.

How to verify: read those paths.

Fix: disable scopes, then either test a process that really carries this session's agent marker plus a foreign tab
marker (a MarkedDecoy variant), or assert the scrub itself on the running agent's environment and correct the docs.
Source conclusion only; nothing was executed.

Reviewer's suggested bucket: other. The test cannot fail for its stated reason; no product defect is shown.

Confidence: confirmed by source reading. `sweep.rs` has unit tests of marker parsing and target selection (around
2546-2615), so the selection rule is not wholly untested. `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`
cites this test as enforcing R-2YZEB (marker selection per operation), beside the `sweep.rs` unit test. The agent-side
scrub itself is asserted by a unit test, `launch.rs` `agent_command_injects_the_spawn_contract` (line 4903). harness()
leaves scopes on by design (`harness.rs:1884-1902`, `scopeless_seams` docs), and tests of the fallback cleanup turn them
off themselves (`session_lifecycle.rs:4018`, 4078; `marker_model.rs:108`), so this is an omission in the test, not in
the harness.

Possible cover: R-V41AF and R-YQ043 describe the scope-only path; they do not cover the test gap.

### Restart after an agent exited on its own (`restart_with_resume.rs:1023`)

`a_restart_reaps_a_daemon_left_by_a_self_exited_agent` (`restart_with_resume.rs:1010-1068`) states that 'only the
environment-marker scan can find it at all'. It uses harness() (line 1024), so scopes stay enabled
(`crates/farhelm/tests/e2e/harness.rs:1867`, 2055). The fixture's daemon only double-forks and calls setsid
(`crates/farhelm-fixtures/src/fake_agent.rs:2619-2627`), so it stays in the launch's cgroup. Restart's ended-agent
branch calls `reap_process_tree` with the recorded scope (`crates/farhelm-supervisor/src/service/core.rs`, the else
branch after `stop_live_agent`, about 13655-13690); `kill_scope` ends the daemon and the marker sweep is skipped
(`crates/farhelm-supervisor/src/service/sweep.rs:1529` onward). The Stop counterpart it cites disables scopes for this
reason (`session_lifecycle.rs:4072-4125`). `CONTRACT/process-cleanup.md` cites this test under `enforced_by` for R-6EZDQ
and as the only test for R-KSHJ6. Coverage checked: the other Restart reaping tests, `host_terminals.rs:359` and :559,
root the sweep at the host's pinned child, so they do not cover a daemon reachable only by marker;
`session_lifecycle.rs` never calls restart. The reviewer searched test names and fixture users, not every unit test
body.

How to verify: read those paths.

Fix: use scopeless seams and assert `launch_scope_of` is None; keep a scoped case if wanted. Source conclusion only;
nothing was executed. The unscoped Restart tests in `host_relaunches.rs` and the served harness in
`restart_with_resume.rs` (line 48) disable scopes, but their fixtures leave no detached process behind an agent that
already exited, going by test names and fixture text. R-JYC0E confirms the premise here: a recorded scope still live
when Restart begins can replace the sweep even though the agent has exited.

Reviewer's suggested bucket: other. Test gap only; the Restart code read here does pass the ended agent's leftovers to
the shared reap.

Confidence: confirmed for scoped hosts by source reading.

Possible cover: R-YQ043 and R-V41AF describe the scope-only path; neither covers the test's claim.
