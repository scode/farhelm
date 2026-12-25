# Backslashes that protect characters in an agent's reply are shown and copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent that Farhelm draws itself writes a file name in plain prose and protects its underscore, as correct Markdown
allows: `my\_file`. The reply shows the backslash, and copying it gives a name that does not exist. The same happens to
`2 \* 3`. Other Markdown viewers show the character alone.

## Details

`inline` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, from line 3272) handles backticks, brackets, stars
and underscores. A backslash falls through as ordinary text. Only a table cell's `\|` is handled, in `cell_spans`. The
copy takes the drawn text, so it carries the backslash too.

To verify, pass `my\_file` and `2 \* 3` through the transcript's layout in a test and read the row's text. A fix drops a
backslash before ASCII punctuation outside code spans and link destinations, and keeps the escaped character from
opening emphasis. Windows paths and regular expressions in prose need care: only a backslash before punctuation is an
escape.

Confidence: confirmed from source that the backslash is drawn. How often Antigravity writes such escapes in prose is
unknown. Suggested bucket: `other`. The text stays readable, and names meant for copying are usually in code.

Possible cover: none found. `reply-markdown-cannot-be-copied` from this review asks for the original Markdown, which is
a different thing.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
