# The test that a failed Delete keeps the session and its retry key runs code that never ships

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a Delete fails, the session and the key that ties a repeated create to it must both stay. The test for that exercises
a test-only copy of the delete. If the real delete later freed the key before removing the session, a failed Delete
followed by a retry could start a duplicate session, and this test would still pass. Nothing is wrong for the user
today.

## Details

Bucket: `other`. Test gap; the shipped delete is correct from source.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-store-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:14956`

a_failed_delete_leaves_both_the_session_and_its_reservation (store.rs, about 14949-14988) calls
delete_session_settling_reservations (store.rs:5784), which is compiled only for tests and the test-seams feature and
has its own transaction. The shipped delete is delete_session_archiving_memberships (store.rs:4414, called from
service/teardown.rs:915). The two share only settle_create_reservations_for_delete (store.rs:7260); the transaction
boundaries, which are what this test is about, are separate code. The test's doc says 'The delete's two writes are one
transaction', which it proves for the fixture only. deleting_a_session_prunes_its_reservations_in_every_scope, the sole
enforcement R-GYT7W names (crates/farhelm-supervisor/src/store/CONTRACT.md) for 'in the session row's transaction', uses
the same fixture.

Other coverage checked: failed_row_delete_restores_attachments_before_startup_reconciliation (service/teardown.rs:1735)
and the direct agent test at service/core/tests/direct_agents.rs:844 refuse the row removal on the real path but assert
nothing about reservations. e2e create_idempotency.rs a_retry_after_delete_creates_a_fresh_session and
deleting_a_pending_create_frees_its_key_without_relaunching_its_identity cover a successful real Delete, not a failed
one. From source the shipped delete is correct: it settles and removes in one transaction.

How to verify: compare the two functions. Fix: run the fault test through delete_session_archiving_memberships.

Confidence: confirmed from source; the search for other coverage was by grep over crates/farhelm-supervisor and
crates/farhelm.
