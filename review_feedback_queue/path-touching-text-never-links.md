# A file path printed right against other text, such as --out=/tmp/x.csv or a table border, never links

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent runs a command with `--output=/tmp/report.csv`, or prints a file name inside a table whose lines touch the
text, or shows a diff with `+++ b/src/main.rs`. Hovering the path does nothing. Farhelm looks for a file named with the
option, the table line or the prefix included, finds none, and stays silent. In the same tight table a web address does
link, and the path beside it does not.

## Details

A path token ends only at whitespace, quotes and brackets (`separates`,
`crates/gui/farhelm-grid-model/src/paths.rs:133-136`, with `DELIMITERS` at 66). So `--output=/tmp/report.csv`,
`│src/main.rs│` and `b/src/main.rs` each go to the host whole, and the not-found answer is silent (R-F53V8). Printed web
addresses stop at box-drawing and block characters (`links.rs:21-27`, R-D3RVW).

Verify with `text_links("--output=/tmp/report.csv")`, which returns the whole string as one path.

Fix: end paths at box-drawing and block characters, as addresses do, and start a path after `=` when `/` or `~/`
follows. An alternative for the diff prefixes is to ask the host again without `a/` or `b/`; that part is optional. The
divider test for cut paths (`starts_with_divider`) must keep seeing the characters it looks for.

Confidence: confirmed from source.

Suggested bucket: `other`. A convenience is missing.

Possible cover: none. R-D3RVW covers web addresses only.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
