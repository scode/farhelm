# Opening Hosts while a marked Suspend is still checking activity cancels it without a message

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user presses Suspend or Stop and suspend for marked sessions and opens the Hosts panel before Farhelm has finished
checking what is running. Nothing is suspended, and neither the session rows nor anything else says so. A failed session
list at that moment does the same.

## Details

Bucket: `other`. The check is answered by the helm itself, so the window is normally short; nothing unasked is done and
the marks are kept.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-bulk-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Both rules accept not acting on marks that Hosts hides. Neither accepts saying nothing,
and R-BTHWQ asks for an explanation on the rows. (CONTRACT/session-list.md R-PTEYX and R-Q4DVY)

Location: `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:405`

`bulk_environment` (442-527) starts one activity read per host and continues in `after_activity` (531-596) when the last
one answers. `after_activity` rechecks through `still_shown` (405-422), which clears every row when
`current.hosts_shown` is set or the Sessions listing is not Available. With no rows left, action.offered() is false and
action.explain(None) (547) loops over an empty list, so no line is written. The branch that explains a user who moved on
(566-568, 'not started. To confirm this action, try again.') comes later and is never reached.

Why wrong: R-BTHWQ (`CONTRACT/destructive-consent.md`): 'If the user moved on, explain on the rows instead of asking or
sending anything requiring consent'. R-97RYH (`CONTRACT/helm-connection.md`): an action the user started is never lost
silently. R-PTEYX accepts not acting on marks hidden by Hosts; it does not say the user is not told. Unlike a filtered
row, these rows come back as soon as Hosts closes or the listing recovers, so a line on them would be read.

Tests: `a_late_question_respects_moved_focus` (`bulk_environment_tests.rs:697`) covers moving on with Tab, which leaves
the rows shown. No test in that file opens Hosts during the check. `a_host_that_loses_its_only_target_asks_nothing`
(:1127) deliberately says nothing for a target the filter hid, on the ground that it has no row left; that reason does
not hold here.

How to verify: follow `after_activity` with `hosts_shown` true. Source reading only; not run.

Fix: when `still_shown` empties the action because Hosts is open or the listing failed, leave the not-started line on
the rows that were being checked.

**Reviewer's suggested bucket**: other. The activity read is answered by the helm itself, so the window is normally
short, nothing is done that was not asked for, and the marks are kept.

Confidence: confirmed from source for the silence; how often the window is hit in practice is not established.

Possible cover: R-PTEYX and R-Q4DVY accept the drop. The answered bulk Suspend question loses hidden targets silently
through the same function; one report made where recheck drops rows could cover both.
