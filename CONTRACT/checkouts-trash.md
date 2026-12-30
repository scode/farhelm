+++
kind = "area"
scope = "Directory identity, archive into .farhelm-trash, legacy archive migration, Trash dialog, permanent deletion and background remover, cleanup failure surfacing"
+++

# Archived checkouts and the trash

What happens to a managed checkout after its last session is deleted: how Farhelm recognizes a directory it created, how
the checkout is archived into the trash under its root, the Trash dialog, permanent deletion and the background remover,
and how cleanup failures reach the user. Creating checkouts, spares and ownership limits are in the checkouts part;
consent for permanent deletion is in the destructive-consent part.

## Summary

**Directory identity**

- R-W0T59: Farhelm identifies directories it created by inode plus creation time, using the device number only where no
  creation time was recorded (R-WW17C, R-FE45V); no check against a recorded directory identity compares device numbers
  otherwise (mount-boundary checks, such as R-RXSFZ, are separate).
- R-WW17C: A checkout recorded and still observed without a creation time is unconfirmed: Delete releases it unarchived
  with a notice, the trash never deletes it, and its agent trust is the user's choice.
- R-FE45V: A checkout recorded before creation times were kept keeps the inode-and-device comparison, even if its
  filesystem now reports creation times.

**Archiving on Delete**

- R-QQ90R: Checkout ownership follows use: any session in the checkout or its canonical subdirectories holds a
  reference, including stopped, exited and errored ones.
- R-08S7B: Delete releases its reference; only the final reference moves the checkout into `.farhelm-trash` under its
  root, as basename plus timestamp with collision handling.
- R-FW38M: The archive move is a no-overwrite move: never recursive deletion or a cross-device copy fallback.
- R-QTFBG: A foreign object that replaced the recorded checkout path is left untouched.
- R-SGBA8: The UI calls the checkout archive "the trash".

**Legacy trash**

- R-C5CPK: Legacy trash in `farhelm-archived-working-copies` moves to `.farhelm-trash` before a root's trash is next
  used, including for roots reachable only later.
- R-Y3J8H: The legacy-trash move never replaces an existing `.farhelm-trash` or merges contents; when both exist, only
  the new one is used.
- R-JRF12: An older managed checkout overlapping the legacy trash blocks migration and is left untouched; the blocked
  trash operation is reported, records kept.
- R-3GHJ8: A session started inside old trash keeps its recorded path, so its Restart can fail after migration (known
  gap); permanent deletion still refuses that archive.

**The Trash control and dialog**

- R-Y1W84: The session list header places Trash, Templates and New in that order.
- R-G6BXJ: Trash shows an outline can when empty, and an open-lid can with a count when it holds checkouts on reachable
  hosts.
- R-QVWQ1: The Trash dialog groups archives newest first by host, showing repository, archive time, bounded disk usage
  and the directory to copy work out of.
- R-DNR1S: Unreachable hosts stay visible in Trash but cannot be checked or deleted; unmeasured rows say "Size unknown",
  and unknown sizes make totals say "Size unknown" when nothing was measured or explicitly partial when some sizes were
  measured.
- R-ADFJ2: Per-host and global trash delete ask once in place, naming hosts, count and size and warning of lost work;
  the question leaves out checkouts already being removed when it opens, and neither is available when nothing else is
  listed; global skips unreachable hosts and waits for every reachable one.
- R-XFFVE: Trash has no restore action and no automatic cleanup.
- R-HVZFM: A Trash row's Delete or Retry asks first in the host's section, names the checkout and host, warns that
  uncommitted or unpushed work will be permanently lost and starts on Cancel. The same guards apply as for bulk cleanup.
- R-WWGDW: The Trash dialog pins a header (title, total, close) and a footer (Close, then Delete all); phone widths
  stack footer actions as full-width rows.
- R-SD38R: The global confirmation sits in a bounded keyboard-scrollable region above the footer, focused on open;
  per-host ones stay in their section; cancelling or dismissing either returns focus to where it was before it opened
  (R-DK175).
