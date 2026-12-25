# Correcting a queued prompt through Up sends it twice

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While the agent is starting you send "delete the old migration" and see that you meant "rename". You press Up, the
prompt appears in the editor, you correct it and press Enter. Now both prompts wait, and the agent carries out the wrong
one before it reads the correction. Nothing says that Up made a copy, or that Escape is the key that takes the waiting
prompt back.

## Details

`history_entries` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4841-4851`) lists prompts the host holds, and
prompts on their way, after everything else, so the first Up shows the newest waiting prompt. Enter goes through
`send_prompt` as a new prompt with a new ID, and the waiting one stays. Tests in `direct_agent/tests.rs` (about 9060 and
9782) pin this.

With a permission request open and an empty editor, Up moves the highlight between the answers instead, so the case
arises mainly while the agent starts, or when some text was typed first.

A fix could have Up take the waiting prompt back from the queue, or mark the recalled text as a copy of a prompt that is
still queued.

Confidence: confirmed from source for the behavior, and likely that people press Up for this, as they would in a shell.

Suggested bucket: `other`. It is serious when it happens, but the window is mostly the agent's start.

Possible cover: `R-F8PMQ` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` puts held prompts in the history,
and `R-ATSYP` describes Escape. Neither mentions or accepts the duplicate.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
