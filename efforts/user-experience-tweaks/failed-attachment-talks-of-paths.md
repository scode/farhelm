# A failed attachment talks about a path in an editor that has none

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You drop a file on an Antigravity (Farhelm) session and the upload fails. The message says that the file was "not
uploaded, and no path was inserted". In this editor files show as attachments and no path is ever inserted, so you
wonder what path you were meant to see. You are not told simply that the file isn't attached to your prompt. When the
outcome is unknown, the message ends the same way and doesn't say whether to attach the file again.

## Details

The three endings (`crates/gui/farhelm-gui/src/terminal/attachments.rs:261`, 266 and 305) were written for terminals,
where a path is typed at the cursor. `failure_line` and `interrupted_line` (1204-1230) use them for every owner, and the
chat view shares that code.

A fix is to choose the ending by owner: "not attached to your prompt" in the chat view, and for an unknown outcome
"attach it again if you need it".

Confidence: confirmed from source.

Suggested bucket: `other`, confusing words.

Possible cover: `R-PGWZB` in `CONTRACT/attachments.md` says that such a session has no terminal input to type a path
into, which supports the finding. `R-632BV` requires telling a file that wasn't published from an unknown outcome, not
these words.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
