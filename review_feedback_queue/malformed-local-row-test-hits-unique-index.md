# The test that a malformed local host row is rejected would pass without the rule it names

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A safety test for the hosts database claims to prove that a malformed entry for the user's own machine is rejected by a
specific rule. It would pass even if that rule were deleted, because the rule that only one such entry may exist refuses
the same insert.

## Details

Bucket: `other`. A test that cannot fail for the reason it claims; no product misbehavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-store-5/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/store.rs:23245`

`schema_check_rejects_a_malformed_row_shape` (test body around `store.rs:23240-23258`) inserts (kind='local',
destination='not-allowed') and only does `expect_err`, with the message 'must violate the CHECK constraint'.
`fresh_store()` (`store.rs:11850`) opens through `open_inner`, which calls `ensure_local_row` (`store.rs:6302`), so a
local row already exists. The partial unique index `hosts_one_local_row` ON hosts (kind) WHERE kind='local' (`store.rs`,
fresh DDL after the hosts table in `apply_schema`) therefore refuses any second local row, whatever its destination. The
error kind and text are never inspected. The second half (an ssh row with no destination) is sound: no unique index
covers it.

Verify by reading: remove the 'kind = local AND destination IS NULL ...' branch restriction from the CHECK and the first
`expect_err` still holds through the unique index.

Fix: UPDATE the existing local row's destination (which only the CHECK can refuse), or assert the error is
`SQLITE_CONSTRAINT_CHECK`, as `schema_112_adds_empty_ssh_host_tunnels` partly does with `sqlite_error_code` (extended
code needed to tell CHECK from UNIQUE). Partial mitigation: `a_migrated_database_matches_a_freshly_created_one` compares
the fresh DDL with a migration from a frozen v1 table that carries the same CHECK, so dropping it only from the fresh
DDL would be caught there.

Confidence: confirmed by source reading (not executed).
