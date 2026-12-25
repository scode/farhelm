# A system line during a reply cuts it in two and swaps code and prose after it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent is writing a long code block when you change its effort, and the agent refuses the change. Farhelm's line
about it lands in the middle of the answer, even in the middle of a word. Below it the code goes on as ordinary text: a
`# comment` becomes a heading and stars disappear. The block's closing line then opens a new one, so the explanation
after it is drawn as code. Coming back to the session later does not repair it.

## Details

The app adds arriving text to a reply only if the reply is the last thing in the conversation
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1093-1112`). A notice is an item of its own (about 1301), so the
next piece of text begins a new reply. Each reply is read from scratch (`reply_into`, with a fresh `ReplyBlocks` at
3019), so the open code block is forgotten.

The host keeps some of these lines between the pieces of the reply: a setting the agent did not accept
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:3834-3842`), a line of output that isn't a protocol message
(4551-4574) and an update it doesn't know (4577-4589). A reattach therefore draws the same split.

`refused-input-splits-streaming-reply.md` (settled, its entry is in `TRIAGE_OUTCOMES_ARCHIVE.md`) covered the case where
the host refuses the user's own input, which only the open window sees. Its plan,
`plans/queue/direct-transcript-reads-right.md` PR 5, lists joining across recorded warnings under what is not built.

Verify by applying a reply piece that ends inside a code block, a notice, and the rest. Fix: carry the open block into
the continuing reply, or hold a notice until the reply's line or block ends.

Suggested bucket: `other`. It takes a system line during a reply, and only a code block or table makes it worse than a
break. Confidence: confirmed from source.

Possible cover: the settled finding above, for refused input only. R-PW8TS says tables never join across replies and
says nothing about code blocks or notices.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
