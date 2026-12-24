# Delete can wait up to 30 minutes behind a sandbox or container launch the session's agent asked for

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent asks Farhelm to start a session in a new sandbox or container, and the user allows it. If the user then deletes
that agent's session, nothing is stopped or deleted until the new environment is ready or has failed, which may take up
to 30 minutes. After 20 seconds the app says the host did not answer and Delete is still running, without naming the
cause. The agent goes on changing files, and the session disappears by itself later.

## Details

Bucket: `high`. Delete appears stuck for up to about 30 minutes while the agent it should end keeps working, and the
session is then removed even if the user has gone back to it. Reviewers split between high and other; the higher one is
taken. Stop still works and Delete does complete.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-1/l1`, `sup-handlers-1/l22`, `sup-connection-1/f2`, `proto-core-3/f3`,
`helm-sessions-2/l8`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-4TE2D, R-MZC01, R-XMMNT and R-VG710 (`crates/SHARED/agent-relay.md`) together specify
the wait, but none accepts this length: R-4TE2D sizes it at "up to nine and a half minutes". R-EMX7P
(`CONTRACT/host-operation-waits.md`) accepts queueing but says such waits "are expected to last seconds". R-JEEEJ covers
only the 20-second reply. Triage may treat it as a spec question.

An agent request that changes something claims its session's request fence before it is relayed
(crates/farhelm-supervisor/src/service/handlers.rs:3640-3660) and holds it until the helm answers
(service/agent_relay.rs:335-388). The user's Delete claims the same fence first, with no time limit, before it stops
anything (handlers.rs:1371). For create, clone and create-environment the relay waits 30 seconds, plus 9 minutes for
approval, plus 30 minutes for the launch (agent_relay.rs:721-726; core.rs:404-418 and 492-494). The helm answers only
when the launch ends or after its own 30-minute limit (crates/farhelm-helm/src/agent_requests.rs:4951). When a Delete
starts, the helm denies cards that are still waiting (crates/farhelm-helm/src/sessions.rs:4395, approvals.rs:276), so
the approval part is handled. Nothing does the same for a launch already allowed. The helm stops waiting for the Delete
after 20 seconds (`sessions.rs:3979`) and answers 504 with "the host did not answer within 20 seconds; Delete is still
running" (`sessions.rs:4283-4286`), which blames the host.

Replace has the same wait on its delete half, after its replacement already runs
(`crates/farhelm-helm/src/sessions.rs:5307-5329`).

What the app shows (read, not run): the request settles as a refusal at the 504
(`crates/gui/farhelm-gui/src/operations.rs:651-654`). The progress on the row, the header and the terminal scrim goes
(R-GDF5Z, `session_list/delete.rs`), and the session's commands are available again. The helm's words stay as a red line
under the row, in its menu and below the open session's header (`session_list/outcome.rs`). Nothing names the launch.
When the launch ends, the pending Delete runs, and the session goes together with anything done in it since. While the
Delete is pending, the helm's deleting mark refuses pin, mute and group writes (`sessions.rs:4570`).

Why it is wrong: the wait protects little here. The launch is a task the helm owns and carries on by itself
(agent_requests.rs, the comment before run_owned; R-J2P84), and when the 30-minute limit passes, the fence is released
with the launch still running. Holding the Delete delays the stop the user asked for without tying the launch to the
session. The code comments show the delay was considered for approvals (approvals.rs:266-275) but not for launches.
R-4TE2D reasons from a hold of at most nine and a half minutes; R-VG710 later added 30 minutes for launches without
discussing Delete.

R-MZC01's reason for fencing creates, a session "nobody was told about", carries little weight here. R-J2P84 lets the
launch carry on and shows the session in listings, and R-J2N01 already accepts a create that lands after its asker is
deleted. R-YMBBX explains the fence for a spawn on the same host, but an environment launch has no parent to protect.
The wait also conflicts with R-K3WPG, which says Delete removes the session in any state and terminates its agent.

Route: an agent runs `farhelm agent create-environment`, or create or clone where the template or source leads to a new
environment. The user allows the card, or has allowed that host's requests already. The user then confirms Delete on the
agent's session while the environment is being set up. Stop does not take this fence, so a user who presses Stop first
does stop the agent, but the Delete still waits.

Verify: read the lines above. A test can hold the helm's answer to an allowed launch and check whether a Delete of the
asking session proceeds.

Two sibling paths behave better. An agent's delete refuses at once when the fence is held (R-3GFG3), and the environment
Delete waits with a limit and then says truthfully that the session is busy and nothing was deleted (`handlers.rs`,
`handle_delete_session_or_seal` with `seal_delete_wait`).

Fix: release the fence once an allowed launch has been handed to its own task, or have the Delete's mark make the helm
answer the waiting agent at once with the existing "still being set up, it carries on" outcome. At the least, tell the
user what the Delete is waiting for.

Another option is to bound the ordinary Delete's wait as the environment Delete's is. R-4TE2D should state whatever
length remains.

Confidence: confirmed from source. Nothing was executed, and how long real launches take was not measured. That the row
returns after the 504 rests on R-GDF5Z and the code read, not on a run.
