+++
summary = "Archived-checkout trash: .farhelm-trash namespace and legacy migration, opened-handle identity, no symlink or mount crossing, journaled .rm: retirement, one remover queue, bounded disk-usage reads."
depends = ["crates/farhelm-proto","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/store"]
implements = ["checkouts-trash","sessions-delete"]

[[owns]]
path = "crates/farhelm-supervisor/src/checkout_trash.rs"
tag = "move"
reason = "trash namespace operations; to src/checkouts/trash/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/trash_remover.rs"
tag = "move"
reason = "the live trash-removal run; to src/checkouts/trash/ once it no longer needs super::core::Supervisor"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "18 rule summaries come to 3.3 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Archived-checkout trash

What the rest of the supervisor and the helm may rely on from the archived-checkout trash: the namespace it owns under a
checkout root, what its list and delete requests act on and report, and what its permanent cleanup never does. The
user-visible trash is the checkouts-trash part; the rules below add what the supervisor's side promises beyond it.

## Summary

**Namespace and requests**

- R-0W8WP: The archive namespace under a checkout root is `.farhelm-trash`; the legacy `farhelm-archived-working-copies`
  stays reserved beside it and `.farhelm-spares`.
- R-CEGA0: Trash requests select records by ID, never by paths the client supplies.
- R-QX0DR: Create admission refuses canonical descendants of both journaled names of an accepted removal, under the
  recorded and the currently resolved root, resolving roots per call and never caching them.
- R-WN4TF: Accepted: the trash is built for collections well below the 10,000-archive cleanup limit with ordinary path
  lengths; a larger host may be unlistable.

**What cleanup protects**

- R-SSM0S: Recursive cleanup never crosses a symlink or a mount; Linux without `openat2` lists identities but has
  unknown sizes and refuses permanent deletion.
- R-NN29A: Stopped session rows protect their folders too; the guard compares raw and admission-time canonical session
  paths with the archive's recorded and current canonical path.
- R-ZDJQM: After the legacy migration, the permanent-delete guard also compares session working directories with the
  legacy path spelling.
- R-SJXTQ: Recursive removal never takes directory admission, so it cannot delay launches, restarts or session Deletes;
  admission is held through the live-session guard and the retirement rename even after the caller cancels.

**Listing and deleting**

- R-W8JGC: A passive read prunes only archives missing under a verified root; a trash Delete drops records with unusable
  identity without touching the folder and keeps uncertain failures for retry.
- R-2CTJ5: Listings show reserved (journaled) destinations as accepted cleanup, distinct from archives; a stale
  missing-folder prune rechecks the destination before forgetting a record. Display the hidden path if present,
  otherwise the original if present. If neither can be confirmed, display the recorded hidden path.
- R-KVBZ1: A failed removal warns and keeps its record; the listing shows the row with its reason and UTC failure time
  as an entry state, not as a listing issue.
- R-VPEZJ: Retry reuses `DeleteCheckoutTrash`, rechecks under directory admission and queues one attempt; there is no
  timed retry, and repeated requests coalesce with active and queued IDs.
- R-FZP2J: The optional, default-false `removing` listing field reports queued and active removal and clears when the
  run drains; it never follows retained failures alone.
- R-3BW9M: The default-false `reports_retired` field tells a capable supervisor's empty list from an older peer's;
  missing additive fields keep the old decode behavior.
- R-M2PHD: A list whose snapshot predates a removal's completion keeps the poll alive until a later list sees the row
  gone. Record a failed move aside before releasing the retirement marker. A stable journal this run neither queued nor
  recorded a failure for reports unavailable.
- R-RJ914: Disk usage sums allocated 512-byte blocks through no-follow descriptor-relative metadata, counting a hardlink
  once per checkout; a mount boundary has unknown size; a list without sizes walks no tree.
- R-VE242: Per-record bookkeeping failures go in the batch's issues; one two-second deadline and one 100,000-entry
  budget cover all size measurements on a host, and an incomplete measurement is unknown, never a partial total.
- R-5HYYA: Archive time is parsed from the recorded destination after the recorded original basename; an invalid date
  has no time, and a directory's modification time never stands in.

## Rules

### R-0W8WP: The trash namespace names

