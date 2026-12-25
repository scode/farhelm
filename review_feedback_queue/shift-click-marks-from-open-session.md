# Shift+click marks from the open session and drops earlier marks

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Session 2 is open. The user wants rows 10 to 15, so they Cmd+click row 10 and Shift+click row 15, as in a file manager
or a mail list. Rows 2 to 15 are now marked, eight more than they chose.

Here Shift+click always starts from the session that is open in the main pane, and it throws earlier marks away. Nothing
in the list shows that. If a filter hides the open session, the same two clicks mark row 15 alone. A user who doesn't
check the count then stops or deletes sessions they never chose.

## Details

`row_clicked` (`crates/gui/farhelm-gui/src/session_list/marking.rs:793-800`) always passes the open session as the start
of the range. `Marks::mark` (lines 141-172) replaces the stored marks with the range, and falls back to the clicked row
alone when the open session isn't displayed. Two tests pin this:
`a_range_follows_the_order_shown_and_replaces_every_earlier_mark` and
`a_hidden_or_missing_anchor_marks_only_the_clicked_row` (`crates/gui/farhelm-gui/src/session_list/marking_tests.rs:110`
and `129`). Shift+drag from row 10 to row 15 gives the expected result.

How to verify: open one session, Cmd+click a second and Shift+click a third in a test, and list the marks.

Fix: start the range at the last row marked by Cmd+click or Ctrl+click when there is one, and otherwise at the open
session. If the present rule stays, keep earlier marks and add the range to them.

Possible cover: R-M35J3 (`CONTRACT/session-list.md`) specifies that each range starts at the open session and replaces
earlier marks, and the documentation (`website/src/content/docs/docs/using/session-list.mdx`, lines 101-104) describes
it. Neither gives a reason, so triage should ask whether it was chosen deliberately.

Suggested bucket: other. The marks and the count are visible before any action. It gets worse together with the bulk
Delete of ended sessions, which asks nothing and is reported separately by this review. Confidence: confirmed from
source and tests.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