- R-D9SQ8: Trash starts on footer Close. Tab visits header close, archive body, the global confirmation or refusal when
  present, then footer actions.

**Deleting from the trash**

- R-3Q9K1: Confirming a bulk trash delete closes the dialog and sends one request per host with frozen IDs; an entry's
  own Delete keeps the dialog open.
- R-548ED: On a host reporting accepted cleanup, the row stays marked removing until a later listing confirms it gone;
  older hosts keep their row-disappearance behavior.
- R-RDTK2: Close, header close and Escape stay available during a trash delete request.
- R-69JHM: A trash delete answers once the host has moved the folders aside, with per-entry results; removal continues
  as ordinary visible state and nothing waits on it.
- R-S3KCS: A trash delete on a host that does not answer within the usual wait gets a timeout reply while cleanup goes
  on; Trash then shows what it removes.
- R-1BFZ9: Trash deletes do not block other actions; the trash control prevents its own overlapping deletes; the listing
  is rechecked after deletes settle.
- R-WC0GZ: Trash refusals the helm reports stay visible on the next dialog opening, except that a notice for a delete
  that got no cleanup report goes once a later listing no longer has its checkouts (R-4D4AN); the trash button's tooltip
  says to open the trash to see why.
- R-4D4AN: A host's trash notices disappear when a successful host registry refresh confirms the host was removed, and
  one for a delete that got no cleanup report also once a later listing no longer has its checkouts (which listings can,
  and a known gap: R-77RVK); disconnection or a failed refresh does not acknowledge them.

**Freeing space**

- R-G5X23: While an accepted trash delete runs or a host reports freeing space, only the trash button's can turns upside
  down and bobs (static, still upside down, under Reduce Motion).
- R-HHXP7: The window rechecks only hosts that last reported active removal, every few seconds until they report
  completion, a failed read included, and idle hosts are not polled.
- R-P4KQX: A failed trash read keeps the last removal report instead of implying removal finished.

**The archive cue**

- R-Z7E2H: Only the client that issued a session Delete plays the archive cue, only when the host confirms a checkout
  moved, and never under reduced motion: the row's dashed outline flies into the trash, which then wiggles (known gap).

**Permanent cleanup on the host**

- R-3GKXF: Trash delete (single or bulk) is the permanent-cleanup exception and removes only recorded archives whose
  opened root and directory match their ownership evidence; a user's Delete in the session's own sandbox or container
  skips the trash.
- R-RXSFZ: Trash delete never follows symlinks or crosses mounts and refuses an archive holding a retained session's
  working folder (known gap: symlink retargeting).
- R-P2QSB: Missing or mismatched trash records can be discarded without touching a replacement folder; other failures
  are reported and stay retryable.
- R-HZTGF: Permanent cleanup moves each selected folder aside inside the trash directory and answers without waiting for
  recursive removal.
- R-VBMDN: The working-copy record stays until the files are gone, and Trash lists the folder while removal is queued or
  running, not as a recoverable archive.
- R-9X76K: One background remover per supervisor frees trash space sequentially without blocking launches, restarts or
  session Deletes.
- R-0W9JN: A restarted supervisor resumes accepted trash removals.
- R-M3446: A failed removal stays listed with reason, time and the folder's current path on its host, which can be
  copied. The reason names the file or folder that failed when known. Retry makes one more attempt through the same
  checks. There are no permission changes, other-user removals or timed retries.
- R-TQ0QR: The trash listing reports queued or running removal separately from a retained failure; older supervisors
  omit these facts and keep their old behavior.

**Cleanup failures**

- R-20W3N: A trash cleanup failure appears in the rail bell with host, checkout, last size, reason, time and, while
  unresolved and known from the host's current Trash listing, the folder's current path with a copy control; Retry now
  and Open Trash use the same confirmation, checks and dialog.
- R-C5M3Z: Retry acceptance alone never resolves a cleanup notice; a later successful listing must confirm the checkout
  is gone (which listings can: R-W86AT).

**Directories accepted for removal**

