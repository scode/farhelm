# The chat says the conversation continues right above an error that it could not

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user restarts a chat while the network is down. The old conversation reappears, followed by 'Restarted: the
conversation continues below'. Directly under it stands the error that Restart could not continue the conversation. The
two lines say opposite things. Each further failed attempt adds another pair, and they stay in the chat.

## Details

Bucket: `other`. The error is visible; the harm is a false statement beside it.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`restart_carry` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:900-906`) adds `RESTART_SEPARATOR`
(`crates/farhelm-proto/src/direct_agent.rs:150`) while the new run is being prepared. The resume or load runs later, and
`cannot_continue` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:2094-2116`) fails the run and keeps the carried
transcript.

Verify with the driver and service tests of a failed resume, reading the whole transcript.

Fix: word the boundary so that it is true before the outcome is known, such as 'Restarting this conversation', or let
the app draw the present words only once the new run is ready. The app finds the start of the current run by this exact
text, so transcripts written before a change must still be recognized (the comment on the constant). Changing only what
the app draws avoids that.

Confidence: confirmed from source. Possible cover: `R-TK73X` (`CONTRACT/sessions-restart.md`) describes 'a subtle
separator line' for a conversation that can be resumed and does not mention a failed one.
`failed-restart-advises-abandoning-conversation.md` is about the next line.
