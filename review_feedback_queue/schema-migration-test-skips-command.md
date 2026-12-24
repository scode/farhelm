# The test that an upgraded session keeps its command never checks the command

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One database upgrade test promises that an upgraded session keeps its command and everything else about it. It checks
only the saved conversation and that the old columns are gone. The test would pass even if the upgrade lost the command.
Nothing is wrong for the user today.

## Details

Bucket: `other`. Minor test gap; the migration step is correct as written.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-store-4/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:16959`

schema_25_drops_profile_snapshots_and_keeps_the_session (store.rs, about 16949-17001) states that the step 'keeps
everything else about the row' and 'must not lose it, its command, or its captured conversation'. Its assertions are
that the row exists, that captured_conversation is conv-1, and that no source_profile column remains. The command
(row.invocation()), title, cwd and outcome are not compared. The shipped step (store.rs, version == 24) is two DROP
COLUMN statements and is correct as written. Neighbouring tests check commands across later steps
(schema_26_converts_structured_rows_and_keeps_the_rest_legacy) and across the ladder from schema 7
(the_full_migration_preserves_v7_sessions_and_drops_the_catalog), so a regression here would probably be caught by the
latter. Verify by reading the assertions. Fix: compare the whole row with the one inserted.

Confidence: confirmed from source.
