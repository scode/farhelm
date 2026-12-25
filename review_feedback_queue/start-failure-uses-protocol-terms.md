# A chat agent that quits while starting is reported in protocol terms

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts a chat agent whose program quits at once, perhaps because of a broken install or a wrapper that fails.
The row reads 'Error', followed by 'the agent ended before its session opened'. To the user the session is the row they
just created and are looking at. If the agent printed nothing, that is all they get. They don't learn whether trying
again can help, or that Restart can't work here and Replace is the way on.

## Details

Bucket: `other`. The agent's own last output usually follows and carries the cause.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`ENDED_BEFORE_OPENING` and `INPUT_CLOSED_BEFORE_OPENING` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:240`,
`:267`) and 'the agent closed its output while still running' (about `:1369`) use session, input and output in the
protocol's sense. `status` adds the last stderr lines when there are any (`runtime.rs:2262-2281`). Other failures of the
same driver do name a next step ('Replace starts the session over', `direct_agent/acp.rs:2229-2235`).

The first text is also compared: `status` and the ranking of a user's Stop recognize it (`runtime.rs:2262-2281`,
`R-BDDCN`), so change the constant and not only what is shown.

Verify by reading the three strings.

Fix: 'The agent quit while starting' and 'The agent stopped responding while starting', then its last output, then the
action that is available: Replace after a first start, Restart when the session has a conversation.

Confidence: confirmed from source. Possible cover: `R-N0Z5E` and `R-8SQ2T`
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) specify the error and its excerpt, not these words.
