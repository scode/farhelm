# No test checks that a refused Restart with leaves the running agent alone

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a future change made Farhelm stop the user's working agent and only then say that the changed launch cannot be used,
the tests meant to guard this would still pass.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`. The regression it would
miss is ending a user's running agent.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/restart_with_resume.rs:588`.

`assert_restart_with_refused` (`restart_with_resume.rs:588`) sends Restart with and `stop_if_running`=true, then
compares only the error kind, its text, the stored launch and the listed launch. It does not check the session's status,
process, terminal or launch generation. Its three callers are the launch-kind refusal (686), the agent-type refusal
(742) and the no-captured-conversation refusal (767). R-8J5JV (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`)
says a restart whose offer is not resume is refused 'before anything is stopped' and lists 767 as enforcement. Its other
two citations do not close the gap for a terminal agent: `only_a_resume_offer_relaunches` (`service/core.rs:19303`)
calls the pure function `relaunch_argv` with no supervisor or agent, and the `direct_agents.rs` test covers directly
integrated agents. R-2S4A6 cites 686 for the kind refusal.

The shipped code is correct today by source: `restart_session_named` makes all three refusals before
`refuse_unconsented_stop`, `settle_outstanding_launches` and `stop_live_agent` (`service/core.rs`, the `restart_with`
block in the function at 13187). This is a missing check, not a product bug. Neighbouring cases are covered: plain
Restart without a captured conversation (`hook_identity.rs`,
`an_unhooked_claude_session_cannot_be_restarted_after_input`, compares generation and terminal identity), an invalid
launch (`restart_with_refuses_a_bundle_loading_would_refuse_and_stops_nothing` checks `is_live`), malformed named argv
(live echo), and a retired Grok launch (`agent_listing_real_stack.rs`, generation plus a live exchange). The reviewer
read or grepped the supervisor-client, supervisor-unit and web-API senders of Restart with under crates/ and found no
other test that expects one of these three refusals from a running supervisor.

Smaller sibling: `a_stored_direct_agent_session_without_a_conversation_refuses_a_plain_restart`
(`structured_launches.rs`, test ending near 2660) says in its docstring that the refusal must come before anything is
stopped or a generation is opened. It checks only the message, kind and stored launch, and its program is `true`, which
has nothing left to stop. Comparing the stored generation would cover the second half.

How to verify: source only; no test was run. Moving the `restart_with` refusals after `stop_live_agent` would leave
every assertion in the helper true.

Fix: have the helper compare `agent_terminal_identity` and the generation before and after, and assert the listed status
is live.

Reviewer's suggested bucket: other. Test-only, and the code is right today.

Confidence: confirmed by source.

Possible cover: none known.
