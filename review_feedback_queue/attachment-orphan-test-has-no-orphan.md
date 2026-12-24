# The unit test for removing a deleted session's leftover attachments never has such a directory

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. A test that says it proves that a deleted session's leftover files are removed at
startup proves only half of that, so it would stay green if the other half broke.

## Details

Bucket: `other`. A wrong claim in a unit test. An end-to-end test covers the behavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-connection-2/f1`. Source and contract analysis only, unless the text says
otherwise.

reconciliation_removes_orphans_and_quarantined_directories (attachments.rs:751-790) documents two cases: 'a session
directory with no session (a delete that crashed after committing its row removal) and what a delete parked'. It creates
'deleted-session' with gone.png, then quarantine_session_dir renames that same directory away (:774) before
reconcile_at_startup runs (:781). At that point the only non-reserved entry under attachments/ is 'live-session', so the
orphan branch (attachments.rs:469-479, remove_dir_all of an unknown session directory) is never entered, and the
variable `orphan` is never asserted on. Deleting that branch leaves this test passing.

Verify by reading: no assertion or fixture has an unknown session directory outside .quarantine at reconcile time.

Fix: use two deleted sessions, one left in place and one quarantined, and assert both are gone.

The branch itself is covered by crates/farhelm/tests/e2e/attachment_uploads.rs:1351 (plants 'deleted-session' and
asserts removal at :1412), so this is a wrong unit-test claim, not an uncovered behavior.

Confidence: confirmed by source.

Possible cover: none known.
