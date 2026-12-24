# A site name alone on one row of a two-row link is joined to the next row's words and stops warning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a program's hyperlink spans two lines, the first showing only a site name and the second ordinary words, Farhelm
does not warn even though the link goes to a different site. The panel shown when hovering the link still names the real
destination.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6P3VV prescribes the join that causes this, and R-6KVKF accepts only a split 'into
pieces none of which looks like one'. Here one piece is a whole address, so neither covers it.

Location: `crates/gui/farhelm-grid-model/src/link_disclosure.rs:633`

`separates()` (`link_disclosure.rs:633-652`) looks only at the segment after a hard seam. With rows `paypal.com` and
`Login here`, the second segment has no address, so the seam joins (`link_disclosure.rs:566-568`). `link_claims::layout`
(`link_claims.rs:182-197`) concatenates to `paypal.comLogin here`; the last label is `comLogin`, no ending qualifies
(`scan.rs:613-652`), so the label mentions no address and `judge()` finds nothing. `judge_complete` tries a second
reading only after a mismatch (`link_disclosure.rs:596-606`), so the reading that separates the rows is never tried. On
one row, with a space, the same words warn. A scheme URL on the first row still warns.

Route, confirmed from source: a program opens OSC 8 without an id, prints `paypal.com`, CR LF, `Login here`, and closes
it. The generated id is made once when the link is built (`vendor/alacritty_terminal/src/term/cell.rs:283-296`) and held
in the cursor template (`term/mod.rs:2367-2391`). linefeed only moves the cursor (`mod.rs:1906-1916`), so both rows'
cells carry the same link, and `grid_output.rs:197-200` exports its id and URI. Equal keys make one label in
`resolve_osc`. The seam is hard unless the first row reached the last column.

Rules: R-4880G says an address in link text counts anywhere in it. R-6P3VV prescribes this join, so the two conflict
here. R-6KVKF accepts only an address split `into pieces none of which looks like one`; here one piece is a whole
address.

Tests: `labels_over_several_rows_join_and_separate_at_their_seams` (`tests/links.rs:1311-1426`) has no row pair with a
bare host first and words after it, so nothing fails either way.

Fix: also separate a hard seam when the segment before it ends in an address that qualifies on its own and joining would
lose it, keeping the joined second reading for a genuinely broken host. The rule text needs the same amendment.

Confidence: confirmed by source reading, not executed.

Possible cover: R-6P3VV (prescribes the join), R-6KVKF (does not list this).
