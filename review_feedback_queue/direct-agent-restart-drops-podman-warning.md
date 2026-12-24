# Restarting a directly integrated agent never warns that its Podman containers may still be running

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If an agent started a Podman container and Podman fails to stop it when the user restarts the session, Farhelm should
leave a warning on the session that names the container and says how to remove it. For agents that Farhelm talks to
directly instead of through a terminal, the Restart succeeds and no warning appears. The container can keep running,
holding its ports and files, without the user knowing.

## Details

Bucket: `other`. A missing warning about a container left running. Farhelm neither loses data nor stops the wrong thing.
One of the four reviewers suggested high, because the warning is what names the container and how to remove it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-teardown-2/l3`, `sup-handlers-3/l3`, `sup-teardown-1/l5`, `e2e-hosts-3/f2`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: No cover found. R-XJFA6 needs two coinciding faults, and this needs only one (a Podman
stop that is not confirmed).

A user's Restart of such a session goes through restart_direct_session (core.rs:13463 to direct_agents.rs:3289). It
stops the old agent only through sweep_before_direct_restart (direct_agents.rs:2537-2574, called at :3536). That
function awaits reap_process_tree and drops the returned Reaped with `.await?; Ok(())`. Reaped holds podman_failures,
the containers Podman could not confirm stopped (sweep.rs:32-38, 1602-1608), and it is an Ok result by design because
Podman failures are advisory. On a refused sweep the caller (3535-3541) reopens the old runtime and returns the error
without notify_podman_cleanup; the error text then carries only a container count (sweep.rs:71-79), not the IDs or the
advice. There is no other podman or notify_podman_cleanup reference in direct_agents.rs. The terminal agent's Restart
does notify on both of its paths: stop_live_agent (sweep.rs:2162 and 2187) and the already-ended path (core.rs:13698).
The container step itself is shared: the same reap_process_tree runs podman::stop_before_signals for the entry's scope,
whatever the agent kind.

After the scope is killed the container's monitor is gone, so a later Stop or Delete finds no monitor and cannot give
the warning (R-6X36H). The only trace is the supervisor's log.

Contract: R-WJ1HG (CONTRACT/process-cleanup.md): 'Stop, Restart and tab close tell the user about the Podman failure in
the session's notifications.' No exception for direct agents. R-RZNNN
(crates/farhelm-supervisor/src/service/status/INTERNALS.md:233) says the same for the notification.

Route: a session with a directly integrated agent (Antigravity (Farhelm)) on a Linux host with a systemd user manager.
The agent ran a rootless container whose monitor is in the agent's scope. Press Restart when `podman stop` fails or
times out and the state check does not confirm that the container stopped.

Test gap: failed_podman_stop_warns_on_restart_and_in_the_delete_reply (crates/farhelm/tests/e2e/scoped_podman.rs:292)
restarts a terminal agent only (a shell command running fake-agent).

Smaller variant, same cause: the cleanup of a relaunch that failed also ignores a successful sweep's report
(core/host_restart.rs:822 and direct_agents.rs:3727). A container started in that short window is unlikely, and no
ordinary route to it was established.

How to verify: read the function and its one production caller, then compare with core.rs:13687-13700.

Fix: have sweep_before_direct_restart return the raw result and call notify_podman_cleanup(entry,
Reaped::from_result(&reaped)) before propagating an error. It must run before begin_relaunch_named claims the next
generation, because the store accepts a warning only for the row's current generation (store.rs:7218-7222;
notifications.rs:362-363). Add a direct-agent case to the end-to-end test.

Confidence: confirmed from source by four reviewers; not observed in a run.

Possible cover: none known.
