# Archived-checkout trash: internals

Rules for changing the trash itself: the legacy migration, how an archive is opened and verified, the journaled
retirement rename and its recovery, the one background remover and the traversal bounds that keep it inside its
descriptor budget.

## Summary

**Legacy migration**

- R-5WAA3: Before a root's trash is used, the whole legacy directory is renamed to `.farhelm-trash` without replacement
  and the verified root fsynced; failures never create an empty destination.
- R-E4SDZ: A non-retired checkout overlapping the legacy path refuses migration and keeps trash records for retry;
  migration holds the shared database lock through its overlap check and rename.

**Opening and confinement**

- R-EMGAH: The trash acts only on retired working-copy rows with a recorded archive destination, opening root and
  archive without following final symlinks and traversing relative to those handles.
- R-F8MHP: Recursive deletion of managed checkouts and archives lives in the trash module, so the checkout registry
  keeps its rule of never removing recursively (the repository cache's sweep removes its own leftovers, R-PVFKG).
- R-K8W3M: Accepted platform limit: a final POSIX `rmdir` is name-based and removes only an empty directory; an opened
  subtree moved during cleanup remains the object traversed.

**Retirement**

- R-B6Y33: Retirement journals `.rm:<archive name>` on the retired row before a no-replace rename in the same trash
  directory, and reopens and verifies the moved name before removal.
- R-Z0DD1: A first-time Delete's definite rename refusal restores the destination; uncertain outcomes keep the journal,
  and startup and Retry keep an accepted journal even after a refusal.
- R-NB8H4: At startup, before new admissions, reserved records verify at their hidden name or retry the journaled
  rename, both under the retained-session guard.
- R-GYYA2: Each selected retirement emits an info event (checkout id, archive path, outcome, total and per-step times in
  ms); a separate background completion records removal time and counts removed, partial ones included (fields in
  detail).
- R-K6G8F: The retirement event never reports reclaimed space; the separate background removal event records what was
  removed.

**The remover**

- R-R0SV2: Passive trash lists share the two-slot browse pool and never hold admission; retirement uses a separate
  blocking worker, so wedged browse slots cannot block session lifecycle.
- R-9YMC3: One serve-owned remover drains accepted IDs and the startup recovery set sequentially, outside admission and
  the browse pool, queuing IDs rather than opened trees.
- R-JT6RB: A successful removal forgets its record only after the traversal finishes; enqueue happens inside owned
  retirement work, so caller cancellation cannot lose the wake.
- R-93NKP: Traversal holds at most 32 directory levels; a deeper tree has unknown size and a retained partial-delete
  refusal; a nonempty directory is retried at most three times.

## Rules

### R-5WAA3: The legacy migration

Beyond R-C5CPK: before archive creation or recovery, or a trash read or delete, can use a root, the supervisor renames
the whole legacy directory without replacement and fsyncs the verified opened root. An absent legacy directory or an
already occupied new name is a no-op; other failures propagate without creating an empty destination.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::migration_rename_errors_preserve_legacy_trash_and_leave_the_new_name_absent,
test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_leaves_a_second_legacy_namespace_untouched,
test:crates/farhelm-supervisor/src/checkout_trash.rs::listing_migrates_legacy_trash_when_an_unreachable_root_returns,
test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_migrates_legacy_trash_before_removing_the_selected_archive

### R-E4SDZ: A blocked migration

Beyond R-JRF12: a non-retired checkout overlapping the legacy path refuses migration and leaves trash records retained
for retry. Passive reads need no directory admission for the one-winner rename. Migration holds the shared database lock
through its overlap check and the rename, preventing allocation from committing an overlapping checkout between them;
ordinary archive opens and sizing hold no database lock.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::blocked_legacy_migration_retains_the_archive_record_and_active_checkout,
review

### R-EMGAH: Opened-handle identity

The trash module (`crates/farhelm-supervisor/src/checkout_trash.rs`) operates only on retired working-copy rows with a
recorded archive destination. It derives that path under the recorded root, opens the root and the archive without
following their final symlinks, and applies the allocation-time inode and birth-time rules to those opened objects.
Parent and leaf traversal stays relative to those handles.

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_refuses_symlink_archives_and_replaced_roots,
test:crates/farhelm-supervisor/src/checkout_trash.rs::retained_membership_refuses_a_corrupt_retired_record,
test:crates/farhelm-supervisor/src/checkout_trash.rs::removal_uses_the_verified_handle_after_an_ancestor_replacement

### R-F8MHP: Recursive deletion stays here

Recursive deletion of managed checkouts and archives lives in the trash module, so that the checkout registry
(`working_copies`) keeps its rule of never removing recursively. The repository cache's sweep removes its own leftovers
(unselected generations, staged selector leftovers and legacy `.git.trash` directories) itself, under the cache's lock
(R-PVFKG).

enforced_by: review

### R-K8W3M: The name-based final rmdir

Accepted gap: POSIX final `rmdir` is name-based and can remove only an empty directory; an opened subtree moved during
cleanup remains the object being traversed.

enforced_by: review

### R-B6Y33: The journaled retirement rename

Beyond R-VBMDN: retirement journals `.rm:<original archive name>` on the existing retired working-copy row before a
descriptor-relative no-replace rename in the same trash directory. The colon cannot occur in generated archive names,
and its four extra bytes leave even a collision-suffixed archive component below 255 bytes. The moved name is reopened
and identity-verified before removal is authorized.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::retirement_hides_the_tree_but_retains_its_recovery_record,
test:crates/farhelm-supervisor/src/checkout_trash.rs::retirement_marker_is_disjoint_and_fits_the_longest_archive_component,
test:crates/farhelm-supervisor/src/checkout_trash.rs::retirement_rechecks_the_object_actually_moved

### R-Z0DD1: Rename refusals and the journal

Beyond R-M3446: a first-time trash Delete's known no-move rename refusal restores the ordinary destination; uncertain
outcomes retain the journal. Startup and Retry recovery preserve an already accepted journal even after a definite
rename refusal, so the next supervisor start still retries that cleanup.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::retirement_collision_leaves_both_trees_and_restores_the_record,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::startup_rename_failure_keeps_the_journal_for_the_next_start

### R-NB8H4: Startup recovery of reserved records

Beyond R-2RKBE: at startup, before accepting new session admissions, reserved records either verify at their hidden name
or retry the journaled rename from the original name with the retained-session guard. Both branches apply that guard;
uncertain recovery keeps the record and warns.

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::startup_resumes_both_sides_of_the_retirement_rename,
test:crates/farhelm-supervisor/src/checkout_trash.rs::startup_preserves_retained_session_paths_on_both_sides_of_retirement

### R-GYYA2: The retirement and removal events

Each selected retirement emits an info event with its checkout id, archive path, outcome, total and per-step times in
milliseconds, separating journal update and rename from checks and opening. Request-wide admission and read times repeat
on each checkout's event; an archive path unavailable because the shared reads failed is empty. A separate background
completion records actual recursive-removal time and counts of files and directories removed, including partial counts
on failure.

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_logs_refused_unknown_id_with_escaped_text,
test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_logs_one_completion_with_counts, review

### R-K6G8F: Retirement is not reclaimed space

The retirement event must not report reclaimed space; the separate background removal event (R-GYYA2) records what was
actually removed.

enforced_by: review

### R-R0SV2: Lists and retirement use separate workers

Passive trash lists share the two-slot browse worker pool (including a syscall that outlives the caller's reply wait)
and never hold directory admission. Retirement uses a separate blocking worker, so wedged browse slots cannot block
session lifecycle through an empty request.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retirement_replies_while_removal_leaves_admission_and_browse_workers_free,
review

### R-9YMC3: One remover

Beyond R-9X76K: a single serve-owned remover drains newly accepted IDs and the startup recovery set sequentially,
outside directory admission and the browse pool. IDs rather than opened trees wait in its queue.

Why: it preserves the descriptor budget for large selections.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::failed_removal_is_attempted_once_and_the_next_folder_still_finishes,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::startup_recovery_keeps_ownership_after_its_awaiter_disappears

### R-JT6RB: Records outlive their files

Beyond R-HZTGF: successful removal forgets the record only after the traversal finishes. Enqueue happens inside owned
retirement work, so caller cancellation cannot lose its wake. An idle-worker pickup receipt bridges the reply and the
listing without waiting for recursion; a busy remover accepts more IDs immediately.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retirement_handoff_and_drop_preserve_provisional_snapshots,
review

### R-93NKP: Traversal depth and retries

Traversal holds at most 32 directory levels per operation, leaving process-wide descriptor headroom for the two reads
and one delete that can run together. Deeper trees have unknown sizes and report a retained partial-delete refusal.
Removal retries a nonempty directory through its same opened handle at most three times, accommodating entries a
directory iterator skipped during unlinking without chasing a concurrent writer forever.

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::traversal_depth_preserves_descriptor_headroom, review
