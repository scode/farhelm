# A hung shell tab blocks both closing it and deleting its session

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

A session's agent has ended, but the process behind one of its shell tabs has hung. Closing the tab is refused with
advice to delete the session, and deleting the session is refused because Farhelm cannot tell whether the tab is still
running. Restarting the session and then deleting it works, but a session that cannot restart stays stuck until the hung
process answers or ends.

## Details

Bucket: `other`. The reviewer set this aside because it predates the group and could not be `highest`. The commissioner
recorded it, because no rule accepts it.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `helm-config-and-hosts/l3` (findings log line 21); location:
`crates/farhelm-supervisor/src/service/core.rs:14897`. Source and contract analysis only.

The behavior is real by source and out of scope. DeleteGuard::for_session gives AgentEnded for an ended agent with a
listed tab, still_alive_for_delete refuses on untold() for the unreadable tab although the question covered closing
tabs, and the tab's Close refuses with 'deleting the session ends it'. Not introduced or worsened here: the check is
from #2896 and #3024 (November 2026), and before #5983 a tab whose reconnect had failed was settled from its record,
where a hung host reads as unreadable and refuses the same Delete. #5983's only difference is a tab whose host answers
again but has not been re-adopted yet: it refuses until the next retry, which is delayed by the re-adoption backoff.
Rules: sweep/CONTRACT.md R-FECXS says the guard counts a tab 'as "cannot tell" when it cannot read its host'; it does
not discuss a Delete whose question covered the tabs. Way out by source: Restart leaves tabs alone and works on an ended
agent; the row then shows a running agent with tabs, whose Delete is unconditional and ends the hung host. A session
that cannot restart has no such way out while the host hangs. Worth the maintainer's attention as a separate, older
item. It could not be highest: nothing is lost, and the hang must be in a tab host.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-hosts-2/f3`. Bucket raised from `other` to `high`: The session is stuck in
the app and the advice given does not work, which is a severe but uncommon failure, so `high` at its lower end. Nothing
is lost, and Restart is an unadvertised way out. The existing queue item is in `other`; triage or the coordinator should
decide whether to move it.

Added from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (source analysis only, not executed;
the reviewer suggested `high`, at its lower end, because the session is stuck in the app and the advice it gives does
not work).

More routes to the same state. The user can get there by pressing Stop first: Stop ends the agent, leaves the unreadable
tab and reports it, and the same Delete that would have worked while the agent ran is then refused. Replace shares the
guard. The agent CLI's Delete also sends `AgentEnded` here, with `--stop-if-running` too (`agent_delete_guard`,
`crates/farhelm-helm/src/agent_requests.rs`).

There is a second refusal point behind the first. `still_alive_for_delete`
(`crates/farhelm-supervisor/src/service/core.rs:14764`, check at 14910) refuses on `hosts.untold()` before it looks at
`require_no_tabs`, and `untold()` counts every unavailable tab
(`crates/farhelm-supervisor/src/service/session_hosts.rs:996-1032`). `sweep_roots(guarded)` would also refuse a tab that
was adopted and then lost (`session_hosts.rs:861-869`). A fix needs both. The `FailedRun` branch of
`still_alive_for_delete` already accepts unreadable tabs when the warning covered all tabs, so there is a precedent.

The rules conflict. The code follows `R-NNGTQ` ("An unreadable tab, or an unreadable recorded host other than that
adopted main terminal, still refuses") and the exception paragraph of `R-9BG71`. But `R-9BG71` also says "A warning that
explicitly covers all tabs still covers them", and `R-06A3M` says of the placeholder "the session's Delete ends it".
`R-1P2ZG`, which lists the accepted undeletable states, names the unreadable-host case only for a Delete or Replace
"showing no tabs" and for recorded agent hosts, so this state is not listed as accepted.

Two tests hide the defect. `an_unreadable_tab_host_at_restart_is_listed_refused_and_deleted` and
`a_tab_runtime_that_becomes_unreadable_is_untold_and_deleted` (`crates/farhelm/tests/e2e/host_tabs.rs:1109`, `1234`)
reach exactly this state, then send `NothingAlive` (refused) and `Unconditional` (succeeds). The app sends neither for
an ended agent with a listed tab, so the tests show Delete recovering the session where the app's Delete does not. To
see the defect, change the guard in either test to `DeleteGuard::for_session` of the listed row.

Way out, in more detail: Restart skips tab records (`settle_outstanding_launches`, `core/host_restart.rs`), but nothing
tells the user that Restart followed by Delete works. Otherwise the host must answer again; re-adoption keeps retrying
only the reasons that can pass (`Unavailability::may_pass`, `hosts/terminal.rs`).

Fix: when the guard's warning covered all tabs, let an unreadable tab host be ended the way the `Unconditional` and
`FailedRun` paths do, in both `still_alive_for_delete` and `sweep_roots`, while still refusing unreadable agent and main
hosts. Update `R-9BG71`, `R-NNGTQ`, `R-JTD92` and `R-FECXS` to match. The alternative is to list the state in `R-1P2ZG`
and correct Close's advice. Either way, use the app's guard in the two tests.
