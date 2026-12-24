# No test draws a resolved notice's grey, or any late Delete's notice, in the sidebar's notifications

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The spec promises that resolved notices stay greyed in the rail's notifications panel. If that broke, old problems would
look as current as open ones and no test would notice. A notice about what a deleted session left behind is not drawn by
any GUI test at all.

## Details

Bucket: `other`. A test gap; the product is right today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/rail_notices/tests.rs:237`.

`the_panel_lists_notices_newest_first_beside_the_bell` quotes 'stay greyed in the panel' (R-91YA1) and draws a resolved
notice, but asserts only the word Resolved and the missing Retry now, never the ink. R-91YA1's `enforced_by` names
`the_bell_counts_unread_unresolved_notices_and_the_panel_is_newest_first`, which tests pure functions and draws nothing.
The panel's goldens (notices-empty, notices-bell-loud, notices-alerting, notices-announcements-refused) hold no resolved
notice. A search of the GUI crate's source finds no fixture of kind `late_delete`, so `detail_entry`'s title, host name,
detail text and grey are unchecked; that entry draws no 'Resolved' word, so its grey carries the state alone. The
product code is right today (`rail_notices.rs`, .when(notice.resolved, ...) in each entry).

Verify: read the assertions and the scenes. Fix: add a resolved trash notice and a late Delete notice, unread and
resolved, to a panel golden, and assert the late Delete's words in a panel test.

Confidence: confirmed from source.
