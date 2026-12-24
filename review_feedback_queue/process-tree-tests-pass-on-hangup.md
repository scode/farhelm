# The tests cited for killing a session's whole process tree would pass if only the agent were killed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Two tests say they prove that Delete and Stop end everything an agent started, and the spec names them as the proof.
They would still pass if only the agent were ended, because the kernel ends their child processes by itself. The promise
is in fact covered by other tests, so today this is misleading evidence rather than an unprotected behavior.

## Details

Bucket: `other`. No shipped defect and no uncovered behavior. The harm is that someone could remove the stronger tests
while trusting the cited ones.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `e2e-sessions-1/f3`, `e2e-harness-2/l3`. Source and contract analysis only,
unless the text says otherwise.

Location: `crates/farhelm/tests/e2e/session_lifecycle.rs:3723`.

At 4e37eb7df. `delete_kills_the_whole_process_tree` (`session_lifecycle.rs:3723`) and
`stop_kills_the_whole_process_tree` (:3037) run the `spawner` fixture, whose child is `sh -c 'sleep 3600; exit $?'`
(`crates/farhelm-fixtures/src/fake_agent.rs:313`), started with no new process group and no changed signal dispositions
(:2463-2469). When the terminal's child exits, 'the kernel sends SIGHUP to its session's foreground process group'
(`crates/terminal-host/SPEC.md`, 'Child exit and end of output'; same in `fake_agent.rs:315-319`), and both descendants
are in it. Both tests then poll up to 15 s for each pid to go, so they cannot tell the hangup from the sweep, against
their docs ('prove tree-kill rather than single-process kill'; 'not merely the terminal removed around them').

Rules that cite them in `enforced_by`: R-5FYAM (`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md:115`), whose
whole content is that 'a terminal's hangup reaches only its foreground processes', so its first cited test cannot test
it; R-6EZDQ (`CONTRACT/process-cleanup.md`); R-B6ZV0 (`CONTRACT/sessions-lifecycle.md`); R-W1MDY
(`CONTRACT/sessions-delete.md`, 'Delete stops the process tree before the row goes'), where the Delete test also does
not check at the reply but polls after it.

Coverage that does hold, by reading: `delete_guards_roots_and_ends_a_host_agent`
(`crates/farhelm/tests/e2e/host_terminals.rs:711`) deletes a running terminal agent whose unmarked grandchild ignores
SIGHUP; `stop_kills_a_host_agents_tree_and_leaves_the_host_showing_its_screen` (:294) does the same for Stop and
requires the pids gone at the reply. The first is cited only for consent (R-9BG71), the second only for the viewable
terminal (R-7BF1B). R-5FYAM and R-B6ZV0 each cite a second, stronger test as well; for a terminal agent's Delete,
R-6EZDQ and R-W1MDY cite none.

How to verify: follow the signals for a Delete that ends only the host, then compare the fixture with
`hangup_immune_tree_script` in `host_terminals.rs`.

Fix: run both tests on a hangup-proof descendant and check at the reply, or cite the two `host_terminals.rs` tests in
those rules and reword these tests' docs.

Reviewer's suggested bucket: other. No shipped defect and no uncovered behavior; the harm is that someone could remove
the stronger tests trusting the cited ones.

Confidence: confirmed by source; not observed by running anything.

Possible cover: none known.

A third test has the same weakness: `stopping_a_wrapper_session_reaps_the_wrapper_and_the_agent`
(`crates/farhelm/tests/e2e/wrapper_launch.rs:830`) also runs the plain `spawner` script. The terminal host makes the
root process a session leader with the terminal as its controlling terminal and default signal handling
(`crates/terminal-host/src/spawn.rs:556-574`), so when that leader dies the kernel hangs up the terminal's foreground
group, which ends the `sh` and the `sleep`. `fake_agent.rs:319-325` and `session_lifecycle.rs:5689-5698` record the same
effect. The wrapper test also keeps systemd scopes on, so on an ordinary Linux machine the scope kill ends the whole
tree and the sweep it describes never runs.

More on the two stronger tests in `crates/farhelm/tests/e2e/host_terminals.rs` (`:294` for Stop, `:711` for Delete):
`hangup_immune_tree` (`:629`) checks from `/proc` that the grandchild ignores SIGHUP and carries no session marker. Stop
must have both pids gone at its reply; Delete polls for them after its reply. The test's host runs outside the session's
recorded scope (`install_host_agent_for_test`, `crates/farhelm-supervisor/src/service/core.rs:17319`), so a confirmed
scope kill cannot satisfy these tests: a root that is still running forces the process sweep
(`crates/farhelm-supervisor/src/service/sweep.rs`, `reap_process_tree_with_sweep`, 1529 onward).

Another way to fix the weak tests is to give the descendants of the plain `spawner` a HUP trap and a readiness file.
