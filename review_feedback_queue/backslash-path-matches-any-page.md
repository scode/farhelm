# Link text with a backslash path, such as `github.com\good-org`, matches any page on that site

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Link text naming one page of a site, written with a backslash, produces no warning when the link goes to a different
page of the same site. The panel shown when hovering the link still names the real destination.

## Details

Bucket: `other`. The link stays on the named host, the spelling is unusual, and the real target is always shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6KVKF (`CONTRACT/terminal-links.md`) accepts a listed set of misses. This one is not
listed.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:735`

`accept()` marks an address as more than a site name only when a cluster's base is `:`, `/`, `?`, `#` or `@`
(`scan.rs:735`). `\` is missing, although the same function ends the authority at it (`scan.rs:760-766`,
`backslash_ends_authority` is true for every scheme-less host anchor, `scan.rs:571`), i.e. treats it as the start of a
path. For the label `github.com\good-org` `host_only` is therefore true, and `compare::matches` (`compare.rs:69-70`)
compares only `host_str()`, so a target of https://github.com/evil-org matches. R-38NZE (`CONTRACT/terminal-links.md`)
limits the leniency to `a bare site name with no path`; the URL parser reads this label as having the path /good-org. A
label that also contains `/` later is compared properly.

Route: any program emitting an OSC 8 hyperlink with such a label. Verify by reading.

Fix: include `\` in the structured characters (and update the `host_only` doc in `link_claims.rs`).

Confidence: confirmed by source reading, not executed.

Possible cover: none (not listed in R-6KVKF).
