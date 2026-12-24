# Starting on a restored or missing supervisor.db permanently deletes the attachments of sessions not in it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user restores an older backup of Farhelm's databases, or the supervisor's database goes missing, the next start
silently and permanently deletes the files the user attached to every session the database does not list. Those agents
can still be running and referring to the files. Putting the right database back afterwards brings the sessions back
without their attachments. Farhelm's desktop app itself tells users to restore an older database pair and says nothing
about attachments.

## Details

Bucket: `highest`. Permanent loss of user files by a route the product's own message directs (restore an older database
pair), or by a start with supervisor.db missing. The only doubt is whether uploaded copies count as user data, since the
originals often still exist. If they do not count, it is high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-2/l8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-7NVTN (`INTERNALS.md`) lists attachment reconciliation among the existing start-up
cleanups that "remain in place and are not violations". That accepts the mechanism and does not mention a restored or
missing database. R-A24HN accepts attachment loss only for "An explicitly requested Delete".

Conclusions are from source; nothing was executed. serve builds known_ids from the reloaded session map only and calls
attachments::reconcile_at_startup (crates/farhelm-supervisor/src/service/core.rs:8928-8929). For every directory under
attachments/ whose name is not in that set, reconcile_at_startup calls tokio::fs::remove_dir_all
(crates/farhelm-supervisor/src/attachments.rs, the last branch of its loop), logging success at debug level only. Its
doc knowingly lists 'a database restored from under this tree' as a source of such directories and concludes that the
directory 'belongs to nothing'. There is no check for an empty store and none for launch records.

The branch's stated purpose, finishing a crashed Delete, does not need it: Delete renames the folder into the quarantine
directory before the transaction that removes the row (crates/farhelm-supervisor/src/service/teardown.rs:752-767) and
deletes only the parked copy afterwards (teardown.rs:1102). With the current Delete, a crash therefore leaves a parked
folder, which the separate quarantine pass handles, not an unparked folder without a row.

Why it is wrong: the host reclaim that runs earlier in the same serve treats a database that went backwards as an event
to survive. R-S3JXN counts launch records as known 'so a database that is removed, replaced or restored from an older
copy costs no running terminal', and R-XA5BZ does nothing at all when the store has no session and no reservation, 'as
after a database went missing'. So the agent is deliberately kept running while its attachments are deleted beneath it.
R-FGZ0Q's detail says of attachments 'Only deleting the session removes them', and no Delete was requested here.

Route: (1) the desktop app's identity-mismatch message (crates/farhelm-desktop/src/lib.rs:1643-1662) tells the user to
stop the supervisor and restore supervisor.db and helm.db from one backup, with no mention of attachments/ or of
sessions newer than the backup; the next start deletes the folders of all those sessions. (2) The same message names
supervisor.db being restored alone, replaced or deleted as its cause. By the time it is shown the supervisor has already
started on that database, so the sweep may already have run, and restoring the correct pair as advised cannot bring the
files back.

Verify: read the functions and the message; the existing test
startup_reconciliation_sweeps_staging_and_keeps_published_attachments
(crates/farhelm/tests/e2e/attachment_uploads.rs:1351) plants an unparked folder for an unknown session beside a
populated store and expects it removed, describing it as 'debris a delete never finished removing', a state the current
Delete does not leave. It does not cover an older or empty database.

Fix: narrow the sweep, which adds no new one: discard only folders a Delete parked, and leave an unparked folder of an
unknown session in place with a warning. The test's expectation changes with it. The desktop message should also mention
attachments. A smaller step is to remove nothing for an empty store and to keep the folder of any session that still has
a launch record, but that still loses stopped sessions without one.

R-7NVTN requires the maintainer's approval to add or widen a start-up sweep; this fix narrows one.

Confidence: confirmed from source.
