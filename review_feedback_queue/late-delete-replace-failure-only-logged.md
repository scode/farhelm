# A Delete or Replace that fails after 20 seconds never tells the user

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user deletes or replaces a session and the host takes longer than 20 seconds. The app says the operation is still
running and the session list will show its result. If the host then refuses or fails, nothing tells the user. The row
stays, still marked with the message that Delete is running, or both sessions stay with no explanation.

## Details

Bucket: `high`. Borderline `high`/`other`, elevated from the reviewer's `other`. A failed Delete or Replace leaves a
line that goes on saying it is still running, and a Replace that left both sessions running is never explained. Nothing
is lost, the list shows which sessions exist, and a second Delete shows the reason.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-sessions-2/l9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No rule accepts a log-only late failure for an ordinary Delete or Replace. R-JEEEJ says
only that the work continues. R-3575J and R-SQRNA accept it for whole-environment Delete and for Suspend and Resume.
R-CP3RF and R-068V0 cover only the checkout or cleanup notice of a removal that succeeded. The doc comment on
`HOST_REPLY_BOUND` states the behavior ('reaches only the log'), but it is a comment, not a rule.

Location: `crates/farhelm-helm/src/sessions.rs:4059`

`await_host_reply` answers 504 at `HOST_REPLY_BOUND` and spawns `log_late_failure`
(`crates/farhelm-helm/src/sessions.rs:4052-4075`, 4081-4102), which only writes a warning. `delete_session`'s late
channel carries a notice only on Ok (4287-4295); `replace_session`'s likewise (5450-5455), so `finish_replacement`'s
partial-failure message naming both sessions (5380-5398) is lost past the bound. The user-facing text promises 'The
session list will show its result' (4279-4282, 3998-4002). A healthy host can pass 20 s: the supervisor serializes every
teardown on the host under one directory admission lock (`crates/farhelm-supervisor/src/service/handlers.rs:1392-1395`),
each with kill grace periods (`service/sweep.rs:102`, `hosts/process.rs:46-49`), so later items of a marked Delete queue
behind earlier ones, and their guards are judged only at their turn. Contradicts R-1N89H ('The failure is reported
visibly'), R-5ZTSZ ('After a failed Delete, the cleanup failure stays visible'), R-5ET5A and R-WBB7X (Replace's reply
names both sessions) and R-0GZCQ. Rules accept a log-only late failure for environment and host lifecycle work (R-3575J,
R-SQRNA) but none does for ordinary Delete or Replace; R-CP3RF covers only the checkout notice of a removal that
succeeded. The `HOST_REPLY_BOUND` comment (3921-3926) states the behavior but is not a rule. Create, Restart, Rename and
Stop share the path and lose late failures too.

Verify: read the paths above; in `sessions_tests.rs` `a_late_delete_keeps_its_checkout_notice_in_the_feed` covers only
success.

Fix: record a late Delete or Replace failure in the notices bell the way `retain_late_checkout_notice` does for a
success notice.

What the app shows (read, not run): the request settles as a refusal at the 504
(`crates/gui/farhelm-gui/src/operations.rs:651`, 'A host timeout is a refusal too (504)'). The spinner and 'Stopping
agent...' label on the row, header and terminal scrim go (`session_list/delete.rs` `in_flight`), and every command of
the session is available again. The helm's words stay in the danger ink under the row, in its menu and below the open
session's header (`session_list/outcome.rs` `row_line`, `menu_line`, `pane_line`); Replace's carry the prefix 'Replace:
'. Only the session's next operation, a UI session reset or the row's disappearance clears them (`outcome.rs` module
docs, 'One line per session'). An ordinary Delete or Replace has no special 504 handling; only the environment routes
treat 504 as routine (`session_list/environment.rs:113`). After a late failure the red line therefore goes on saying the
Delete is still running until the user acts on that session again, which is untrue. After a late Replace whose source
delete failed, the replacement appears as an ordinary new row, is not selected, and the source keeps the 'still being
carried out' line. GUI tests `a_refusal_shows_on_the_row_until_the_next_delete_starts` and
`a_refused_delete_shows_the_notices_it_held`, which R-5ZTSZ cites, cover only refusals that arrive in time.

Confidence: confirmed from source; not executed.

Possible cover: R-JEEEJ says only that the work continues. The `HOST_REPLY_BOUND` comment says "A reply the work
produces after the bound (a Replace's partial-failure words, a Stop's notice about tabs it could not close) reaches only
the log; the pushed session list still shows what happened to the sessions." It is a comment, not a rule.
