# A chat session that shows as exited can't be deleted while its agent's process hangs

Reviewed commit: affc0f2aa40ec2f016bef5e6e69967426ef97296

## TLDR

A chat agent has exited and its session says so. The supervisor then restarts, and the process that held the agent hangs
instead of answering. From then on every Delete is refused with "try again shortly", for as long as the process hangs.
Farhelm could end that process, but only if the user agrees to stop a running agent, and it never asks that about a
session that shows as exited.

## Details

Bucket: `high`. The session is stuck and the advice doesn't help, as in
`trailing-hung-shell-tab-blocks-close-and-delete.md` (`high`). Nothing is lost and it needs a hung process, so `other`
is defensible.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- The plan `deletes-finish-or-say-why` ends hung terminal tabs only, and keeps refusing over an unreadable agent host.
- The plan `status-follows-the-agent` makes the supervisor report this state as provisionally unknown, but the app keeps
  showing the exit. The plan notes that Delete refuses the same session and leaves that alone.
- `trailing-refused-host-exited-after-supervisor-restart.md` is the Uninstall side of the same state.
- No TODO.md or BUGS.md entry covers it. For R-1P2ZG, see "Possible cover".

Location: `crates/farhelm-supervisor/src/service/core.rs:15081` (`still_alive_for_delete`) and
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1112` (`unreadable_direct_delete_refusal`)

After the restart, the new runtime connects to the agent host. A hung host's socket accepts and never answers, so the
runtime retries without end, and its `agent_running()` (`direct_agent/runtime.rs:2615`) stays `None`. The listing still
shows the recorded exit (`service/status.rs`, `session_status`). An exit that the current runtime saw itself survives a
lost connection, so the supervisor restart is part of the route.

For a row that shows an ended agent, `DeleteGuard::for_session` (`farhelm-proto/src/lib.rs`) gives a guard that requires
the agent to have ended: `NothingAlive`, or `AgentEnded` if the row lists tabs. `still_alive_for_delete` then finds
`None` and refuses with `retrying_host_refusal`: nothing was deleted; try again shortly.

A Delete that agrees to end a running agent does go through. `DeleteGuard::Unconditional` skips this check, and teardown
ends the process that serves the socket with a verified signal (R-FYA95, R-JTD92). The test
`an_unconditional_delete_signals_a_stopped_host_its_runtime_never_adopted` (`service/core/tests/direct_agents.rs:8268`)
covers that. But nothing the user has sends it for such a row:

- The app always uses `for_session` (`session_list/delete.rs:85`), also when confirmations are off.
- `farhelm agent` picks `NothingAlive` or `AgentEnded` for an ended agent even with `--stop-if-running`
  (`agent_delete_guard`, `farhelm-helm/src/agent_requests.rs`).

Replace uses the same guard, and Stop and Restart refuse the same state. The ways out are the host answering again, or
its process ending (a kill or a reboot). Sessions in a sandbox or container are not affected: their Delete carries
consent to stop the agent unless the row shows Error (R-KDK57).

What the rules say: R-NNGTQ and R-JTD92 have a guarded Delete refuse over an unreadable host, and an unconditional one
end it. R-0GZCQ wants a failure to give an actionable error. The refusal itself follows the rules; what is missing is a
way to give the consent.

Verify: stage the test above with a recorded exit. Delete with `DeleteGuard::for_session` of the listed row, which
should be refused, and then with `Unconditional`, which should succeed.

Fix: when the agent host can't be read, let the app ask once more, saying that the agent's process doesn't answer and
Delete will end it, and send the Delete with that consent. The alternative is to accept the gap in R-1P2ZG and word the
refusal so that it names something that works.

Confidence: confirmed from source, including that the unconditional Delete works. Not confirmed: how often an agent host
hangs like this. Not executed.

Possible cover: R-1P2ZG (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) accepts, as a known gap, that such
sessions stay undeletable from the app. It names recorded agent hosts that no runtime holds, such as another run's. Here
the session's own runtime holds the host and keeps retrying it, which the rule doesn't name.
