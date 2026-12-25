# Copy table leaves out link addresses without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You ask for a table of pull requests with links, click Copy table and paste it into a spreadsheet or an issue. "PR 123"
arrives without its address. The button's help says it copies every row, and nothing mentions that addresses are left
out. To get them you have to open each row by clicking its link, one at a time, and copy again.

## Details

`copy_table` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8013-8033`) joins the text the rows show. A link's
address is part of that only while its row is open (`markdown_line`, `view.rs:6637-6687`). The button's help is "Copy
every row, with tabs between the columns". `copy_table_copies_what_every_cell_shows` (`tests/tables.rs`) pins the
missing address, on the ground that nothing the user couldn't see may be copied.

Fix: write the address after a link's name in the copy, escaped as when the row is open, or say in the help that
addresses are left out.

Suggested bucket: `other`. The addresses can be reached, one row at a time. Confidence: confirmed from source.

Possible cover: R-Z6HX9 says "Neither includes a destination hidden behind a closed label", without a reason.
`efforts/direct-agent-experience.md` (around line 415) lists a separate Copy Markdown action that includes destinations
as a later improvement, which would answer this one and `reply-markdown-cannot-be-copied` from the same review.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
