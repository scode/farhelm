# Three tests that an ID is recorded before a Tensorlake deletion would pass with the order reversed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises to write down what it owns before it deletes anything, so a crash cannot leave a recipe without a
usable snapshot or leave snapshots billing unseen. The tests named for that promise check the end state, not the order,
so a change that broke it would not be caught. No user harm today: the shipped order is correct.

## Details

Bucket: `other`. Weak tests over code whose shipped order is correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/tensorlake/build_tests.rs:961`.

1. `build_tests.rs:961` `a_rebuild_deletes_the_old_snapshot_only_after_recording_the_new_one` compares API calls only
   (`get_snapshot` new and terminate builder before `delete_snapshot` old). Moving the state write after the deletion
   passes, provided the write still clears the old ID. The shipped order is in `build.rs` steps(): one state write, then
   `sweep_builder`, then `delete_retired`. The neighboring preparation path does check this:
   `MemoryApi::verify_prepared_retirement` (`build_tests.rs:46-48` and the `delete_snapshot` fake near 170-180) reads
   the store at the deletion boundary, but it is not used for built snapshots.
2. `hosts_tests.rs:700` `a_recovered_id_is_saved_before_terminating_so_a_retry_still_sweeps` fails list-snapshots, which
   comes after both the save and the terminate. Terminate, then save, then list also passes.
3. `build_tests.rs:2037` `a_builder_found_by_name_is_recorded_before_it_is_terminated` has the same shape: the injected
   failure is on `list_snapshots`.

The branch at `hosts.rs:653-660`, which refuses to terminate when the ID cannot be saved, has no test that a text search
found. The lifecycle path has one, `lifecycle_sends_no_mutation_if_recovered_id_cannot_be_saved`
(`hosts_tests.rs:2261`), using a trigger that refuses the write.

The specs name these tests as enforcement: R-2665F (1) and R-9FJHP (2).

How to verify: by reading; no mutated build was run.

Fix: for 1, assert at the fake's `delete_snapshot` that the store already records a different current snapshot and lists
the old one as retired. For 2 and 3, refuse the ID write and assert no terminate call, or fail terminate and assert the
ID is saved.

Confidence: confirmed by source.

R-9JRSS (test 1) and R-0JKHE (test 3) name these tests as enforcement too.
