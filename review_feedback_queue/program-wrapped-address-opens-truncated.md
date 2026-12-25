# A long web address that the program itself broke over two lines opens cut off after the first line

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent or a login command prints a long web address and wraps it to the width of its own layout. The user sees one
address over two or three lines and clicks it. Only the first line is a link, so the browser opens an address without
its end: a missing page, or a sign-in page that rejects the request. Nothing says that the address was cut. Copying it
by hand does not help either, because the copy has a line break in the middle of the address.

## Details

`GridModel::url_window` (`crates/gui/farhelm-grid-model/src/links.rs:525-572`) extends a printed address to a
neighbouring row only while `wraps_after` is true, which means that the terminal wrapped the row. A program that lays
out its own text ends the row itself, so the match stops at the row's end and becomes an ordinary link. Copying
(`selection.rs`) joins rows on the same flag and puts a line break, and any indentation, between the others.

The other kinds of link are already joined across such breaks: file paths by R-1TGWM, and a program's hyperlinks by
R-4F29C. Printed web addresses are the one kind left out. They also have no hover display (R-2VP7A, because "what is
shown is what opens"), so the end of the underline is the only clue.

To verify, build a two-row model in which an address fills the first row, with no wrap flag, and continues on the
second, and ask for the link on the first row.

Fix: join a printed address across a program's break when it reaches the last text column and the next row continues
with text that fits an address, much as R-4F29C joins hyperlinks edge to edge. Where the join is uncertain, show the
exact address before a click opens it. The join must not swallow prose: `two-long-paths-joined-as-one.md` records that
harm for file paths.

Confidence: confirmed from source for what Farhelm does with such rows. Unverified premise: how often current agents
print long addresses this way. Codex 0.179 sends hyperlinks instead, according to the test `codex_six_row_bulleted_url`.

Suggested bucket: `high`. The click silently opens the wrong address, in a layout that full-screen agents commonly
produce. If agents turn out to use hyperlinks for long addresses, `other` fits.

Possible cover: none that accepts it. `long-wrapped-address-opens-cut-short.md` is about very long addresses that the
terminal wrapped. The TODO.md entry "Handle links split across lines inside box-drawn table cells" (Near term) is about
table cells and mentions printed addresses only as a separate decision.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
