# Restarting into another conversation still shows the one that was left

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user cleared a chat, worked a little, and now wants the earlier conversation back. They enter its ID under Restart
with…. The pane still shows the short new conversation, followed by 'Restarted: the conversation continues below'. The
agent, however, is now in the earlier one, and none of that is on screen. The user may think that the ID was ignored and
restart again, or refer to the text they see and get answers that make no sense.

## Details

Bucket: `high`: the screen shows one conversation while the agent works in another, for as long as the session lives. If
naming another conversation is judged rare, `other` fits.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`restart_carry` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:869-917`) refuses to carry one
conversation's transcript into another only when the user named none. With a named conversation it keeps the transcript
and adds the separator, whose text is fixed (`crates/farhelm-proto/src/direct_agent.rs:150`). The driver continues the
named conversation with `session/resume` when it can (`crates/farhelm-supervisor/src/direct_agent/acp.rs:2063`), which
replays nothing. Only a `session/load` would replace what is shown.

Verify with `a_named_restart_with_resumes_the_named_conversation` (`crates/farhelm/tests/e2e/direct_agents.rs`, about
line 3066), which pins the earlier run's text above the separator.

Fix: when the named conversation is not the run's own, prefer `session/load`, or leave the old transcript out. At least
say that the messages above belong to another conversation. The app recognizes the separator by its exact text, and the
comment on the constant explains what a change would break, so a second line is safer than new wording.

Confidence: confirmed from source and that test. `efforts/direct-agent-experience.md` ('Review of
antigravity-acp-mode-config') records Antigravity 1.6.1 restarting by `session/resume`. Possible cover: `R-RG0ME`
(`crates/farhelm-supervisor/src/service/core/CONTRACT.md`) says a named Restart with keeps the 'carried transcript
included', and `R-TK73X` describes the separator. Neither mentions the mismatch.