- R-3PB60: New sessions (including fresh checkouts rooted in the trash) cannot enter a directory accepted for removal or
  its unresolved original location, nor their canonical aliases.
- R-2RKBE: Startup preserves an accepted-for-removal directory that contains any retained session's working path instead
  of queuing its removal.

## Rules

### R-W0T59: How Farhelm recognizes its directories

Every check of such a directory against an identity recorded earlier follows this rule rather than comparing device
numbers.

Why: on supported setups (btrfs subvolumes, NFS, overlayfs, some device-mapper configurations) the device number can
change across an ordinary reboot or remount, so comparing it would permanently refuse the user's own folder, while inode
plus creation time still detects a folder replaced at the same path.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::a_changed_device_number_with_matching_birth_time_is_the_same_folder,
test:crates/farhelm-supervisor/src/working_copies.rs::a_different_birth_time_is_a_different_object,
test:crates/farhelm-supervisor/src/working_copies.rs::a_recreated_checkout_directory_is_a_different_object, review

### R-WW17C: Checkouts without a creation time are unconfirmed

This covers a checkout recorded without a creation time whose folder still reports none. Farhelm treats it as
unconfirmed: Delete releases it without archiving it, with the not-archived notice (R-74JV4); the trash never deletes it
permanently; and a new session started in it gets the agent trust the user opted into, as any directory the user chose
does, so Claude's trust entry is not removed when the checkout is archived.

Why: such a checkout cannot be told from a folder removed and re-cloned at the same path.

enforced_by: test:crates/farhelm-supervisor/src/working_copies.rs::a_checkout_without_any_creation_time_is_unconfirmed,
review

### R-FE45V: Checkouts recorded before creation times

enforced_by: review

### R-QQ90R: Ownership follows use

Ownership follows use, not the lifetime of the session that first requested the checkout. Ordinary sessions in a managed
directory or its canonical subdirectories also hold references, including references to managed ancestors.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::deleting_the_last_reference_archives_and_other_members_hold_the_directory,
review

### R-08S7B: The last reference archives the checkout

The archived checkout keeps its original basename plus a timestamp, with collision handling, inside `.farhelm-trash`
under its original root.

enforced_by: test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_happy_path_archives_once_and_journals,
test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_collision_appends_a_uuid_suffix_and_persists_it,
test:crates/farhelm-supervisor/src/service/teardown.rs::deleting_the_last_reference_archives_and_other_members_hold_the_directory

### R-FW38M: Archiving is a move

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_rejects_a_foreign_device_archive_root_when_two_filesystems_exist,
review

### R-QTFBG: A foreign replacement is left alone

The foreign object is neither archived nor removed.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_fails_closed_on_a_foreign_object_at_the_source,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_after_reopen_preserves_foreign_source_when_archive_destination_matches

### R-SGBA8: The archive is the trash

enforced_by: review

### R-C5CPK: Legacy trash moves to the new name

The move happens before that root's trash is next archived into, recovered, listed or deleted from.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_migrates_legacy_trash_before_adding_another_checkout,
test:crates/farhelm-supervisor/src/checkout_trash.rs::listing_migrates_legacy_trash_when_an_unreachable_root_returns,
test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_migrates_legacy_trash_before_removing_the_selected_archive

### R-Y3J8H: The legacy move never merges

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_leaves_a_second_legacy_namespace_untouched,
test:crates/farhelm-supervisor/src/working_copies.rs::migration_rename_errors_preserve_legacy_trash_and_leave_the_new_name_absent,
review

### R-JRF12: An overlapping checkout blocks migration

The blocked trash operation is reported rather than its records forgotten.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::blocked_legacy_migration_retains_the_archive_record_and_active_checkout

### R-3GHJ8: Sessions started inside old trash

The session keeps its recorded working-directory spelling. Permanent deletion still recognizes its reference and refuses
to delete that archive.

Known gap: restarting such a session can fail after the move.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::legacy_spelled_session_directories_protect_a_migrated_archive,
review

### R-Y1W84: The list header's order

