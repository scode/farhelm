# A failed turn looks like a finished one in the session list

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts several Antigravity (Farhelm) sessions and turns to something else. One hits a quota limit or an outage
within seconds. Farhelm knows that the turn failed and says so in the chat, but the row goes from Running to Idle like a
completed one, and the finished sound plays if it is on. The user comes back later expecting results and only then
learns that nothing was done.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. The row's new-output mark still draws the user back, and the finished sound is off by
default. `high` is arguable, because running sessions side by side is what the list is for.

The answer to a prompt that failed writes the notice "the turn failed: …" and ends the turn with `StopReason::Error`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs`, about 3705-3727). A refusal and a reached limit are distinct stop
reasons as well. The listed status looks only at whether a turn is open (`direct_agent/runtime.rs`, about 2701-2706),
and the sound rings on every Running to Idle change (`crates/gui/farhelm-gui/src/sounds/rules.rs:251`).

A terminal agent has the same limit, but there Farhelm can only see the screen. Here the protocol states the outcome.

Verify by reading these places, or with a stand-in agent that answers a prompt with an error.

Fix: carry the outcome of the last turn to the row, for example "Idle, last turn failed" in its help and mark, and do
not play the finished sound for it. This needs a new field between Farhelm's parts.

Confidence: confirmed from source for the status and the sound. Not verified: that the shipped agent reports a quota or
outage as a protocol error rather than as ordinary reply text. Possible cover: R-N0Z5E
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) says that such a run is "Idle at rest" and gives no reason
for treating a failed turn alike.
