# A site name followed by a colon or question mark warns even when the link goes to that site

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Honest link text such as `Repos on github.com:` or `Open github.com?` warns that the text names another address,
although the link goes to a page on github.com. Warnings on honest links teach people to ignore the real ones.

## Details

Bucket: `other`. A false alarm that makes the real warning easier to ignore. The link and the shown target are right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f11`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The `?` half is deliberate in a code comment (`link_claims.rs`, `Address::host_only`) and
pinned by tests. No rule states that exception, and the colon is not mentioned.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:735`

A bare site name matches any page on its host only when `host_only` is true, and `accept()` clears it when the raw form
has a `:` or `?` anywhere (`scan.rs:735`, 850), including the trailing punctuation the trimmed form drops.
`compare::matches` uses that one flag for both forms (`compare.rs:69-73`). The trimmed `github.com` is therefore
compared as a whole URL, https://github.com/ against https://github.com/o/r, and differs. With a trailing comma or full
stop the same label is quiet.

Rules: R-38NZE (`CONTRACT/terminal-links.md`) says trailing sentence punctuation after an address is decoration and a
bare site name with no path matches any target on that host. The `?` half is deliberate in code: the `host_only` comment
says it is `Judged on the raw form on purpose` (`link_claims.rs`, `Address::host_only`), and `tests.rs` pins
`github.com?` as a mismatch (`example_labels_get_these_verdicts`, and `documented_examples_beside_the_tables_hold` for
the flag). No rule states that exception. The trailing `:` is not mentioned in the comment's example and no test covers
it; `github.com:443` is pinned and is a different case, since a port follows.

Route: any OSC 8 hyperlink with such text. Verify by reading.

Fix: decide `host_only` per form, so the trimmed form is a bare site name when only decoration was removed; change the
two `github.com?` expectations, or add the exception to R-38NZE and fix only the colon.

Confidence: confirmed by source reading, not executed.

Possible cover: the code comment and tests for `?`; no rule text.
