# A web address in raw Markdown bold opens with a stray asterisk, or isn't a link at all

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a terminal shows Markdown source with a bold web address, clicking the address opens it with an extra asterisk,
which is usually a page that does not exist. For a bold address with no path the extra asterisk lands in the site name,
so the site is not found, and a bold http://localhost:5173 is not a link at all.

## Details

Bucket: `other`. The click fails visibly and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-2/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-38NZE treats Markdown emphasis as decoration, but only for hyperlink labels.

Location: `crates/gui/farhelm-grid-model/src/links.rs:23`

In URLS (`crates/gui/farhelm-grid-model/src/links.rs:21-26`) the class for the middle of an address excludes `*`, but
the class for its last character does not. In `**https://example.test/a**` the greedy middle runs through `a` and the
last class then takes the first closing `*`, so the match is `https://example.test/a*`. `host_prefixed` (161-186)
compares only up to the host and port, so it passes, and the click opens that text (`link_released`,
`crates/gui/farhelm-gui/src/terminal/attached.rs:2950`). For `**https://example.test**` the match is
`https://example.test*`; the URL parser's host deny list does not contain `*` (idna 1.1.0, `src/uts46.rs:351`), so the
host becomes `example.test*` and the link is offered. For `**http://localhost:5173**` the port `5173*` does not parse,
so `host_prefixed` refuses it. The route is any program that prints Markdown unrendered: cat of a README, git diff,
grep. An agent transcript renders bold away first, so it is affected only where Markdown is shown literally. The app
treats the same mark as decoration when it judges a hyperlink's label: R-38NZE says 'Markdown emphasis after an address'
is decoration, and `link_claims/tests.rs:741` pins `https://x.test/a*` as equal to the address without it. A search of
the .rs files under the crate's tests and src, and the GUI's terminal and `direct_agent` directories, found no test of a
printed address followed by `*`.

Verify with `text_links` on the three examples.

Fix: exclude `*` from the last-character class.

Confidence: confirmed by source reading, not executed.

Possible cover: the pattern is inherited from the xterm.js addon. R-38NZE covers hyperlink labels only, and nothing
found accepts this for printed addresses.
