# Curly quotes or an ellipsis after a printed address or file path become part of the link

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An address printed inside typographic (curly) quotes opens with the closing quote attached, and one followed directly by
the ellipsis character takes that along, so the web link opens a page that does not exist. A file path in the same
positions silently stops being a link.

## Details

Bucket: `high` when recorded together with the ideographic and full-width marks. Those are settled: `CJK_MARKS`
(`crates/gui/farhelm-grid-model/src/links.rs`) ends addresses and paths at the ideographic and full-width stops, commas
and closing brackets (R-N67K8). This file keeps the remainder, which was added to the finding after its fix was decided
and so has no outcome of its own.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. The marks are U+201C, U+201D,
U+2018, U+2019 and U+2026, common in English and other European text. The `URLS` pattern
(`crates/gui/farhelm-grid-model/src/links.rs`) and the path sets `DELIMITERS` and `SENTENCE_END`
(`crates/gui/farhelm-grid-model/src/paths.rs`) don't know them.

`full-width-opening-bracket-breaks-path-link.md` mentions the opening curly quotes in passing, for file paths only.

Fix: add typographic quotes and a trailing ellipsis to the same sets and tests. The scanner that judges hyperlink text
(`crates/gui/farhelm-grid-model/src/link_claims/scan.rs`) already ends an address at non-ASCII quotes and brackets and
may be reusable. An apostrophe written as U+2019 inside a file name is legal, so end a path there only at the end of the
token.

Confidence: confirmed from source, not executed.
