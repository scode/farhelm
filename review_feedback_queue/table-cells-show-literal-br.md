# Line breaks in table cells show as the text <br>

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You ask for a comparison table. The agent puts several points into one cell, separated by `<br>`, the only way Markdown
has to break a line inside a cell. Farhelm shows "Fast<br>No setup<br>Free tier" as one run of text that wraps wherever
the column ends. Copy table pastes the same into a spreadsheet. GitHub and most Markdown viewers show three lines.

## Details

`cell_spans` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3272`) passes a cell to `inline`
(`transcript.rs:3293`), which looks only at backticks, brackets, stars and underscores. Anything else, `<` included, is
plain text. `table.rs` says of itself that HTML isn't interpreted, in its account of where a table ends.

Verify by laying out a table with a cell that holds `x<br>y`. Fix: in a cell, outside code, read `<br>`, `<br/>` and
`<br />` as a line break, which the cell's height has to count, and copy it as a space or a semicolon so that the row
stays one line.

Suggested bucket: `other`. The content stays readable. Confidence: confirmed from source; how often the shipped agent
writes it was not measured.

Possible cover: none. R-PW8TS and R-Z6HX9 do not mention it.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
