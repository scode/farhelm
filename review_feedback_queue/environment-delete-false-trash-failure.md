# Deleting a session in an environment can raise a false trash cleanup failure notice

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Deleting one session of a sandbox or container that stays throws its checkout away. If the trash list is refreshed at
the same moment, Farhelm can report that freeing the folder failed. The bell then shows a cleanup failure with a Retry,
although the removal is about to run normally.

## Details

Bucket: `other`. A false cleanup-failure notice with a Retry; no work is lost and the removal runs normally. The window
is about one rename and one fsync.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The filter for rare, self-correcting glitches is close, but the helm stores the false
failure as an unread bell notice in its database, and it stays until a later listing, which this race does not schedule.

delete_session_archiving_memberships commits the .rm: journal in the row-removal transaction
(crates/farhelm-supervisor/src/store.rs:4470-4484). Only afterwards does teardown.rs:938-966 read session paths, reopen
and verify the archive, rename it, fsync (checkout_trash.rs finish_retirement) and call trash_remover.enqueue. Nothing
on this path takes Remover::retiring(); the only production owner of that marker is delete_checkout_trash
(service/core.rs:6186). A list_checkout_trash whose revision() (core.rs:6147), row read and annotate() all fall inside
that window sees a journaled row that is not in flight, has no failure, an unchanged revision and retiring == false.
annotate then takes its last branch (service/trash_remover.rs:241-252): it records a failure 'background removal is
unavailable; retry ...', returns the entry as stuck and clears removing. The helm turns any stuck entry into a
persistent unread bell notice (crates/farhelm-helm/src/notices.rs:488-524), which only a later successful listing
without the entry resolves; because removing was cleared, that listing does not cause the window's recheck. R-M2PHD
(checkouts/trash/CONTRACT.md) says a short process-local marker spans the admission-owned retirement through enqueue 'so
a concurrent listing cannot mistake its journal-to-queue handoff for a failed attempt'. The same path also never calls
remover.failed for ids that resume_journaled reports as failed, so Trash later shows the generic 'unavailable' text
instead of the real reason that R-KVBZ1 promises.

Verify: hold the database lock or the retirement rename after the settlement commit and call list_checkout_trash.
Existing test in teardown.rs (around :2778-2875) covers the journal and queue, not a concurrent listing.

Fix: take retiring() before the settlement transaction (admission is already held there) and drop it after enqueue, and
record resume_journaled failures with remover.failed.

Confidence: confirmed from source that the window is unmarked; likely for how often it is hit, since it needs a listing
(dialog open, another window, or a removal recheck) to overlap it.

Possible cover: none known.