The archive namespace under a checkout root is `.farhelm-trash`. The legacy name `farhelm-archived-working-copies`
remains reserved alongside it and `.farhelm-spares`. Registry destinations are bare names and need no migration.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::the_legacy_archive_directory_name_is_never_a_free_checkout_name,
review

### R-CEGA0: Records by ID

Trash requests select records by ID; they never act on paths supplied by the client.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_preserves_unrecorded_neighbours_and_symlink_targets,
review

### R-QX0DR: Create admission fences accepted removals

Beyond R-3PB60: the existing create-admission fence also rejects canonical descendants of both journaled names (the
original and the hidden `.rm:` name, R-B6Y33), under both the recorded root and the currently resolved root, including a
fresh checkout's resolved root. Roots are resolved once per admission call and never cached across requests. Retained
failed removals remain fenced, so a later startup cannot reclaim newly admitted working files without holding admission
during the traversal itself.

enforced_by: review

### R-WN4TF: Built for ordinary collections

Accepted gap: the trash is built for archive collections well below the 10,000-archive cleanup limit, with ordinary path
lengths. A host beyond that scale may be unlistable in the app; supporting such collections is not a goal.

enforced_by: review

### R-SSM0S: No symlink or mount crossing

Beyond R-RXSFZ: recursive cleanup removes objects reachable from the verified archive at the time each directory is
read, without crossing symlinks or mounts. Linux uses `openat2` with `RESOLVE_NO_XDEV` (which also catches same-
filesystem bind mounts); macOS uses no-follow `openat` and device checks. Linux without `openat2` can still list
identities, but sizes are unknown and permanent deletion refuses. An encountered mount remains untouched; removal may
already have deleted other confirmed archive contents, so failures name that partial outcome.

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::confined_open_refuses_a_real_mount_boundary,
test:crates/farhelm-supervisor/src/checkout_trash.rs::removal_leaves_a_refused_mount_subtree_untouched,
test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_preserves_unrecorded_neighbours_and_symlink_targets,
review

### R-NN29A: Stopped sessions protect their folders

Beyond R-RXSFZ: stopped session rows also protect their folders. The guard compares raw and admission-time canonical
session paths against the archive's recorded and current canonical path; it does not resolve unrelated session working
directories under admission.

Why: stopped sessions can restart in their folder.

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_refuses_a_session_inside_the_archive,
test:crates/farhelm-supervisor/src/checkout_trash.rs::stored_session_paths_protect_recovery_through_a_symlink

### R-ZDJQM: The legacy spelling still protects

Beyond R-3GHJ8: after migration, the permanent-delete guard also compares session working directories against the legacy
path spelling, so a session started inside old trash still protects its archive.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::legacy_spelled_session_directories_protect_a_migrated_archive

### R-SJXTQ: Removal never holds admission

Beyond R-HZTGF: directory admission stays held through the live-session directory guard and the retirement rename,
including after caller cancellation. Recursive removal never takes that admission, so it cannot delay launches, restarts
or session Deletes on that host.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retirement_replies_while_removal_leaves_admission_and_browse_workers_free,
review

### R-W8JGC: What a read prunes and a Delete drops

Beyond R-P2QSB: a passive read prunes only archives that are missing under a verified root; other failures remain
recorded and return a path and diagnostic on every read. A trash Delete drops records with unusable identity without
touching the folder, while uncertain I/O failures keep the record for retry.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::listing_counts_only_existing_recorded_archives_and_prunes_missing,
test:crates/farhelm-supervisor/src/checkout_trash.rs::listing_retains_a_replaced_archive_until_confirmed_deletion,
test:crates/farhelm-supervisor/src/checkout_trash.rs::listing_retains_a_missing_root_until_confirmed_deletion

### R-2CTJ5: Accepted cleanup in listings

Listings include reserved (journaled) destinations as accepted cleanup, distinct from ordinary archives. A stale passive
missing-folder prune compares its observed destination before forgetting a record. Such an entry's path is for display:
it names whichever of the two journaled names is on disk (preferring the hidden name), or the recorded hidden name when
neither can be confirmed.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::startup_rename_failure_keeps_the_journal_for_the_next_start,
review

### R-KVBZ1: Failed removals stay listed

