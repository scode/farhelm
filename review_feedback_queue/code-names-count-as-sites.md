# Code names such as `user.id` in link text count as web sites and make honest links warn

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A hyperlink labelled with a code name such as `user.id` or `event.to`, pointing at its source or documentation page,
warns that the text mentions a different address. Warnings on honest links teach people to ignore the real ones.

## Details

Bucket: `other`. A false alarm that makes the real warning easier to ignore. The link and the shown target are right.
How often real programs use such labels was not established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f13`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-4880G counts 'most two-letter country endings' and says 'The full list of common endings
is the code's', so the choice of endings is the code's to make. R-FGVP1 still says that file names and dotted code names
do not count.

Location: `crates/gui/farhelm-grid-model/src/link_claims/endings.rs:40`

Every two-letter ending in the IANA snapshot counts with nothing after it unless EXCLUDED lists it (`endings.rs:36-63`;
qualify, `scan.rs:613-652`). EXCLUDED exists for file extensions and short words (its comment gives `in`, `do`, `so`,
`am`), but it leaves out others of the same kind that are in `tlds.txt`: `id` (line 563), `is` (593), `it` (597), `to`
(1148), `at` (76), `by` (180), `be` (117), `as` (72), `us` (1188), `no` (825), `my` (791), and the extensions `br` (164,
Brotli files), `cf` (218), `tk` (1142) and `tt` (1169). So `user.id`, `session.id` and `expect.to` are hosts, and so is
prose missing a space (`Done.It works`). Each is compared with the destination and reported as a mismatch.

Rules: R-FGVP1 (`CONTRACT/terminal-links.md`) says file names and dotted code names do not count. R-4880G says
`most two-letter country endings` do and leaves the list to the code, so this is a judgment about the list, not a broken
algorithm; some of these endings also have well-known sites. `System.IO` and `ASP.NET` are the same conflict on `.io`
and `.net`, which R-4880G names or implies as common, so they are not claimed here. The tests' quiet names (`README.md`,
java.io.File, logger.info, Farhelm.app) avoid these endings.

Route: any program that hyperlinks identifiers or file names. Verify by reading.

Fix: extend EXCLUDED with the endings that are common identifiers, words or extensions, `id` first; a path or scheme
still makes them count.

Confidence: confirmed by source reading, not executed; how often real programs use such labels was not established.

Possible cover: R-4880G's last sentence (`The full list of common endings is the code's`).
