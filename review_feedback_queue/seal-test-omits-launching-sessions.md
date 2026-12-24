# No test checks that a session still starting keeps its environment from being closed for good

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Deleting an environment's last session closes the environment for good, so a session that is still starting must count
as another session. The code does this today. A change that stopped counting starting sessions would pass the tests,
although the test and the spec say that sessions in any state count.

## Details

Bucket: `other`. Test gap; the query is correct. The behavior it guards is destructive (a wrong count seals an
environment that is then destroyed), but nothing is wrong today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-store-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:9016`

The docstring at store.rs:9008-9014 specifies that 'a row in any state other than the deleted session's own counts'. The
only other row in the test is Exited (store.rs:9024-9029); the Launching row is the one being deleted, which the query
excludes by id. R-NE49M says 'one still launching or restarting counts' and R-5HNEH says 'Rows in any state count: a
Launching row is written before its terminal starts'; both name this test.

The handler tests do not fill the gap. They plant other sessions through plant_row (service/handlers.rs:11828), which
uses host_row (service/core/tests/host_terminals.rs:113), whose outcome is Running. That includes
a_delete_waits_for_a_create_holding_directory_admission_and_counts_it, whose row is only named 'launching', and
a_session_whose_entry_is_off_the_map_still_counts, which models a restart (a real one has a Launching row).

Verify: add "AND outcome_state <> 'launching'" to the COUNT in seal_unless_other_sessions (store.rs:6682); none of these
tests would fail. Fix: also count an other row in each stored outcome, Launching first.

The product query filters on id only and is correct.

Confidence: confirmed from source for the store and handler tests; no mutation was run.

possible_cover: R-NE49M and R-5HNEH name the test as enforcement.