enforced_by: test:crates/gui/farhelm-gui/src/trash/tests.rs::the_list_heading_places_trash_before_templates

### R-G6BXJ: The Trash control's can

enforced_by:
test:crates/gui/farhelm-gui/src/trash/tests.rs::the_can_is_outlined_when_empty_and_open_with_a_count_when_full,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::the_words_tell_waiting_from_failing

### R-QVWQ1: What the Trash dialog shows

The directory shown is where the user copies work out before cleanup.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::each_host_card_shows_its_archives_and_an_unreachable_host_offers_nothing,
review

### R-DNR1S: Unreachable hosts and partial totals

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::each_host_card_shows_its_archives_and_an_unreachable_host_offers_nothing,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::totals_qualify_unchecked_entries_and_partial_sizes,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::the_words_tell_waiting_from_failing

### R-ADFJ2: Per-host and global delete

The question names the confirmed hosts, the checkout count and size, and warns that uncommitted or unpushed work is
permanently lost. The global action skips unreachable hosts and waits until every reachable host can be read. Checkouts
already being removed when the question opens are left out of it, of its count and size, and of what it deletes. One
whose removal starts while the question is open stays in its frozen batch (R-3Q9K1). An action with nothing else to
delete is unavailable.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::the_confirmation_names_counts_size_and_hosts_and_warns,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::bulk_deletes_leave_out_what_is_already_being_removed,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_hosts_question_covers_only_what_is_not_already_being_removed,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::delete_all_waits_for_every_reachable_host,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_hosts_delete_all_asks_inside_its_card_and_deletes_only_there

### R-XFFVE: No restore and no automatic cleanup

enforced_by: review

### R-HVZFM: An entry's own delete

The button is unavailable under the same host-listing and operation guards as bulk cleanup. The answer covers only the
checkout named in the question (R-MSEN9). Cancelling leaves Trash open and sends nothing.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::an_entrys_delete_asks_and_keeps_its_row_until_a_listing_confirms_it_gone,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::an_entrys_delete_and_retry_cancel_on_enter_or_escape,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::an_entry_delete_selects_one_listed_checkout_only_under_the_hosts_guards

### R-WWGDW: The dialog's pinned header and footer

The pinned header keeps the title, total and a close control visible while the archive list scrolls.

enforced_by: review

### R-SD38R: Where the confirmations sit

