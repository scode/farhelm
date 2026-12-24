# The test that Delete waits for running uploads checks only that they are cancelled

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Deleting a session must stop its running uploads and let them finish stopping before their folder is removed. The test
that promises this proves the uploads are told to stop, not that Delete waits for them, so losing the wait would go
unnoticed.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-2/f7`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/attachment_uploads.rs:2138`.

`a_delete_cancels_and_waits_for_every_upload_of_its_session` documents 'cancels EVERY upload of its session and waits
for all of them before finishing'. After `delete_session` returns it reads messages, each with a 20 second allowance,
until both channels have reported UploadAborted, then checks that the session directory is gone. Neither depends on the
wait. In the product the two are separate loops in `abort_session_uploads`
(`crates/farhelm-supervisor/src/service/uploads.rs:1418-1450`): one signals all transfers, the next awaits each handle's
finished. Without the second loop both transfers still get the signal and send their aborts within the allowance; Delete
renames the directory into the quarantine and removes it, and a late staging cleanup treats a missing file as done
(`abandon_upload`, the NotFound arm, about line 1387). So every assertion still holds. The part that is covered: a
transfer that was never signalled would send no abort in time and fail the test. The only other callers of
`abort_session_uploads` found under crates/ are `teardown.rs:593` and one fixture's cleanup in `handlers.rs`; the upload
module's own tests signal a transfer directly. The shipped code does wait.

To verify: compare the assertions with the two loops.

Fix: gate a transfer's staging removal at the existing `remove_temp` seam and assert that Delete has not returned while
it is held.

Reviewer's suggested bucket: other. Test gap only; shipped code is correct, and no user harm was established from losing
the wait.

Confidence: confirmed from source; nothing was run.

Possible cover: none known.
