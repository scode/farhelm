# The test of sealing an environment never covers the empty database it claims to cover

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an environment's last session is deleted, its Farhelm closes itself to new sessions. The test for that says it
covers a brand-new database whose settings row doesn't exist yet, but its own setup creates the row first. A change that
made the seal silently write nothing there would pass. Nothing is wrong for the user today.

## Details

Bucket: `other`. Test gap; the product code is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-store-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:9016`

The docstring at store.rs:9008-9014 says that with no other session 'the seal is committed (on a database whose metadata
row does not exist yet, too)'. The test inserts two sessions (store.rs:9029-9033) before its first call that can seal.
Each insert goes through insert_session_row (store.rs:3386), which calls next_creation_seq (store.rs:3343), which runs
INSERT INTO supervisor_meta ... ON CONFLICT DO NOTHING. The row therefore exists at every seal in the test. Replacing
the upsert in seal_unless_other_sessions (store.rs:6656, INSERT ... ON CONFLICT(id) DO UPDATE SET sealed = 1) with a
plain UPDATE would return SealCount::Sealed with nothing stored in the claimed case, and this test would still pass.

Verify: read the three functions above. Fix: seal a freshly opened store with no inserts, assert that supervisor_meta is
empty first, then reopen and assert is_sealed.

The product code is correct today. No shipped route was established that seals with no metadata row; a session to delete
implies the row exists.

Confidence: confirmed from source.

possible_cover: R-2BAZZ names this test as enforcement but does not mention the missing row.
