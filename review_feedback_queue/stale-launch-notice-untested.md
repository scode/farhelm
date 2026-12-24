# The test that late warnings from an old run are refused only tries a run that hasn't happened yet

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A late warning about a session's previous run should not appear on its new run. The test that promises this tries a run
number that is too high, never one that is too low, so it would still pass if late warnings from an old run were
accepted. Nothing is wrong for the user today.

## Details

Bucket: `other`. Test gap; the shipped comparison is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-store-4/f6`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:13716`

session_notifications_cap_once_per_launch_and_follow_the_session (store.rs, doc from about 13702) specifies that 'a
record for a launch the session has moved past ... is refused'. Its only wrong-launch call passes generation + 1 on a
row still at its first generation. record_notification_within (store.rs:7185) compares the generation for equality in
both the reopening UPDATE and the INSERT, which is correct; relaxing it to accept older launches would leave this
assertion passing. notification_resolution_guards_recurrence_without_trimming_history advances the row to generation 1
but then tests an old generation only on resolve_session_notifications_if_current, never on recording. Service callers
were not searched exhaustively for an equivalent test. Second, smaller instance:
notification_resolution_migration_preserves_unresolved_history says the upgrade must not change ordering, with a single
notification in the fixture, so there is no order to change. Verify by reading the two tests. Fix: after a relaunch,
record with the old generation, on both a new kind and a resolved old-generation row, and expect a refusal; plant two
notifications in the migration test.

Confidence: confirmed from source for the store tests.

possible_cover: none known. The test is the named enforcer of R-X3CFR and R-7WX44.
