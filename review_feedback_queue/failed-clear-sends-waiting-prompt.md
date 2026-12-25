# A prompt typed after /clear goes to the old conversation when the clear fails

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user clears the conversation and at once types the first prompt of an unrelated task. The agent can't open a new
conversation. Farhelm says that the conversation was not cleared and, in the same moment, sends the prompt to the old
conversation. The agent starts the new task with all the context the user wanted gone, and there was no chance to take
the prompt back.

## Details

Bucket: `other`. It needs a refused clear and a prompt typed before the answer, and the user can still stop the turn.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`keep_conversation` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3149-3156`) makes the run ready again, adds 'The
conversation was not cleared: …; it goes on as before' and sends the held prompts. It is used when the agent refuses, or
names no usable or no new conversation (`acp.rs:3182-3230`, `:3650-3658`).

Verify by answering `session/new` with an error in a driver test while a prompt is held.

Fix: hold prompts that followed the clear when it fails, and let the user send them or take them back.

Confidence: confirmed from source. How often the agent refuses a new conversation is unverified. Possible cover:
`R-BWGME` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) says such a prompt 'waits and goes to whichever
conversation the clear leaves'. It gives no reason and does not call this accepted.
