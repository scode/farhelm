# A failed Restart advises giving up the conversation although Restart would still work

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user restarts a long-running chat while the network is down or a sign-in has expired. The session shows: 'Restart
could not continue conversation <id>: <agent's error>. Restart never starts a new conversation, so none was opened;
Replace starts the session over.' The only action named is the one that gives up the conversation. They press it and go
on in an empty session. Pressing Restart again a minute later would have kept everything.

A mistyped conversation ID in Restart with… ends the same way. The running agent is stopped, the new one can't find the
ID, and the error again offers only Replace, although plain Restart goes back to the conversation the user was in.

## Details

Bucket: `high`. An ordinary failure leads the user to abandon their context on Farhelm's own advice. It is not `highest`
as established, because the agent keeps the conversation and the user has to choose Replace. It would be if the
conversation could not be reopened after that.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`cannot_continue` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:2094-2116`) has one ending for every cause. The
doc comment above it knows the difference: a failed resume or load 'may be passing', while an agent that offers neither
can never work. The callers know which case they have (`acp.rs:2050-2085` for the lasting ones, `:3673-3710` for a
refused resume or load). The named-start text has the same gap.

Restart with takes the entered ID as given and stops the old agent before the new one finds the ID unknown
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:3376-3385`, `:3618`). The session keeps the conversation
it had until a run reports another (`R-A6JEC`).

Verify with the driver test `a_restart_whose_resume_and_load_fail_opens_no_conversation_and_fails`, which pins both the
text and the kept capture.

Fix: for a refused resume or load, say that the conversation is still saved and that Restart can be tried again once the
cause is fixed, and name Replace second as the way to give it up. When the failed ID is not the session's recorded one,
say that Restart goes back to the earlier conversation. Keep today's ending for the lasting cases.

Confidence: confirmed from source for the text and for Restart staying available. What a real agent answers when offline
was not checked. Possible cover: `R-A6JEC` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) requires the error
to name Replace and also says that such a failure 'may pass on another try'; it does not accept leaving that out.
`plans/queue/direct-approvals-show-the-action.md` changes the middle of this text and keeps its ending, so coordinate
with it.

Restart stays offered beside the error, and its hover text says "restarting resumes this conversation". The line below
the transcript names no remedy on purpose (`FAILED_TEXT`, `crates/gui/farhelm-gui/src/direct_agent/view.rs:501-505`), so
the error is the only advice the user gets. For an agent that can continue no conversation, the ending can stay and
should name Restart with as well, as `restart_with_pointer` in `session_list/restart.rs` does.
