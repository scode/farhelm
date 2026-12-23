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
