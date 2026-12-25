# A multi-line command shows only its first line, also in the record of its approval

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent runs `make` and then `rm -rf build` as one command. The folded row says `run make`. You scan the rows to
review what was run and believe that is all of it. The line your approval left, `asked: make`, is cut the same way, and
it can't be opened at all. The record of what you allowed is incomplete, and nothing says so.

## Details

The row's header is the first line of the command (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2331-2335`).
The rest goes only into the open drawer, and the row's count covers output lines alone. The line that records an
answered request also takes the first line of the title (2366-2380) and has no drawer. Neither adds an ellipsis, unlike
a line cut at the pane's edge. The test `a_multi_line_title_heads_its_drawer_and_leads_its_body` (`transcript.rs:6146`)
pins the bare first line.

Fix: end a shortened first line with an ellipsis or a count such as `+1 line`, in both rows, and let the approval's
record be opened.

Suggested bucket: `high`, since agents often send several lines as one command and the conversation is where the user
checks what ran and what was allowed. `other` can be argued: the approval itself shows the whole command, and the tool's
row can be opened. Confidence: confirmed from source and the test.

Possible cover: R-F20D9 says an open drawer leads with the remaining lines of the title. It does not address the folded
row or the record of an approval.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
