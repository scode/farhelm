# Developer messages such as "unhandled agent_message_chunk content" appear in the conversation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Your shell prints a greeting when it starts, and each new session with the agent opens with an amber line, "ignored a
line of the agent's output that is not a protocol message". Or the agent answers with an image, and the conversation
shows a faint "unhandled agent_message_chunk content". You can't tell what was unhandled, whether something broke, or
that a piece of the answer is missing. The next image in the same run leaves no trace at all, so the reply simply has a
hole.

## Details

`unhandled` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4577-4589`) writes `unhandled` and the protocol's own
name for the message, and says nothing for a kind it has already named in this run. `on_update` sends every part of a
reply that isn't text there (`acp.rs:4481`), as well as updates this version doesn't know. `noise` (4551-4574) quotes
the first few lines that aren't protocol messages as warnings. The app draws a notice's text as it is
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, about 2397-2404).

The code already found this harmful for two kinds: a comment near `acp.rs:4533` says that reporting routine updates as
unhandled "made a healthy turn look broken". They were silenced, and the wording stayed.

Verify by feeding the driver two reply chunks with image content. Fix: at each dropped reply part say in place that the
agent sent, for example, an image that Farhelm can't show. For other unknown updates say that the agent sent something
this version of Farhelm doesn't show, and keep the name for the log. Show a line printed before the agent's first answer
as startup output, as is done for the error stream.

Suggested bucket: `other`. The lines are rare and mostly harmless; a missing part of a reply matters more but is
unproven. Confidence: confirmed for the texts and the once-per-run limit. Not verified: that Antigravity sends images or
other non-text parts in replies.

Possible cover: R-GB1W8 specifies that unhandled updates show once as a dim notice. It gives no wording and does not
accept losing part of a reply.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
