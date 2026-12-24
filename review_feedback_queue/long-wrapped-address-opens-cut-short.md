# A printed web address over about 2,100 characters opens cut short, or as an address inside it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a program prints a very long web address (a signed download or sign-in link, say) that wraps over many rows,
clicking it can open a shortened address that is not the one printed. Clicking different rows of the same address can
open different pages.

## Details

Bucket: `other`. The route is ordinary output plus a click, but the address must be over about 2,100 characters and the
underline shows the shortened extent.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-1A6GH's summary says that a line past its bound is not linkified; the grid's web
addresses don't apply it. A code comment calls the 2,048 window 'pinned', but no rule accepts opening a shortened
address.

Location: `crates/gui/farhelm-grid-model/src/links.rs:525`

`GridModel::url_window` (`crates/gui/farhelm-grid-model/src/links.rs:525-572`) stops adding wrapped rows once 2048
UTF-16 units were read in either direction. `row_links` (`links.rs:440-442`) then runs the URL pattern on that clipped
text and offers the match as `LinkKind::Text` (`links.rs:490-498`) without checking whether the match touches a clipped
edge whose row still wraps. From the first row of a 3000-character address the window ends mid-address, so the link's
uri is a prefix. From a row more than 2048 units past the start, the window begins mid-address: nothing links, or, if
the visible remainder holds a nested https:// (a redirect or next parameter), that inner address is offered. The click
path adds no check: `crates/gui/farhelm-gui/src/terminal/attached.rs`, `link_released`, re-finds the link at the release
position, compares it with the pressed one (the same clipped result), and calls `cx.open_url(&target)`. A printed
address gets no destination display unless it is a remote loopback one (`disclosed_link` in the same file); the only cue
is that the underline stops early. R-2VP7A justifies having no disclosure because 'what is shown is what opens'.
R-1A6GH's summary says a logical line over 8192 units or 128 rows is not linkified, and `paths.rs` refuses over-long
lines 'rather than a truncated token'; `text_links` applies that to web addresses too, but the grid's web addresses
apply neither. Verify by reading; a model test with one address wrapped over 3000 characters, queried from its first,
middle and last rows, would show three different answers. A grep of `tests/links.rs`, `tests/paths.rs` and
`tests/model.rs` for 2048 found no test of the bound.

Fix: refuse a match that reaches a window edge that was clipped by the budget, or read the whole logical line under the
R-1A6GH bound.

Confidence: confirmed by source reading, not executed.

Possible cover: the `row_links` doc comment calls it 'the pinned 2048-character neighboring window' (inherited from the
old client); no rule in `CONTRACT/terminal-links.md` or the grid-model CONTRACT and INTERNALS accepts opening a
shortened address.
