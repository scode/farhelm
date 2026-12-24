# The test that a create retried after a reboot keeps the same session never compares the ids

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the machine reboots while a session is being created, retrying should bring up the session already in the list. If a
change made the retry replace it with a new one instead, losing a name the user had given it, this test would still
pass.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-2/f6`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/create_idempotency.rs:868`.

`a_reboot_does_not_turn_a_never_launched_intent_into_a_created_one` (`create_idempotency.rs:868`) says at 865 that the
retry must perform the create 'under the same identity, exactly as it would have without the reboot'. It reads the
stranded session's id only to check its Interrupted status. After the retry it checks that the returned session has a
live agent and that exactly one row is stored (about 938). Dropping the old row and reservation and creating a fresh
session satisfies both. The non-reboot case does compare ids: `retry_after_a_crash_at` asserts that the stranded list
equals the returned id. The reboot case differs in the stored state (interrupted rather than launching), which the
takeover accepts through its own condition in `restart_pending_launch` (`crates/farhelm-supervisor/src/store.rs:4767`).
The store's takeover tests seen (15895 onward) start from a launching row, and a search of `host_creates.rs` and the
supervisor tests by name found no other retry after a reboot.

The code is right today by source: reload keeps the reservation pending, `reserved_launch_evidence` does not count an
interrupted row as evidence, and the takeover keeps the id, title and creation time.

How to verify: source only, nothing was run.

Fix: keep the stranded id and assert that session.id equals it.

Reviewer's suggested bucket: other, at the low end. Test-only.

Confidence: confirmed for this test; likely for the absence of other cover (searched by name).

Possible cover: none known.
