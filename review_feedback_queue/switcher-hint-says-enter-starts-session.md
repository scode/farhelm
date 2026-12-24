# The quick switcher's hint says Enter on a new name 'starts a session', but it only opens the New form

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The empty quick switcher tells the user that typing a new name and pressing Enter starts a session with that name.
Nothing starts: the New form opens with the name filled in and waits for Launch. Screen reader users get the correct
sentence.

## Details

Bucket: `other`. Wrong wording only; the form that opens shows that nothing has started.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-3/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-ZRXNE requires naming examples in the empty field but does not give these words.

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1323`

`header_hints` draws 'fix login bug', Enter, 'on no match starts a session with that name'
(`quick_switcher.rs:1319-1324`). Enter with no match picks the New row, and `pick_new` (:841-854) only calls
`super::open_new` with the name. R-C13SA (`CONTRACT/desktop-chrome-and-ui.md`): 'Neither a name pick nor a template pick
in the quick switcher launches a session; Launch remains the user's action.' The same card contradicts the hint twice:
the strip's accessible label says 'press Enter on a new name to open the session launcher', and the New row's hover help
says '(won't start yet)' (`NEW_ROW_HELP`). Screen-reader users get the correct sentence, sighted users the wrong one.

Verify by reading the two strings in `header_hints`. `tests.rs::each_hint_strip_reads_as_one_sentence` checks only the
accessible label, and `the_quick_launch_row_follows_the_matches_and_names_the_mark` checks 'fix login bug' but not the
words after it.

Fix: say it opens New with that name.

Reviewer's suggested bucket: other. Wrong wording only; the form that opens shows that nothing has started.

Confidence: confirmed by source; not executed.

Possible cover: none. R-ZRXNE requires naming examples in the empty field but does not give these words.
