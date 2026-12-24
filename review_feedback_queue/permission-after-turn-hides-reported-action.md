# A permission question asked after the turn ended can leave out the command reported earlier

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the agent finishes answering a prompt and only then asks permission for a tool call it had already described during
that answer, Farhelm may show just the wording of the question. The command or file change it was told about earlier is
left out. The user could then allow something they were not shown.

## Details

Bucket: `other`. Approving a command or edit that was not shown would be `highest`. No capture shows the agent sending
such a request, so it is placed by what is established. A recorded session that shows one would move it to `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-direct-acp-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover for triage: FILTER.md's unestablished-route filter. Not applied, because
the audit in efforts/direct-agent-experience.md cites the vendor's release notes for permission requests after a turn,
which supports half of the premise. R-5B6V2 says a request about an ended call 'names a call of its own' but accepts no
hidden command. R-2G0T3 names no such gap.

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:3436`.

When the agent answers the open turn's prompt, on_response clears the lost-tool-state guard (acp.rs:3610) and
end_turn(TurnEnd::Over) calls cancel_running_calls (acp.rs:3436, 4490), which marks every running call ended and drops
its kept action. If the agent then sends session/request_permission naming such a call, on_request (acp.rs:3789) finds
no running call and no guard, takes the call as new with an empty base action, and shows only what the request gives.
The driver knows the difference between a call the agent ended and one it ended itself, but does not record it. A turn
ended by a prompt sent mid-turn does not have the problem: TurnEnd::Superseded skips cancel_running_calls
(acp.rs:3435-3437), so its calls keep their actions.

R-2G0T3 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) has a request carry the whole action, with left-out
fields taken from what the agent last reported 'for that call while it runs', and cancels a request when that is unknown
after a gap, a dropped message or an eviction. The turn's end is not among those cases, and no accepted gap there names
it. R-5B6V2 (crates/farhelm-proto/src/direct_agent/CONTRACT.md) says a request about a call that already ended names a
call of its own, but not that this may hide the earlier command.

The clearing rests on an assumption stated in the message of commit c6388d65a: 'Only the agent's own answer to a turn
shows that it is done with them.' efforts/direct-agent-experience.md:2442, which cites the agy 1.5.10 release notes for
forwarding activity and permission requests after a turn, speaks against it.

Checks done: read on_response, end_turn, cancel_running_calls, on_request, remember_call and update_tool, and R-2G0T3,
R-5B6V2, R-MG4R6 and R-7SXR6. a_request_after_its_call_ended_names_a_call_of_its_own (acp/tests.rs:3758) covers only a
call the agent itself reported completed. a_prompt_waits_for_a_permission_request_made_between_turns (acp/tests.rs:3195)
covers a request between turns, but not one about a call reported before the turn ended. Searched efforts,
harness-antigravity.md, docs/harness-drift-tests.md and the scripted agent for a capture; none shows one.

Missing premise: that agy sends such a request for a call it reported before the turn's answer. Line 2439 says 1.5.15
holds the turn open for non-daemon background work and subagents, which leaves daemons. That a request can leave the
command out is stated by the maintainers in the same commit message ('A permission request can leave out the command and
give only a summary, because the agent takes the client to know the call already'), without a recording. A recorded agy
session with background work asking after the turn would settle it.

Two related defects are separate, and fixing one leaves the others. `start_tool` (acp.rs:4353) blanks the action of a
call that is still running when its start is repeated, against R-2G0T3's text. This one drops it at the turn's end,
where R-2G0T3 is silent. The other (acp.rs:3966) is a request's own body replacing the reported one, which R-2G0T3
specifies.

Fix sketch: remember that a call was ended by the turn rather than by the agent, and answer a request under its ID
cancelled with a warning, or show the kept action.

Suggested bucket: other as established, since the route is not shown in the shipped agent; highest if it is, because the
user would approve an action they were not shown. Confidence: confirmed for the driver's behavior by source reading, not
execution; likely at most for the route.

possible_cover: R-5B6V2, partly.
