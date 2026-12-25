# Two long file paths printed on consecutive lines are joined, so neither can be clicked

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a command lists exactly two long paths, one per line (`git diff --name-only` or `find` in an 80-column terminal,
say), Farhelm can take the second line for the rest of the first. It then looks for a file with both names run together,
finds none, and neither path becomes a link.

## Details

Bucket: `other`. The links are missing, and nothing wrong is saved. `high` is arguable, since a two-line list of paths
is ordinary output.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The input meets every join condition in R-1TGWM and R-1ZDXK, so the code follows the rules
as written. Neither rule says that losing two complete paths is accepted.

Location: `crates/gui/farhelm-grid-model/src/paths.rs:503`

`cut_path_link` (`crates/gui/farhelm-grid-model/src/paths.rs:472-525`) joins a row that ends in a path with the row
below when the lower row's first token is wider than the upper row's free columns less `TUI_MARGIN` (508-513). Two
separate paths meet that whenever their lengths add up to more than the terminal width less 4. For example a 48-column
relative path above a 52-column one at 80 columns leaves 32 free: 32 - 4 = 28, which is less than 52, so they join. The
tail exclusions (499-507) cover punctuation, `~/` and dividers, but not a tail that is a complete path itself, relative
or starting with `/`. `path_links` (347-380) then drops both single-row paths, because the joined one overlaps them. The
host answers NotFound for the joined name, `Check::from_stat` (`crates/gui/farhelm-gui/src/terminal/files.rs:196-205`)
makes that NotActionable, and nothing falls back to the two fragments. The effect needs an isolated pair: with three or
more such rows the chain rule refuses every join and all of them link. Bulleted lists are not affected, since the tail
token is then the bullet. The test `a_tail_that_opens_a_new_home_path_is_never_a_continuation`
(`crates/gui/farhelm-grid-model/tests/paths.rs`) describes this harm for `~/` paths ('neither file clickable') and fixes
only that spelling.

Verify with a two-row model of width 80 holding two plain relative paths of about 50 columns.

Fix: when the tail's own token is already a path, also offer the two fragments, for example by falling back to them when
the host does not find the joined file.

Confidence: confirmed by source reading, not executed.

Possible cover: R-1TGWM and R-1ZDXK list the join conditions, and this input meets them, so the code follows the rules
as written. R-1ZDXK says 'A tail may still start with `/` or `.`, since a program may break a path before a slash or a
hidden name's dot'. Neither rule says that losing two complete paths is accepted, and R-0XTTT says printed paths can be
downloaded. The fix probably needs a rule change.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The opposite fault comes
from the same test. When a program that wraps its own text lists several absolute paths that each take two lines, none
of them links, although a single such path does. The last row of the first path ends in something path-like
(`ary/report.pdf`), and the next row starts with a path (`/home/...`) that could not have fit after it, so
`cut_path_link` (`crates/gui/farhelm-grid-model/src/paths.rs:472-525`) counts that pair as a possible cut too. The chain
rule in `path_links` (347-370) then refuses every join, and only the halves remain, which the host does not find.

R-1TGWM says that the exception covers one pair of rows and not chains. It has one path over three rows in mind and does
not mention separate paths. Paths starting with `~/` and bulleted lists are not affected.

A change that recognizes a finished path, for example a head that already ends in a file extension above a tail that
starts with `/`, would stop counting that pair and restore the joins. Test two paths over four rows. PR 5 of
`plans/queue/terminal-links-open-whole.md` works on the same joins and leaves this case out: "Three or more such rows
are not joined today and need nothing." Confidence: confirmed from source, not executed.
