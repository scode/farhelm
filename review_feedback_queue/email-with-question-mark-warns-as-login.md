# An email address followed by a question mark in link text is reported as login details

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Harmless link text that asks about an email address, such as `Ask alice@example.com?`, makes the hover say the address
puts login details before the real site. Warnings on honest links teach people to ignore the real ones.

## Details

Bucket: `other`. A false alarm that makes the real warning easier to ignore. The link and the shown target are right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f10`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:267`

`suppressed()` (`scan.rs:234-279`) keeps emails out of recognition, except when the next character is `/`, `?` or `#`,
which it takes as proof that the `@` separates userinfo from a host (`scan.rs:267`). It does not look at what follows
the `?`, so sentence punctuation at the end of a token counts. The `@` anchor then accepts the address because
example.com qualifies on its own (`at_sign`, `scan.rs:499-525`), with everything before the `@` as userinfo. `accept()`
trims the `?` as decoration (`scan.rs:807-815`), but the trimmed form still holds the `@`, and `compare::matches` never
matches a form with userinfo (`compare.rs:62-65`). The result is Credentials against every destination. The same test on
handles (`scan.rs:253-256`) lets `(@nytimes.com?` through, where the bracket becomes the userinfo. The port case next to
it does look one character further, so the shape of the fix exists.

Rules: R-FGVP1 (`CONTRACT/terminal-links.md`) says email addresses and handles do not count as addresses, and R-38NZE
treats trailing sentence punctuation as decoration. The email cases in `link_claims/tests.rs` have no trailing `?`.

Route: any OSC 8 hyperlink with such text; endings that need a path (`.app`, `.md`) are not affected. Verify by reading.

Fix: treat `?` or `#` as evidence of userinfo only when a character that is not decoration follows it in the token.

Confidence: confirmed by source reading, not executed.
