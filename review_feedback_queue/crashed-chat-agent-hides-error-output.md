# When a chat agent crashes, Farhelm keeps its last error output to itself

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is working with an agent and its process dies: an expired sign-in, a panic, a full disk. The chat says 'The
agent ended (exit code 1)' and nothing else. In a terminal session the crash message would be the last thing on screen.
Here Farhelm has those last lines but shows them nowhere, so the user can't tell what went wrong or whether Restart will
help.

## Details

Bucket: `other`. Restart continues the conversation. It would be `high` if crashes of the shipped agent turn out to be
common.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`on_stderr_line` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1121-1152`) shows error output only until the
agent answers its first request. Later lines go to a short tail that only a recorded error quotes (`excerpt`,
`runtime.rs:1482-1508`). `on_exited` (`:1231-1274`) records an error only when the agent ended before its session
opened, so the exit of a working agent has none. The app draws the exit code or signal
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2431-2438`). An agent that closes its output while it goes on
running does get its last lines quoted in the session's error.

Verify in a runtime test: a ready core, one stderr line, then exit code 1, and look for the line in the events and the
status.

Fix: when a ready agent ends with a nonzero code or a signal that no Stop asked for, add its last error output to the
chat beside the exit. Hiding routine error output while the agent works stays right.

Confidence: confirmed from source that the lines are held and not shown. Unverified: whether the installed agent
explains its crashes there. Possible cover: `R-8SQ2T` and `R-XSS0B`
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) specify the excerpt for failed starts and lost sessions and
say nothing about this exit.
