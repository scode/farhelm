# Refused input during a reply cuts it in two, so code reads as prose and prose as code

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the host refuses something you sent while the agent is writing its answer, the warning lands in the middle of the
answer and splits it, even inside a word. In a code block, the rest of the code is drawn as formatted text and
everything after the block as code. The next reconnect repairs it.

## Details

Bucket: `other`. Display only, and the next reconnect repairs it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-transcript-1/f3`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1262`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

PromptRefused, and the live Notice(Warning) for any other refused input
(crates/farhelm-supervisor/src/service/direct_stream.rs:95-107), push an item. The next AssistantTextDelta finds it last
and starts a new Item::Reply (transcript.rs:1032-1049). Each Reply is read on its own: reply_into starts with a fresh
ReplyBlocks (2715), so the open fence is forgotten and the block's closing fence opens a new one. table::find also sees
each part alone, so a table ends there. A word, address or path can be cut across two rows and lose its link, and the
first half gets a reply age of its own although the reply is still streaming (2140-2151), against R-3WY57's 'While text
is still streaming, show no age'. The supervisor keeps no such notice in its history, so a reattach joins the halves
again.

Route in shipped code: a prompt or setting change sent while the agent is not reading its input and the messages waiting
for it fill their bound is refused with NOT_READING_INPUT (crates/farhelm-supervisor/src/direct_agent/runtime.rs:913,
1495-1501), and the reply goes on once the output held back resumes. A late answer is refused as no longer waiting
(acp.rs:4882) while the agent already writes on. The queue limits apply after a cancel that the agent has not acted on
yet (acp.rs:3388, 4824-4834).

Why wrong: the same reply reads differently live and after a reattach, and the live reading shows prose as code. The
notice is about the user's input and no part of the conversation.

Verify: apply a reply delta that ends inside a fence, PromptRefused, then a delta with the rest and the closing fence,
and compare rows() with those of a snapshot of the two deltas.

Fix: insert a live-only refusal before the reply or thought that is still arriving, or let the next delta join it across
the notice. That also stops refusals from splitting thoughts, which moves the user's fold choices after a reconnect.

Confidence: confirmed from source, not executed.

Possible cover: none known.
