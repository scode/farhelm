# Stopping a working chat agent leaves crash-like errors in the chat

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Stop on a session whose agent is working, on purpose. The chat then ends with 'the agent ended before
it finished the turn' in red, 'The turn failed' in red, and 'The agent ended' with a signal or exit code. Someone who
reads it later to see how far the work got finds what looks like a crash. Only the session's row says that the user
stopped it. Stopping just the turn, by contrast, reads 'Turn cancelled'.

## Details

Bucket: `other`. Nothing is lost and the row has the right words.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`on_end` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:5497-5517`) writes an error notice and ends an open turn
with an error for every kind of end. `SessionEnd` (`direct_agent/driver.rs:234-252`) has no value for a stop the user
asked for, and `on_exited` (`direct_agent/runtime.rs:1231-1274`) always reports that the agent ended. The app words and
colors the result in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3425-3453`, and draws the exit at
`:2431-2438`. The supervisor does know about the stop, since the session row shows it.

Verify by stopping a session during a turn in a runtime test and reading the last events. Whether a Restart of a working
agent leaves the same lines above its separator was not traced.

Fix: let the runtime know that a user's Stop is under way, end the turn as cancelled, and write one calm line such as
'You stopped the agent during this turn'.

Confidence: confirmed from source for a Stop during a turn, not observed. Possible cover: `R-ZKTPS` and `R-158VX` cover
the row's annotation, not the chat.

An idle agent that the user stops leaves the same amber line, "The agent ended (signal 15)" or an exit code, also for
exit code 0 (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2433-2437`). For the user's own Stop, one quiet line
such as "You stopped the agent" is enough. Keep amber for endings that nobody asked for, and put a signal into words.
