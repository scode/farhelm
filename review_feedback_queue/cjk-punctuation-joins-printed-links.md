# Chinese or Japanese punctuation after a printed address or file path becomes part of the link

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a Chinese or Japanese reply, an address or file name is normally followed directly by a full-width comma or full
stop, with no space. Farhelm takes that mark, and any text after it up to the next space, as part of the address or
path. The web link then opens a page that does not exist, and the file never becomes clickable.

## Details

Bucket: `high`. For users who work in Chinese or Japanese this breaks links in ordinary replies, a moderate and common
problem. Uncertain: nothing is lost and other users never see it, so `other` is arguable; the reviewer suggested
`other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-N67K8 excludes trailing punctuation from paths without limiting it to ASCII. R-S42ZX
folds such marks only when it judges a hyperlink's label.

Location: `crates/gui/farhelm-grid-model/src/links.rs:21`

Neither class of URLS (`crates/gui/farhelm-grid-model/src/links.rs:21-26`) excludes ideographic or full-width
punctuation such as U+3001, U+3002, U+FF0C, U+FF09 or U+300D, so `https://example.test/x` followed by U+FF0C and more
text matches through that text. `host_prefixed` (161-186) compares only the host, so the match is kept, and the parser
percent-encodes the extra characters into the path that is opened. When the mark directly follows the host or port,
parsing or `host_prefixed` refuses the match, and there is no link at all. For paths, `SENTENCE_END` and DELIMITERS
(`crates/gui/farhelm-grid-model/src/paths.rs:66-68`) are ASCII only, so `src/main.rs` followed by U+3002 is offered as a
path with that mark in it (`path_tokens`, 143-172); the host does not find it, and `Check::from_stat`
(`crates/gui/farhelm-gui/src/terminal/files.rs:196-205`) leaves it inactive. Terminal rows and transcripts share both
recognizers through `text_links` (`paths.rs:196`). No test in `tests/links.rs` or `tests/paths.rs` places such a mark
after an address or path.

Verify with `text_links` on such a line.

Fix: end a match at these marks. They are legal in file names and appear unescaped in some addresses, so a narrower
choice is to end only at the full stop, comma, enumeration comma and closing brackets.

Confidence: confirmed by source reading, not executed.

Possible cover: R-N67K8 says 'trailing punctuation' is excluded from paths without limiting it to ASCII, so the path
half contradicts it on a plain reading. R-S42ZX folds look-alike punctuation, but only for judging a hyperlink's label.
Nothing accepts the behavior for printed addresses.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. Typographic punctuation
in English and other European text has the same effect. An address printed inside curly quotes (U+201C and U+201D, or
U+2018 and U+2019) opens with the closing quote attached, and one followed directly by the ellipsis character (U+2026)
takes that along. Printed file paths in the same positions silently stop being links. The cause is the same: the `URLS`
pattern (`crates/gui/farhelm-grid-model/src/links.rs:21-27`) and the path sets `DELIMITERS` and `SENTENCE_END`
(`paths.rs:66-68`) know only the ASCII marks.

The decided fix lists ideographic and full-width stops, commas and closing brackets. PR 1 of
`plans/queue/terminal-links-open-whole.md` builds that list without curly quotes or the ellipsis.
`full-width-opening-bracket-breaks-path-link.md` mentions the opening curly quotes in passing, for file paths only. So
add typographic quotes and a trailing ellipsis to the same sets and tests. The scanner that judges hyperlink text
(`link_claims/scan.rs`) already ends an address at non-ASCII quotes and brackets and may be reusable. An apostrophe
written as U+2019 inside a file name is legal, so end a path there only at the end of the token. Confidence: confirmed
from source, not executed.
