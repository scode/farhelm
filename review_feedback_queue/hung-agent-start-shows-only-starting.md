# A chat agent that never finishes starting looks the same as a slow one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts or restarts Antigravity (Farhelm) and the pane says 'Starting…'. The line does not move and shows no
time. After ten minutes it looks exactly as it did after one second. If the agent waits for a network that is down, it
stays like that for good. Prompts typed meanwhile are accepted and listed as queued, which suggests progress. Nothing
tells the user how long it has been, or that they can stop the session and look at the agent on that host.

## Details

Bucket: `other`. Nothing is lost and Stop works. It would be `high` if the shipped agent is shown to hang silently in an
ordinary case, such as no network or a missing sign-in.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`ACTIVITY_STARTING` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:539-542`) is a fixed mark and word, and
`activity_state` (`view.rs:8213-8215`) returns it without a duration or motion. A running turn has a moving mark, its
time and its current action.

On the host nothing limits the wait. The driver sends its opening request and then `session/new`, a resume or a load
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:2045-2141`), and moves on only when the answer comes. The runtime
fails a start on an error answer, an exit, or five seconds after the agent closed its output or stopped reading its
input (`direct_agent/runtime.rs:251`, `:1357-1441`). An agent that keeps both open and says nothing meets none of these.
What it prints to stderr while starting is shown (`R-8SQ2T`), so an agent that explains itself is covered.

Verify by driving a core through its opening request and advancing time with no output: the phase stays Starting and the
line stays the same.

Fix: show the time since the start on this line. After a minute or so without an answer, add that the agent has not
answered yet and that the session can be stopped. Do not fail the start by a timer, since a checkout can legitimately
take minutes. The time would also help `direct-agent-clone-shows-only-starting.md` and
`startup-output-stops-at-forty-lines.md`, which are separate gaps in what the start shows.

Confidence: confirmed from source for what is shown and for the missing limit. The unverified premise is that the
installed agent can stay silent rather than fail. Possible cover: `R-0STE1` (`CONTRACT/direct-agents.md`) specifies the
words; it does not discuss a start that never ends.
