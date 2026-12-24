# A tool call started between turns stays shown as running after the agent has ended

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a directly integrated agent ends (Stop, crash or exit) while a command it started outside any turn is still shown as
running, the finished session's transcript keeps showing that command as running until a Restart.

## Details

Bucket: `other`. A wrong label in the transcript of a session that has ended; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-acp-2/f2`, `sup-direct-acp-1/f5`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: No cover found. The filter for rare, self-correcting glitches does not match, because the
wrong label stays until a Restart.

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:5113`.

on_end (crates/farhelm-supervisor/src/direct_agent/acp.rs:5113-5130) reports running calls cancelled only through
end_turn, which it calls only when state.turn is Some; end_turn is what calls cancel_running_calls (acp.rs:3429-3437). A
call started with no turn open is accepted by start_tool (acp.rs:4347-4380), which checks no turn, and the
Phase::Clearing comment at acp.rs:5045-5047 says an agent may start one between turns. The runtime then emits only
Exited (crates/farhelm-supervisor/src/direct_agent/runtime.rs:1249), and the desktop's handling of Exited
(crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1274-1280) clears the turn and the held prompts but not open
tools; it closes them (cancel_open_tools) only at a Restart separator, and draws a call without an outcome as 'running'
(transcript.rs:2356). fail() (acp.rs:1772) has the same gap when a /clear's Guarded setup fails after the new
conversation started a call.

Verify by reading on_end with state.turn None and a running entry in state.calls.

Fix: call cancel_running_calls in on_end (and fail) whether or not a turn is open.

Suggested bucket: other: a wrong status in the transcript of an ended session, nothing lost. Confidence: likely. The
code path is confirmed; the unverified premise is that the shipped agent starts a tool call with no turn open.

possible_cover: none known; R-MG4R6 lists turn end, load replay and lost output as the synthetic endings and does not
mention an agent's end.

Support for the premise, short of a capture: the audit in the tree (`efforts/direct-agent-experience.md:2439-2443`) says
Antigravity CLI 1.5.10 'describes forwarding activity and permission requests after a turn', and that from 1.5.15
daemons need not hold a turn open. The reviewers did not read the vendor's notes themselves.

A second reviewer adds:

- `end_turn` itself returns at once without an open turn (acp.rs:3430). In the pane only the live clock is withheld; an
  outcome of None still draws the running mark and the word 'running'
  (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2175-2184` and 2356-2358).
- A permission request about an unknown call starts a call too (`on_request`, the `(None, Some(key))` arm).
- The driver's authors expect the state: `a_clear_opens_a_fresh_conversation_without_a_second_startup`
  (`acp/tests.rs:5118`) sends a tool_call after the turn's answer, comments 'A tool call the agent reports after its
  turn ended stays open' and asserts one running call.
- `the_agent_ending_resolves_everything_it_was_waiting_on` (`acp/tests.rs:4425`) ends the agent with a turn, a request
  and a held prompt but no tool call running, so its name promises more than it checks. To verify, take the clear test's
  setup, end the agent instead of clearing and look for a ToolCallFinished.