The global confirmation's actions are brought into view and focused when it opens. Cancelling or dismissing an open
global or per-host confirmation (via Cancel, Close, the header's close, or Escape) returns focus to where it was before
the confirmation opened (R-DK175). A press that focuses no control (such as a macOS click on a button in this dialog,
which is not listed in R-K8WN2) is judged by where focus was as the press began; when that confirmation replaces an
already-open one while focus sits inside the replaced confirmation, the replaced confirmation's prior focus carries
forward (if focus had moved outside the open confirmation before the press, that new control becomes the prior focus).

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::page_keys_scroll_the_global_questions_region_from_its_focused_answer,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::cancelling_returns_focus_to_delete_all_while_it_is_unavailable,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::closing_a_question_returns_focus_at_once_to_an_entrys_paused_button,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::closing_a_question_returns_focus_to_a_host_button_that_did_not_ask,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_hosts_delete_all_asks_inside_its_card_and_deletes_only_there,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::under_the_macos_click_rule_cancelling_returns_focus_where_it_was_before_the_press,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::under_the_macos_click_rule_dismissing_a_question_returns_focus_where_it_was_before_the_press,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::under_the_macos_click_rule_a_replacing_question_keeps_where_focus_was_before_the_first,
review

### R-D9SQ8: Trash's focus order

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::opening_measures_each_reachable_host_and_starts_on_footer_close,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_local_refusal_can_be_read_from_the_keyboard, review

### R-3Q9K1: Bulk delete sends frozen batches

The hosts progress independently.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::delete_all_sends_one_frozen_delete_per_reachable_host,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_hosts_question_covers_only_what_is_not_already_being_removed,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::an_entrys_delete_asks_and_keeps_its_row_until_a_listing_confirms_it_gone

### R-548ED: Rows stay removing until a listing confirms

Older hosts are those that do not report accepted cleanup.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::an_accepted_delete_keeps_a_capable_hosts_row_removing_until_a_later_listing

### R-RDTK2: The dialog stays closable

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::closing_the_dialog_leaves_a_running_delete_to_finish, review

### R-69JHM: A trash delete does not wait for removal

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retirement_replies_while_removal_leaves_admission_and_browse_workers_free

### R-S3KCS: A slow host's trash delete

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_timed_out_delete_reads_nothing_until_the_trash_epoch_moves,
review

### R-1BFZ9: Trash deletes and other work

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_confirmation_while_another_trash_delete_runs_sends_nothing_and_says_why,
review

### R-WC0GZ: Refusals stay visible

enforced_by: test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_refused_delete_stays_visible_on_the_next_opening,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::the_summary_and_help_say_what_the_trash_holds_and_who_frees_space,
review

### R-4D4AN: What removes a host's trash notices

enforced_by:
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_readable_registry_that_drops_a_host_drops_its_notices,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_timed_out_delete_reads_nothing_until_the_trash_epoch_moves

### R-G5X23: The can bobs while space is freed

Its tooltip names the hosts freeing space.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/tests.rs::the_can_bobs_while_space_is_freed_and_stands_still_under_reduced_motion,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::the_help_names_every_connected_host_a_delete_runs_on, review

### R-HHXP7: Only removing hosts are rechecked

Only hosts whose last report says removal is active are rechecked, every few seconds, until a listing reports
completion; no poll runs for idle hosts. A failed read keeps the last removal report (R-P4KQX) and does not end the
rechecks: the window keeps asking every few seconds, so one failed read never leaves the can bobbing after the host has
finished.

Why: a brief network blip during one recheck must not leave a finished host shown as freeing space.

enforced_by:
test:crates/gui/farhelm-gui/src/trash/tests.rs::only_a_host_freeing_space_is_rechecked_until_it_reports_completion,
test:crates/gui/farhelm-gui/src/trash/tests.rs::a_failed_recheck_keeps_the_removal_report_and_the_rechecks_going

### R-P4KQX: A failed read keeps the removal report

enforced_by:
test:crates/gui/farhelm-gui/src/trash/tests.rs::a_failed_recheck_keeps_the_removal_report_and_the_rechecks_going, review

### R-Z7E2H: The archive cue

Only the client that issued a session Delete plays an archive cue, and only when the host confirms that a checkout
moved. The row's dashed outline flies into the trash, which then wiggles briefly; reduced motion skips the whole cue.

Known gap: the desktop app plays only the wiggle (`crates/gui/farhelm-gui/src/trash/cue.rs`); the outline's flight waits
for an overlay above the sidebar that only the layer manager may draw (R-MM3BQ).

enforced_by: test:crates/gui/farhelm-gui/src/trash/cue/tests.rs::a_confirmed_archive_from_this_window_wiggles_the_can,
test:crates/gui/farhelm-gui/src/trash/cue/tests.rs::nothing_but_a_confirmed_archive_wiggles,
test:crates/gui/farhelm-gui/src/trash/cue/tests.rs::reduced_motion_or_a_hidden_button_plays_nothing, review

### R-3GKXF: The permanent-cleanup exception

A confirmed trash delete permanently removes checkout content, for one checkout or a batch. So does a user's Delete of a
session in its own sandbox or container: its checkout, unless another session uses it, skips the trash (R-NZZMZ), as the
confirmation says (R-CGF1W). Deleting a whole sandbox or container destroys every checkout in it (R-0KDNY, R-TCVAF). A
Delete on an ordinary host, or by an agent in its own sandbox or container (R-G6MD5), uses the trash.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::listing_retains_a_replaced_archive_until_confirmed_deletion,
test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_refuses_symlink_archives_and_replaced_roots, review

### R-RXSFZ: No symlinks, no mounts, no live working folders

Known gap: this protection does not cover a working folder reached through a symlink the user retargets after launch.

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::confined_open_refuses_a_real_mount_boundary,
test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_preserves_unrecorded_neighbours_and_symlink_targets,
test:crates/farhelm-supervisor/src/checkout_trash.rs::deletion_refuses_a_session_inside_the_archive

### R-P2QSB: Discarding stale records

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::listing_counts_only_existing_recorded_archives_and_prunes_missing,
test:crates/farhelm-supervisor/src/checkout_trash.rs::listing_retains_a_replaced_archive_until_confirmed_deletion,
review

### R-HZTGF: Cleanup moves folders aside first

Beyond R-69JHM (the trash delete answers once the folders are moved aside): the move aside happens after the ownership
checks of R-3GKXF and R-RXSFZ, inside the same trash directory.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::retirement_hides_the_tree_but_retains_its_recovery_record,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retirement_replies_while_removal_leaves_admission_and_browse_workers_free

### R-VBMDN: Folders being removed stay listed

The folder's files may already be partly removed, so it is not an untouched archive to recover from.

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::retirement_hides_the_tree_but_retains_its_recovery_record,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::queued_snapshot_and_ended_worker_have_truthful_listing_states

### R-9X76K: One background remover

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::failed_removal_is_attempted_once_and_the_next_folder_still_finishes,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retirement_replies_while_removal_leaves_admission_and_browse_workers_free

### R-0W9JN: Removal survives a supervisor restart

enforced_by: test:crates/farhelm-supervisor/src/checkout_trash.rs::startup_resumes_both_sides_of_the_retirement_rename,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::startup_recovery_keeps_ownership_after_its_awaiter_disappears

### R-M3446: Failed removals and Retry

A failed removal keeps its folder and record listed with the reason and failure time. The reason names the failing entry
relative to the checkout's folder when the failure belongs to one, mount boundaries included (shortening a deep path
from the front so the final name and advice stay intact). The row shows the folder's current path on its host with a
copy control, because the folder can have a hidden `.rm:` name while removal is unfinished. **Retry** asks for one more
attempt through the same cleanup checks. Farhelm never changes permissions or removes files as another user, and a
running supervisor has no timed retry.

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::permission_failure_is_listed_and_explicit_retry_frees_the_folder,
test:crates/farhelm-supervisor/src/service/trash_remover.rs::retry_authority_is_bound_to_the_observed_failure, review

