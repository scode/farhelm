# A Stop that takes over 20 seconds drops the message about tabs it could not close

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If stopping a session takes longer than 20 seconds and one of its terminal tabs cannot be closed, Farhelm never says so.
The user was told only that the session list will show the result, and the helm's log has no trace of the failed tab
either.

## Details

Bucket: `other`. Needs a slow host and a failed tab close. The tabs keep running and stay visible, and another Stop can
close them; the explanation is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-sessions-4/f3`, `helm-sessions-3/l3`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: No rule accepts losing the notice. R-PHXYW says 'the reply names the failed tabs and the
client shows that notice'. R-CP3RF and R-068V0 keep late notices of Delete and Replace only. R-JEEEJ bounds the reply
and does not mention late notices. The `HOST_REPLY_BOUND` comment says a Stop's notice 'reaches only the log', which is
itself untrue. The rare-glitch filter was not used: a Stop over 20 seconds on a slow host is not a narrow window or an
interruption at a specific point.

Location: `crates/farhelm-helm/src/sessions.rs:4086`

`stop_session` (`sessions.rs:3246-3292`) answers a partial Stop with 200 and a SessionStopOutcome carrying the notice,
through `within_host_reply_bound`. After the bound, `await_host_reply` (4041-4067) hands the task to `log_late_failure`
(4078-4100), which returns at once on a success status (4089-4091), so the notice in that success body is dropped.
Unlike Delete and Replace (`retain_late_checkout_notice`), Stop has no late-notice path. The `HOST_REPLY_BOUND` comment
(about 3905) says the opposite: 'a Stop's notice about tabs it could not close) reaches only the log'. R-PHXYW
(`CONTRACT/sessions-lifecycle.md`) says the reply names the failed tabs and the client shows that notice. Reach: a plain
Stop from the app on a host slower than 20 s, with a tab that fails to close. A tab still open should remain listed on
the session, which the review did not trace; the reason is what is lost.

Verify by reading the three functions.

Fix: log the notice of a late success, or record it as late Delete notices are.

The supervisor builds the notice in `close_tabs_for_stop` (`crates/farhelm-supervisor/src/service/core.rs:15027`), which
closes tabs one after another and adds no log line of its own there, so a tab that is slow to fail makes a late reply
more likely.

Sibling paths handle this case: Delete keeps a late notice through `retain_late_checkout_notice` (R-CP3RF), and grouped
Stop and suspend logs each notice because it "may arrive too late for the caller"
(`crates/farhelm-helm/src/sessions/sandbox.rs`, `stop_sessions_then_suspend`). R-R9KTJ repeats that unresolved cleanup
comes back in the Stop reply. R-068V0 (late cleanup notices are saved) names only Delete and Replace.

Test shape: `a_late_delete_keeps_its_checkout_notice_in_the_feed`, for Stop. The existing
`stop_session_forwards_tab_guard_and_cleanup_notice` covers only the timely case. How often a tab close fails after 20
seconds was not established.

Confidence: confirmed from source; not observed in execution.

Possible cover: R-JEEEJ says the caller gets a timeout reply while the work continues; it does not mention late notices.
No accepting rule found.
