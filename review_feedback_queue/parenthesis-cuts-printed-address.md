# A printed web address containing a parenthesis is linked only up to it, so a click opens another page

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Clicking a web address such as https://en.wikipedia.org/wiki/Rust_(programming_language) in a terminal or an agent's
reply opens https://en.wikipedia.org/wiki/Rust_ instead. The link stops at the first parenthesis (or `!`, `*`, `'`), and
the browser gets the shortened address.

## Details

Bucket: `other`. The wrong page is on the same site and the user sees it at once. `high` is arguable, because such
addresses are not rare.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The pattern comes from the xterm.js web links addon, which explains it. No rule accepts
shortened addresses; R-2VP7A rests on 'what is shown is what opens'.

Location: `crates/gui/farhelm-grid-model/src/links.rs:21`

The middle class of URLS (`crates/gui/farhelm-grid-model/src/links.rs:21-26`) excludes ! * ( ) and the single quote as
well as whitespace, double quotes and brackets that really cannot appear in a URL. All five are legal unescaped in a URL
path or query. At a parenthesis, `!` or quote the match ends before the character, provided the one before it is allowed
last (`_` is), and otherwise a little earlier. At a `*` it ends with the `*` itself, because the last class admits it,
so `/a*b` opens `/a*`. The shortened text still passes `host_prefixed` (161-186), since only the host and port are
compared. `row_links` uses the pattern at 442 for terminal rows and `text_web_ranges` at 148 for transcripts, so both
surfaces are affected; the terminal click ends at `cx.open_url(&target)`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:2950`). The only hint is that the underline stops early, and R-2VP7A
gives printed addresses no hover. The app avoids the same harm elsewhere: `beside_pipe`
(`crates/gui/farhelm-gui/src/direct_agent/links.rs:289-296`) refuses a link when a pipe in a table cell leaves 'only a
piece' of the address. Existing tests cover only a closing parenthesis or quote after a complete address
(`tests/links.rs:987`, `https://example.test/x)`), which must keep working.

Verify by asking `row_links` about a row holding the Wikipedia address.

Fix: allow these characters inside the address and trim an unbalanced closing parenthesis or a trailing quote, `!` or
`*` from the end.

Confidence: confirmed by source reading, not executed.

Possible cover: none found. The pattern comes from the xterm.js web links addon (the file header and the test's doc
comment say its boundaries are preserved), which explains it, but no rule in `terminal-links.md` or the crate's
`CONTRACT.md` accepts shortened addresses.