### R-TQ0QR: Removal state in the listing

enforced_by:
test:crates/farhelm-supervisor/src/service/trash_remover.rs::queued_snapshot_and_ended_worker_have_truthful_listing_states,
test:crates/farhelm-proto/src/lib.rs::checkout_trash_old_entries_default_and_stuck_entries_roundtrip

### R-20W3N: Cleanup failures in the bell

Beyond R-T8NVH (the trash cleanup notice in the notifications-notices part): the notice in the navigation rail's bell
carries the host, checkout, last known size, reason and failure time, and its **Retry now** and **Open Trash** actions
use the same confirmation, cleanup checks and Trash dialog. An unresolved notice also shows the folder's current path on
its host with a copy control whenever the host's current Trash listing supplies that checkout. Resolved notices and
notices for an unlisted or disconnected host omit the path.

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::a_retry_refusal_cannot_keep_a_stale_path_in_the_bell,
test:crates/farhelm-helm/src/notices.rs::repeated_failures_preserve_identity_read_state_and_known_size_across_reopen,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::a_failed_removal_offers_retry_through_the_same_delete, review

### R-C5M3Z: What resolves a cleanup notice

enforced_by:
test:crates/farhelm-helm/src/notices.rs::only_capable_authoritative_absence_resolves_and_reopens_without_realerting

### R-3PB60: No new sessions in a directory being removed

enforced_by: review

### R-2RKBE: Startup keeps directories a session still uses

enforced_by:
test:crates/farhelm-supervisor/src/checkout_trash.rs::startup_preserves_retained_session_paths_on_both_sides_of_retirement
