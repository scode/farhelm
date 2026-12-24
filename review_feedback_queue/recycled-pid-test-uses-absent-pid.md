# The test that a reused process number is never a cleanup root passes without the identity check

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. A guard keeps Stop and Delete from killing an unrelated program that reused a dead
terminal's process number. The test listed as covering it would still pass if the guard were deleted.

## Details

Bucket: `other`. Only the test is weak; the product code is correct today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-teardown-2/f2`. Source and contract analysis only, unless the text says
otherwise.

a_dead_root_pid_is_never_seeded_into_the_sweep (crates/farhelm-supervisor/src/service/sweep.rs:3820) kills and reaps its
child, then passes (gone_pid, 1) as the root and asserts only that the reap returns Ok. The pid has no row in the
process table, so an implementation that trusts the bare number also finds nothing: enumerate_tree admits a root or seed
only through snapshot.stats.get(&pid) (sweep.rs:655-666). The doc comment claims such an implementation 'would seed from
whatever now holds it', but nothing holds it in the test and no process is watched for survival. The test is cited as
enforcement of R-E9QT5 (crates/farhelm-supervisor/src/service/sweep/INTERNALS.md).
changed_root_identity_is_refused_as_a_sweep_root (sweep.rs:3879) does cover validate_root_identity in isolation, but
nothing here shows that reap_process_tree applies it, or that the seed comparison in enumerate_tree does.

How to verify: read the two code paths with a pid that is absent from the table.

Fix: start an unmarked live child, pass its real pid with a wrong start time, and assert the child is still running
after the reap.

Confidence: confirmed by source reading; not run.

Possible cover: none known.
