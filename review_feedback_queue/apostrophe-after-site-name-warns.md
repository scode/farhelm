# A site name glued to an apostrophe, bracket or dash warns even when the link goes to that site

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Link text such as `GitHub.com's issue tracker` or `GitHub.com(docs)` warns that the text names a different address,
although the link goes to github.com. Warnings on honest links teach people to ignore the real ones.

## Details

Bucket: `other`. A false alarm that makes the real warning easier to ignore. The link and the shown target are right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f12`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:786`

An address runs to the end of its token unless a terminator or unbalanced closer comes first (`scan.rs:757-795`).
Characters that no real host contains do not end the authority. The ASCII apostrophe, an opening `(` or `[`, `&`, an em
dash and an arrow are only trimmed when last, or not at all. So the host of `GitHub.com's` is `github.com's`, that of
`GitHub.com(docs)` is `github.com(docs)`, and an em dash or arrow followed by a word joins the same way. Each fails to
parse or is another host, `compare::matches` fails (`compare.rs:62-74`), and the hover reports a mismatch. A typographic
apostrophe (U+2019) is a non-ASCII closing quote and ends the address, so that sentence is quiet. R-4880G
(`CONTRACT/terminal-links.md`) says an address counts in prose and `glued to punctuation`. No test in
`link_claims/tests.rs` has such a character between a bare site name and a word.

Route: any OSC 8 hyperlink with such text. Verify by reading.

Fix: for an address without a scheme, end the authority at the first character that a host, port or userinfo before an
`@` cannot contain, while still looking ahead for that `@` so credentials keep warning.

Confidence: confirmed by source reading, not executed.
