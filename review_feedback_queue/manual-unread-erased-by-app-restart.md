# Restarting the app or a window reset silently turns a session marked unread back to read

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user marks the session they are looking at as unread, to come back to it later. If they quit and reopen the app, or
the window loses and regains its connection, that session comes back open and its unread mark is erased, although it
produced no new output. Nothing tells them.

## Details

Bucket: `other`. Only an unread flag is lost, no work or data.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-core-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-KD04V ('Everything else starts over') covers window state, while the unread mark is a
record the helm keeps. R-G6GBH says opening a session records its activity as seen, which pulls against R-S6QD9 and
R-91S3P for the restart. Triage should say which wins. (CONTRACT/helm-connection.md R-KD04V;
CONTRACT/session-status-row.md R-G6GBH)

Location: `crates/gui/farhelm-gui/src/session_list.rs:428`

The memory that makes a manual Mark unread stick is `Current::stamped`, held in a PerSession (`session_list.rs:426-431`,
whose comment says 'after a reset it starts over, so the open session is marked again if it is unseen').
`PerSession::current` (`crates/gui/farhelm-gui/src/session.rs:385`) replaces it with the default when the UI session
changes, and a new app process starts with the default. The next `SessionList::settle` calls `selection::seen_due`
(`session_list.rs:627`, `selection.rs:283`) with an empty memory and the open session, whose row is unseen because its
seen record is absent, so PUT /api/sessions/{id}/seen goes out with its unchanged activity (`session_list.rs:663-667`)
and the helm recreates the record.

Routes: (a) App restart: the automatic choice reopens the most recent visit (R-6B2BH), which is the session that was
open, and `seen_due` marks it. Established by source. (b) Reset with the session still selected (R-TQH4R): established
by source and asserted by the two tests below. How often a reset happens is not established: the watchdog breaks the
channel after a ping or command goes unanswered for 30 s (`crates/farhelm-helm-client/src/channel.rs:21-24`, 75-76),
measured with tokio's monotonic Instant over loopback to a helm in the same process (R-01SVB). R-PT9X1 names a machine
that slept as a cause, but as far as I know that clock does not advance during sleep on macOS or Linux and both ends
freeze together, so I do not claim sleep triggers it.

Rules: R-S6QD9 (`CONTRACT/session-status-row.md`): the helm keeps the record 'so a window shows the same colour after a
restart or reconnect as before it.' Both routes break that for the open session. R-91S3P: 'A manual Mark unread on the
open session sticks until the user leaves and returns or new output arrives.' A reset is neither; whether quitting the
app is 'leaving' is open to reading. R-KD04V ('Everything else starts over') lists dialogs, menus, unsaved edits and
drafts, which are window state; the unread mark is a record the helm stores, so I do not read it as accepted there. On
the other side, R-G6GBH says opening a session records its activity as seen, so for the restart the rules pull against
each other; the spec should say which wins.

Tests that pin the behavior: `crates/gui/farhelm-gui/src/session_list/tests.rs`,
`a_reset_rebuilds_the_list_keeps_a_listed_selection_and_shows_a_dismissable_notice` and
`a_new_snapshot_without_a_break_starts_the_seen_memory_over`. Both build the state a manual Mark unread leaves (seen
None, same activity) and require the seen mark to be sent.

What depends on the memory starting empty: Stamped is read only by `selection::seen_due` and `selection::leave_due`,
both from settle. The memory moves on when a mark is sent, not when it is confirmed (`session_list.rs:663-667`; a
failure is only logged), so an automatic mark lost in the break is resent only because the memory is empty. Keeping the
memory unchanged would leave that session unread until new output or a return, a cost R-M47XV accepts but today's code
avoids.

Fix sketch: remember the key and activity of the open session's manual Mark unread apart from the automatic memory, and
have the first settle after a reset skip the mark only for that key at that activity. For the restart, either persist
that fact or state in R-91S3P and R-S6QD9 that reopening the app counts as returning. Split the two tests into an
automatic mark that is resent and a manual unread that is kept.

Reviewer's suggested bucket: other. Only an unread flag is lost, no work or data.

Confidence: confirmed by source for both routes, and by the two tests' assertions for the reset; not observed in a
running app.

Possible cover: R-KD04V for the reset or R-G6GBH for the restart might be claimed as cover, see above. No other record
known.