Beyond R-M3446: failed removal attempts warn and retain their records. The remover keeps their short reason and UTC
failure time in memory, including failures of startup's interrupted-rename recovery and of a Delete's own attempt to
move a discarded checkout aside. A later failed Retry replaces them. The trash listing exposes those rows even when
their folder cannot be opened, with unknown size where necessary. A cleanup failure is an entry state, not a listing
issue that makes otherwise known totals partial.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::a_failed_discard_move_and_retry_each_show_their_own_reason,
test:crates/farhelm-supervisor/src/service/teardown.rs::a_failed_session_path_read_is_listed_on_the_discarded_checkout,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::permission_failure_is_listed_and_explicit_retry_frees_the_folder,
test:crates/farhelm-supervisor/src/checkout_trash.rs::failed_background_removal_retains_the_journal_until_next_startup

### R-VPEZJ: Retry is one more attempt

Beyond R-M3446: an explicit Retry reuses `DeleteCheckoutTrash`, rechecks the existing journal and guards under directory
admission, and queues one attempt; there is no timer retry. Active and queued IDs coalesce, so repeated requests cannot
schedule a second attempt after the one they observed fails.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retry_authority_is_bound_to_the_observed_failure,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::delayed_duplicate_retry_does_not_queue_a_later_failed_attempt,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::permission_failure_is_listed_and_explicit_retry_frees_the_folder

### R-FZP2J: The `removing` field

Beyond R-TQ0QR: the optional, default-false `removing` listing field describes queued and active removal work, including
transitions between folders, and clears when that run drains. It never follows the mere existence of retained failures.
Each accepted-cleanup entry separately reports whether its removal is in progress or stuck, with the latter's reason and
time.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::queued_snapshot_and_ended_worker_have_truthful_listing_states,
test:crates/farhelm-proto/src/lib.rs::checkout_trash_old_entries_default_and_stuck_entries_roundtrip

### R-3BW9M: The `reports_retired` field

Beyond R-TQ0QR: a default-false `reports_retired` listing field distinguishes a capable supervisor's empty list from an
older peer that hides accepted cleanup. Missing additive fields retain the old decode behavior.

enforced_by: test:crates/farhelm-proto/src/lib.rs::checkout_trash_old_entries_default_and_stuck_entries_roundtrip

### R-M2PHD: Polls outlive a racing snapshot

An async list whose row snapshot predates a removal's completion must keep the existing poll alive until a later list
can observe the row gone. A short process-local marker spans the admission-owned retirement closure through enqueue, so
a concurrent listing cannot mistake its journal-to-queue handoff for a failed attempt. The marker's lifetime is
serialized by directory admission; passive reads inspect only remover state. A stable journal that this run neither
queued nor recorded a failure for reports unavailable instead of keeping the poll alive forever. So a failed move aside
is recorded before the marker is released.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::a_failed_move_is_visible_before_the_retirement_marker_drops,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retirement_handoff_and_drop_preserve_provisional_snapshots,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::an_untracked_retirement_reports_unavailable_without_polling,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::queued_snapshot_and_ended_worker_have_truthful_listing_states,
review

### R-RJ914: How disk usage is counted

Listing without sizes does not walk checkout trees. Requested disk usage sums allocated 512-byte blocks from no-follow
descriptor-relative metadata, deduplicating hardlinks within each checkout. A mount boundary has unknown size rather
than counting its external data.

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::sizes_use_disk_blocks_and_have_one_finite_scan_budget

### R-VE242: Issues and the size budget

Beyond R-DNR1S: per-record bookkeeping failures stay in the batch's issues instead of hiding earlier results. One
two-second deadline and one 100,000-entry budget cover all size measurements on a host; an incomplete measurement is
unknown, never a partial checkout total.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::bookkeeping_failure_is_reported_without_losing_batch_results,
test:crates/farhelm-supervisor/src/checkout_trash.rs::sizes_use_disk_blocks_and_have_one_finite_scan_budget

### R-5HYYA: Archive time

Archive time is parsed from the recorded destination after its separately recorded original basename, accepting the
archive move's optional 32-hex collision suffix. Invalid historical dates have no time; directory modification times do
not substitute for the rename's timestamp.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::archive_time_requires_the_recorded_prefix_and_a_valid_calendar_date
