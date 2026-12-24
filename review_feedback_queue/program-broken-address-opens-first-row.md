# A web address that a program breaks across rows opens only the part on its first row

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Full-screen programs often break long lines themselves. When one breaks a long web address, Farhelm underlines and opens
only the part on the first row, as if it were the whole address. The rest, on the next row, is not a link.

## Details

Bucket: `other`. The wrong page opens, but the short underline is visible and nothing is lost. That a supported agent
prints a long address this way without a hyperlink is likely, not shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-2/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Related: the `TODO.md` entry 'Handle links split across lines inside box-drawn table
cells' (Near term, not Planned) covers table cells only, and leaves open whether 'plain printed (non-OSC 8) URLs wrapped
across box-drawn table cells also warrant multi-row reconstruction'. R-6KVKF's program-chosen line breaks are about
hyperlink labels.

Location: `crates/gui/farhelm-grid-model/src/links.rs:525`

`url_window` (`crates/gui/farhelm-grid-model/src/links.rs:525-572`) adds a neighbouring row only when `wraps_after` says
the terminal soft-wrapped it. With a program-made break it returns the one row, and `row_links` (440-498) offers the
match that runs to that row's end as a complete `LinkKind::Text`. Nothing records that the match reached the row's last
text column with an unbroken token below it. `link_released`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:2874-2950`) opens that text, and a printed address has no destination
hover (R-2VP7A), so the underline is the only cue. Both other link kinds handle this break: R-4F29C continues a program
hyperlink across it ('whether the terminal wrapped it or the program moved the cursor itself'), and R-1TGWM joins a
printed path cut by 'a program's line break'. No test in `tests/links.rs` covers a printed address in that shape.

Verify by asking `row_links` about two rows without the wrap flag that hold one address.

Fix: when a match touches the row's last text column, or the margin R-1TGWM allows, and the next row starts with an
unbroken token, either join the pair under rules like R-1TGWM's or do not offer the link; refusing is the safer choice,
since joining could add unrelated text.

Confidence: likely. The recognizer's behavior is confirmed by source reading, not executed. The unverified premise is
that a supported agent prints a long address this way with no hyperlink on it; the recorded agent screens hold no long
address, and R-1TGWM shows only that such programs do it to paths.

Possible cover: none found. R-6KVKF accepts that 'a program that chooses its own line breaks' can defeat the hyperlink
warning, which is about hyperlink labels. R-2VP7A's 'what is shown is what opens' holds only for the underlined part.
