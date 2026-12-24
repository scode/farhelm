# A tool call started between turns still says running after the agent ended

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the agent starts a tool call while no turn is open and then exits, its row keeps the running mark and the word
"running" under the line that says the agent ended.

## Details

Bucket: `other`. A wrong word on a row of an ended session.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-1/f5`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: Possible cover: the filter for harm without an established route, since no capture shows
the agent starting a call between turns. Its release notes hint at activity after a turn, so the match is not clear.

Location: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2357`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

The supervisor cancels running calls when a turn ends or output is lost (cancel_running_calls,
crates/farhelm-supervisor/src/direct_agent/acp.rs:4490, called from end_turn at 3436 and lose_tool_state at 4515). When
the agent ends, on_end calls end_turn only if a turn is open (acp.rs:5113-5126), so with no turn nothing cancels the
call and no finish is sent. The model does nothing about it on Exited (transcript.rs:1276-1282) or on PhaseChanged to
SessionLost (transcript.rs:1004-1020). laid_out does know the agent is gone, since it drops the live clock with closed()
and says 'A lost session can leave a drawer without a finish' (transcript.rs:2186-2191), but the mark and the stat still
read running (2174-2180, 2357). A Restart then closes it as cancelled.

Route: the driver accepts tool_call with no turn open (acp.rs:4147-4160) and its own comment says 'an agent may start
one between turns' (acp.rs:5031). After that the agent exits, is stopped, or closes its output. No capture shows it.
Searched: every tracked file with ACP messages (plans, queue and triage files left out). The fake agent and the driver,
runtime and checkpoint tests write their own messages, and the checkpoint fixtures v1 to v7 come from such tests. The
live drift cases (crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs, acp_mid_turn_prompt.rs) keep only
request methods, IDs and replies and drop the agent's updates on purpose. The screen fixtures are of the terminal agent.
One indirect sign: efforts/direct-agent-experience.md:2442 says that the agent's release notes for 1.5.10 describe
'forwarding activity and permission requests after a turn'. That is a report of release notes, not an observed call.

Why wrong: R-P2FZ3 (CONTRACT/direct-agents.md) says a lost connection says what happened, and R-F20D9 stops calling an
open call unfinished once 'the agent is gone'. The row contradicts both.

Test: a_completed_command_folds_and_says_its_exit_is_unknown (transcript.rs:3912) asserts 'running' after Exited, but
its Spec speaks only of the drawer starting closed, not of what the row says.

Fix: in on_end, cancel running calls whether or not a turn is open; and in the view, give a call without an outcome
neutral words once closed() is true.

Confidence: likely; the code path is confirmed from source, that a shipped agent starts calls between turns is not.

Possible cover: none known.
