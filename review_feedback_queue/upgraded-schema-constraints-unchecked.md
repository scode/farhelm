# No test checks two database rules on upgraded installations

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Two database rules are written twice, once for new installations and once for upgrades: a machine's owner record is
complete or absent, and the mark that a launch left no process is only yes or no. The test that upgraded and new
databases agree skips both. An upgrade that dropped either rule would pass. Both copies agree today, so nothing is wrong
for users now.

## Details

Bucket: `other`. Test gap; the upgrade and fresh definitions agree today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-store-3/f3`, `sup-store-4/f5`. Source and contract analysis only, unless the
text says otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:9323`

migrated_and_fresh_schemas_agree (store.rs:9323) compares columns and indexes, which cannot show CHECK constraints. Its
docstring says it separately asserts the properties the pragma does not report and the schema depends on. It probes the
CHECKs on supervisor_meta.id, supervisor_meta.sealed and sessions.terminal_kind. It does not probe:

1. the all-or-none CHECK over helm_owner_id, helm_owner_tag, helm_owner_revision and helm_last_connected_at, added on
   upgrade by the step from 35 to 36 in apply_schema;
2. CHECK (failed_before_host IN (0, 1)), added on upgrade by the step from 43 to 44.

Tests with full definition comparisons (store.rs:9981 and store.rs:10126) start from a rewound current database that
already has both, so they cannot see an ALTER step that omits one. schema_36_leaves_upgraded_host_unclaimed
(store.rs:9064) and schema_44_does_not_guess_that_an_older_error_left_no_host (store.rs:7815) do run those steps, but
check only values.

By reading, the upgrade and fresh DDL agree today for both constraints. The notification trigger, also not compared
here, is covered after the schema 34 rebuild by schema_34_drops_tmux_names_and_keeps_every_session_and_reservation.

Verify: remove either CHECK from its ALTER statement; none of the tests named above would fail. Fix: on both databases,
try a partial owner record and failed_before_host = 2 and expect SQLITE_CONSTRAINT_CHECK.

Confidence: confirmed from source for the tests named; a search of all of store.rs for refusal assertions, and of the
crate for writes to these columns, found no other probe.

Where the definitions are: the owner CHECK is at store.rs:1888 (fresh) and 2709 (upgrade to 36); the failed_before_host
CHECK is at 1875 (fresh) and 2819 (upgrade to 44). The test's doc comment lists the constraints it probes and names
neither of these, so it is incomplete rather than false. No shipped writer of a partial owner record or of another value
was found.
