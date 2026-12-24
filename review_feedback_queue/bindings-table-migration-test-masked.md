# A migration test cannot detect the step it names creating a dropped table again

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test claims that one database upgrade step no longer creates an old table. A later step in the same run drops that
table anyway, so the test would stay green if the earlier step created it again. Users are not affected.

## Details

Bucket: `other`. A false assurance in a test about a transient table, with no route to user harm.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-store-5/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/store.rs:21652`

The doc comment says a database migrated from before schema 39 "never gains" the table, and the final assertion's
message is "the 38→39 step no longer creates it". The test rewinds to 38, opens through `HelmStore::open`, which runs
the whole ladder in one transaction, and only then counts the table. Step 41 to 42 (`store.rs:4899-4911`) runs
`DROP TABLE IF EXISTS agent_create_bindings`, so if step 38 to 39 (`store.rs:4849-4856`) created the table again it
would be gone before the count. The count is 0 either way. What that second leg does cover is that the drop tolerates a
missing table (IF EXISTS); the first leg, dropping an existing table with a row, is sound.

Verify by reading the two steps against the assertion.

Fix: claim only the tolerance, or observe the state between the steps.

Confidence: confirmed by source; not executed.
