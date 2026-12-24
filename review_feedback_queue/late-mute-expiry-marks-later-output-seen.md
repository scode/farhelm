# Output after a timed mute ended can be marked seen when the laptop slept through the deadline

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A session muted until a set time finishes work after that time while the laptop is briefly asleep. On wake the session
can appear as already seen, so the user is not shown that something new happened after the mute ended.

## Details

Bucket: `other`. A missed unseen mark after a short sleep; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-settings-2/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-QCJP5 ('marks the session seen through its current activity') and R-5PHKR can be read as
allowing activity that arrived before the scan, but neither states it as an accepted gap, and R-5PHKR says 'output after
it that reaches the helm only after the expiry still does' turn the session unseen. R-DNNJY accepts only work within a
minute of a mark-read. The rare-glitch filter does not match: the seen mark is recorded durably.

Location: `crates/farhelm-helm/src/session_mute.rs:75`

expire() (`crates/farhelm-helm/src/session_mute.rs:75-94`) dates only the mark TIME by the deadline. It passes the
latest observed activity uncapped: `live_observation` for identity-less hosts, and otherwise `current_observation`
inside the transaction (`crates/farhelm-helm/src/store/session_mutes.rs:43-55`, 160-193), which reads the cached row as
it is when the scan runs. `write_seen_stamp` (`crates/farhelm-helm/src/store.rs:967-991`) stores max(old, that
activity). R-ZYMSN calls a session unseen only when its activity is newer than BOTH stamps, so a post-deadline activity
stamp makes the session seen whatever the mark time says.

Route: the timer sleeps at most `MAX_DEADLINE_WAIT` = 60 s (`session_mute.rs:14-16`, 116-128) on a clock its own comment
says a suspend can outlast. A remote host keeps working while the helm machine sleeps past the deadline. If the
connection survives, a hinted refresh or the 30 s backstop (`manager.rs:169`) commits the newer row; serve() then
publishes and bumps the feed when the cache changed or a hint was answered (`manager.rs:6717-6800`). That bump wakes the
scan, which reads the post-deadline activity.

Not affected: a connection lost during the sleep. Losing it or reconnecting publishes a state change before any new
listing, so the scan should run on the old cached row first. SSH keepalives (15 s, three misses,
`crates/farhelm-helm/src/ssh.rs:131-132`) make survival likely only for short sleeps, or where the remote side stayed
reachable at wake.

Why it is wrong: R-QCJP5 says only later activity makes the session unseen, and the comment at `session_mute.rs:68-74`
names output from exactly this gap as output that must not read as seen. The test
`a_timed_expiry_dates_its_mark_by_the_deadline_not_the_scan` (`session_mute.rs:207-242`) uses only activity from before
the deadline, so it passes with this behavior while its doc claims the gap is covered.

Verify: extend that test with a cached `last_activity_at` between the deadline and now; the record's `activity_at`
becomes that later value.

Fix: cap the activity stamp for a timed end at the deadline's second. Clock skew then falls under R-ZYMSN's accepted
gap.

Confidence: likely. The uncapped write and the ordering are supported by source; the unverified premise is how often a
connection survives such a sleep. Nothing was run.

Possible cover: R-QCJP5 ('through its current activity') and R-5PHKR ('output after it that reaches the helm only after
the expiry still does') can be read as allowing activity that arrived before the scan, but neither states it as an
accepted gap. The spec should say which is meant. R-DNNJY accepts only work within a minute of a mark-read.
