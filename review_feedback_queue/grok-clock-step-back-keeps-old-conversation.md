# After the clock steps back, a new Grok conversation is ignored and Restart resumes the old one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the computer's clock is corrected backwards, a user who then starts a new conversation inside Grok is still tied to
the old one in Farhelm. Restart brings back the old conversation, and nothing tells the user. A one-hour correction
means an hour of this.

## Details

Bucket: `other`. Restart resumes the wrong conversation, but the premise that Grok stamps events from the wall clock is
unverified and the new conversation survives in Grok. With that premise shown it would be at least high, and highest if
a wrongly resumed conversation counts as lost work.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-9/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-AZTQ6 (`CONTRACT/harness-grok.md`) states the comparison without mentioning a clock
change. R-J0AV3 says such tracking bugs "are still to be avoided". R-RW2D3 and FILTER.md's filter for harnesses without
first-class support both exclude resuming the wrong conversation. FILTER.md's "Harm whose route is not established in
shipped code" may fit until someone shows that Grok stamps its events from the wall clock.

The hook takes the selection time from Grok's own event timestamp (crates/farhelm/src/hook.rs:818-851). `merge_report`
(`crates/farhelm-supervisor/src/agent_kind/grok.rs:235`) accepts a SessionStart for a different UUID only if that time
is strictly later than the stored one, so after a backward step the new conversation is refused with Conflict
(vendor/grok.rs, the merge_report call), and report_files.rs deletes the report. Later UserPromptSubmit and Stop reports
name the new UUID and fail merge_report's UUID check, so they do not repair it. The earlier binding keeps its Restart
offer.

The stored time is part of the captured conversation, and a Restart that resumes keeps the capture while clearing the
pin, so restarting does not reset the order. A correction by a recorded ancestor skips the comparison, but the same Grok
process is not an ancestor.

The only trace is a refusal in the supervisor's log and the session's hook log. The missing-conversation notification
does not fire, because the session has a conversation.

The comparison exists to stop a delayed older report from restoring a displaced conversation. Test
different_sessions_require_a_strictly_newer_selection_time covers that and equal times, not a clock change.

Verify: compare the 'SessionStart' arm of merge_report with a stored time later than the incoming one.

Fix: accept a different UUID from the pinned process when the stored time is later than the supervisor's own clock, or
order by something that does not depend on the wall clock.

Confidence: likely. The code path is confirmed from source; the unverified premise is that Grok stamps its events from
the wall clock. Nothing was executed.

Possible cover: R-AZTQ6 states the comparison ("a different UUID needs a strictly newer timestamp") but neither mentions
nor accepts a clock change. R-J0AV3 (`CONTRACT/sessions-restart.md`) is listed by R-75ND8 as an accepted gap, but its
detail says "Such tracking bugs are still to be avoided". R-RW2D3's exceptions name "lost user work (resuming the wrong
conversation included)".
