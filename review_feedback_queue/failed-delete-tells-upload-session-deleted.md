# A failed Delete leaves the session in place but tells its upload that the session was deleted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user deletes a session while a file is uploading to it and the Delete then fails, the session stays in the list.
The attachment's failure line still says that the session was deleted. That line stays until the next paste or drop.

## Details

Bucket: `other`. Wrong text after a failed Delete. The upload's own outcome and the Delete's failure are both shown, and
cancelling the transfer is intended.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-teardown-1/l6`, `sup-connection-2/f3`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-A24HN, R-1N89H and R-QV14R accept a failed Delete's partial progress, including the lost
upload, not a false reason. Two filters are close: 'Rare, self-correcting glitches' (a misleading message after a rare
coincidence) and 'Session status and history after a crash or a partly failed operation' (an operation that fails
partway). I was not sure that the upload's line counts as either, so it is not filtered.

finish_teardown_steps calls abort_session_uploads(self, session_id, "the session was deleted") at teardown.rs:593 as its
first step. Everything that can still fail and keep the session comes later: legacy container removal, the process sweep
(:612-624), the host ends (:646-668), launch artifacts, attachment quarantine, and the store transaction. The transfer
ends at once and sends that text as UploadAborted.reason (service/uploads.rs, end_cancelled -> fail_upload); a commit
waiting for the claim gets "session ... was deleted while this upload was in flight" (commit_upload). The helm passes
the reason through verbatim (farhelm-helm/src/client.rs:2443, uploads.rs upload_ended_error), and the app draws it as
"Attaching \<file> failed: \<reason>" (gui terminal/attachments.rs:1204, failure_line), where it stays until the next
paste or drop. The same function takes care not to do this to terminal viewers: it holds their notice until the outcome
is known and says "detached during a failed delete: ..." when the Delete fails (:1000-1009). When the failure is in the
sweep or the host ends, viewers are not detached at all, so the false line can sit over a terminal that is still
attached.

The later steps are at: container acquire, revoke and remove (:599-605), reap_process_tree (:613-623), ending the
terminal hosts (:647-650) and agent hosts (:663-666), and the fail-closed block (:722 onward, error arm :979).
abort_session_uploads sends tell_client and session_gone unconditionally (uploads.rs:1424-1435), and the channel's
tombstone answers a late commit with NotFound 'session ... was deleted while this upload was in flight'
(uploads.rs:1489-1497).

The full line reads 'Attaching X failed: the session was deleted — couldn't confirm whether it uploaded, and no path was
inserted'. If the terminal view goes away before the answer, the strip shows its own interrupted wording instead (gui
terminal/attachments.rs:1226). The false line is therefore seen when the view is still mounted, or in another window
that shows the session.

Reach: start a large upload, confirm Delete, and have a later step fail, for example a scope that cannot be confirmed
collected.

Verify by reading; a test would hold an upload open, fail the sweep, and check the reason. Existing tests check the
reason only for a Delete that succeeds or call the abort directly.

Fix: word the reason by what is known then ("the session is being deleted"), including the commit message.

Confidence: confirmed from source by two reviewers; not executed.

Possible cover: R-A24HN (CONTRACT/attachments.md) accepts losing attachment files on a failed Delete 'with a visible
failure', and R-1N89H and R-QV14R (CONTRACT/sessions-delete.md) accept partial progress. None covers a false reason.
R-EDBS2 asks only that the failure be visible.
