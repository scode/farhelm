# Managed checkouts: internals

Rules for changing managed checkouts and spares: lock order and the registry's durable steps, the archive journal, the
repository cache's generations and sweep, spare recovery records and namespace cleanup, the take, the background
scheduler, the guarded build and spare publication. The code lives in `crates/farhelm-supervisor/src/working_copies.rs`,
`crates/farhelm-supervisor/src/repo_cache.rs`, the `spare_*` files beside them and
`crates/farhelm-supervisor/src/service/spare_builder.rs`; their module docs carry the mechanism.

## Summary

**Registry and admission**

- R-79WVS: The supervisor store keeps the checkout registry, memberships, origin provenance and preparation snapshot
  beside session and intent state.
- R-4Z64N: Directory admission serializes allocation, membership insertion and last-reference teardown; intent locks are
  taken first; discovery uses its own subprocess budget rather than directory admission.
- R-596JH: A fresh checkout's plan is recorded before mkdir, and its filesystem identity before preparation is exposed.
- R-RG1YQ: Borrowers join every applicable canonical managed ancestor and never inherit the origin's preparation duty.

**The archive journal**

- R-ZK19R: Root identity is checked even before an apparently missing source is accepted, and archive entry points
  refuse overlapping active registry paths, startup included.

**The repository cache**

- R-VSHMY: The shim takes the preparation lock first, then a blocking flock on the permanent `<name>.lock`, and resolves
  the selected cache generation under that flock; both descriptors are close-on-exec.
- R-YWKBP: The cache fetch names the bare cache with `--git-dir`, so a `safe.bareRepository=explicit` policy stays in
  force (the visible command sequence in detail). Only direct launches add `--quiet` to the fetch.
- R-YJK2A: Command-line refspecs keep the cache to branches and tags and write no remote configuration.
- R-F9B9M: Only the clone disables commit-graph reads, a workaround for Git before 2.55.0 that can go once Git 2.55 is
  the minimum.
- R-HECCG: The cache lock is held through dissociation, after which its modification time records successful use; there
  is no timeout or fallback.
- R-P6FAG: If init or fetch fails in the selected cache, Farhelm retries once in a fresh generation and publishes it
  atomically before removing the old one.
- R-S861H: Each cache generation has its own path, so a Git child that outlives its owner's flock can reach only the
  cache it started on.
- R-ECH2D: A host with no selector, including a pre-upgrade cache at `<name>.git`, builds in a fresh path and keeps the
  old path until publication succeeds.
- R-CD385: Only background cleanup runs `git gc --auto` on the cache, and it leaves cache recovery to checkout
  preparation.
- R-47P4S: Startup and the single spare worker (daily and on request) sweep `<state_dir>/repo-cache/` off the async
  runtime, trying each permanent lock without waiting and skipping caches still in use. The daily sweep also skips
  repositories whose attempt has been pending for less than a day and keeps its own schedule across requested sweeps.
- R-PVFKG: Under the lock every sweep except the switch-off discard removes unselected generations, staged selector
  leftovers and legacy trash, identified by exact private names with canonical UUIDs.
- R-Y79FZ: Evicting a cache, whether unused for more than 30 days or cleared on request, clears and syncs its selector
  first, and moves a legacy cache out of its slot before deleting it.

**Spare records and namespace cleanup**

- R-PE2MX: Spare recovery uses a `<name>.spare.json` record beside the cache, holding namespace locations and identities
  and the intended or retained ready spare's identity, and nothing else.
- R-9D0NT: An old spare location stays recorded until this repository's ready slot and generated private names there are
  positively absent, except that preparation records a replaced namespace at the current root afresh (detail).
- R-BC1YA: The spare namespace's identity uses the working-copy registry's remount-tolerant rule.
- R-X6FRP: Cleanup opens the canonical checkout root without following a final symlink, confines lookups below it and
  verifies the opened namespace.
- R-3E8Q6: Namespace ownership authorizes recovery of only this repository's building, claimed and trash directories, at
  whatever identity they now have.
- R-NG5F5: Repository-name validation excludes the colon, so private spare names cannot match another repository's ready
  slot.
- R-NR0GV: Cleanup removes a ready slot only at its recorded identity, so cleanup alone never adopts a replaced spare.
- R-N9JB5: A take renames whatever occupies the ready slot into its claim without reading the recovery record. On
  refusal or failure before any move it tries to rename an opened claim to private trash for runtime cleanup. After a
  failed first move this requires a confirmed empty destination. Startup removes claims still left after the clone
  stage.
- R-6CTF7: Cleanup renames its target to a fresh trash name, verifies it, then removes it with the archive's confined
  remover; never by pathname, across links or across mounts. Each removal emits one completion event (fields in detail).
- R-VNXNX: The namespace is fsynced before the record forgets a removed ready identity or retires a location; a failed
  cleanup or barrier keeps the evidence, unless preparation then finds the namespace replaced (R-9D0NT).
- R-X4J3N: Startup collects launch, preparation and terminal evidence before the cache sweep, and keeps any claim that
  may still be live.
- R-RAZEW: Spare cleanup runs under the sweep's nonblocking repository lock and skips held locks. Startup and daily
  sweeps evict ready spares on the caches' 30-day observation, while a switch-off discard and an explicit clear evict
  them all.
- R-MYDGV: Missing ready content alone never lets the record forget a location that still has a claim; a cleanup failure
  keeps the record (exception: R-9D0NT). Neither it nor a failed preparation ends the attempt before cache maintenance.
- R-RX9VA: Record reads stop at 16 MiB and namespace scans at 100,000 iterator calls; exhausting either refuses cleanup
  and keeps the evidence.

**The take**

- R-KK22G: A take runs inside the durable `CloneStarted` stage and the preparation lock, and never reads the recovery
  record or takes the cache lock.
- R-JZFWY: The take's Git metadata queries are silent and bounded (4096 stdout bytes; one second, or ten for the check
  for files in the way); the fetch and merge have no timeout (known gap in detail).
- R-4W9RX: The shim claims a spare with one no-replace rename to a claim named from its own launch-status file, after
  checking the session against the spec.
- R-YDC3X: The take opens the namespace and the allocated destination below the canonical root without crossing links or
  mounts; the identity and emptiness checks stay.
- R-RAMW3: Branch, remote and upstream tracking ref are read from the claimed clone itself, including non-`origin`
  remotes.
- R-WM8AM: Gitfiles, bare repositories, redirected directories and leftover alternates refuse a take; hooks and filters
  stay. Changed or untracked files refuse it when the update would overwrite them (ignored files aside), not merely for
  being there.
- R-EEY1T: Before moving, the shim rechecks the destination's identity and emptiness and checks the claim's top-level
  entries for mount or filesystem crossings.
- R-HQY29: The shim moves `.git` first, then each other entry, with directory-relative no-replace renames, keeping the
  allocated folder itself.
- R-N5ZT0: After the move, the shim fast-forwards in the final folder, then runs the post-clone command and publishes
  Ready. For directly integrated agents, the merge uses `--quiet`.

**Scheduling background attempts**

- R-2N36C: Each physically accepted fresh managed-checkout launch registers one background attempt; reconciliation,
  replay and Restart do not.
- R-SPY06: One entry per repository coalesces work: a later same-policy create replaces a pending gate, and once work
  runs, same-policy triggers coalesce with no cancellation or trailing attempt. Turning spares off, changing the
  checkout root or a cache-clear request invalidates either phase. Either scope of `ClearCheckoutCaches` keeps the
  launch's clone gate and the cache maintenance it is owed.
- R-2JKFH: Successful publication retires its entry under the final rename gate; a create arriving during the old
  cleanup can register the next attempt, which that cleanup keeps.
- R-7Y8AV: One worker owned by the server runs a host's attempts serially; clone, cache waits and record fsync stay off
  the ticker and the create admission path.
- R-HAR01: Runtime cache admission probes the lock without blocking, with stop and policy cancellation and a ten-minute
  deadline, and never leaves a blocking waiter holding supervisor ownership.
- R-EH7G0: An attempt waits on the launch's durable preparation state; only post-clone states authorize it, and a
  pre-clone refusal consumes it harmlessly.
- R-9QEWR: With spares off, a launch's own cleanup waits for the same clone-stage evidence before taking the cache lock.
  The discard sent when the switch goes off waits for no launch and skips busy repositories.
- R-2RM31: Runtime discard protects every claimed name and keeps locations holding claims; only startup does exact
  claim-liveness cleanup.

**The guarded build**

- R-TTN2M: The worker persists the namespace identity before creating a strictly named private building folder.
- R-H1V4Z: The build runs `internal build-spare-guard` in a new session at nice 10 with an owner pipe; the guard watches
  for owner EOF and a ten-minute deadline.
- R-EEYW6: Session credentials, markers and reporter authority are scrubbed before the build's login shell; an ambient
  `TMUX` and `TMUX_PANE` survive the rc files but are removed before Git.
- R-B5V07: The worker that starts the guard puts the current GitHub token and its Git settings (R-AJ5AV) into only the
  guard's environment, before the login shell; the persisted `BuildSpec` holds no secret.
- R-W6W7S: A background spare build fetches with foreground cleanup settings so cleanup finishes inside the cache lock;
  the clone never runs cleanup.
- R-YP1CQ: With spares off, a spare already ready or a failed preparation, an attempt only runs `gc --auto` on the
  cache. After a failed build it runs that once in the time left, unless cancelled, and publishes nothing. With no cache
  on disk the cache-only pass succeeds without running Git.
- R-DJWKX: Both modes take the cache flock inside the helper after login startup; the supervisor never holds it around
  the login shell.
- R-HZE9X: A build starts only with an empty ready slot; right after taking the flock and before any Git, a clone helper
  verifies the expected building identity without recreating a missing target.
- R-408BM: Publication needs a fresh 0600 receipt that the guard promotes after the helper's successful direct shell
  exit; an rc file exiting 0 cannot produce completion.
- R-Z2AEG: The guard SIGKILLs its own process group on every outcome; the parent keeps the pipe writer outside Tokio's
  `Child.stdin`.
- R-HTRKB: Parent output is capped at 1 MiB per stream and the run at ten minutes; only `Exited(SIGKILL)` plus a fresh
  promoted true receipt authorizes publication.

**Publishing a spare**

- R-3JS56: Before publishing, the worker durably records the intended ready identity; only the final current-token check
  and the identity-checked no-replace rename serialize with registration.
- R-JYYEB: Spares turned off during the record fsync reject publication, off after the rename schedules discard, and an
  occupied ready slot is never overwritten.
- R-A8B1N: The live supervisor has one worker, which alone publishes; the guard requests termination of ordinary
  same-group descendants and the parent reaps its direct child.

## Rules

### R-79WVS: One store for checkouts and sessions

enforced_by: review

### R-4Z64N: Lock order and admission

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_delete_waits_for_a_create_holding_directory_admission_and_counts_it,
review

### R-596JH: Plan before mkdir

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::parent_fsync_failure_after_mkdir_retains_planned_evidence,
test:crates/farhelm-supervisor/src/service/core.rs::identity_write_failure_after_mkdir_retains_planned_evidence

### R-RG1YQ: Borrowers

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::interrupted_borrower_retries_without_checkout_preparation,
test:crates/farhelm-supervisor/src/service/core.rs::checkout_restart_requires_ready_only_for_origin, review

### R-ZK19R: Archive paths check their root

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::archive_paths_refuse_replaced_roots_before_any_mutation,
test:crates/farhelm-supervisor/src/working_copies.rs::missing_source_retirement_requires_the_recorded_root,
test:crates/farhelm-supervisor/src/service/teardown.rs::startup_archive_recovery_preserves_overlapping_registry_evidence

### R-VSHMY: Cache lock order

The lock file is the permanent sibling of the cache path. Close-on-exec keeps Git and hook children from inheriting
either lock. `<name>.git:current` holds the UUID of the selected bare cache directory, `<name>.git:gen-<uuid>`.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d4_no_preparation_child_inherits_the_flock,
test:crates/farhelm-supervisor/src/launch.rs::concurrent_checkouts_serialize_cache_fetch_and_copy

### R-YWKBP: The fetch names the bare cache

The visible clone stage runs, in the session terminal (R-NNCYK):

```text
git init --bare -q <cache>
git -c gc.auto=0 -c maintenance.auto=false --git-dir <cache> fetch --prune <https url> '+refs/heads/*:refs/heads/*' '+refs/tags/*:refs/tags/*'
git -c core.commitGraph=false -c gc.auto=0 -c maintenance.auto=false clone --reference <cache> --dissociate -- <https url> <cwd>
```

For a directly integrated agent the fetch also passes `--quiet`, so the names of branches and tags don't clutter startup
notices (R-8SQ2T, R-20EX4). Git's errors still print. A background spare build's fetch does not change (R-W6W7S).

enforced_by:
test:crates/farhelm/tests/spare_builder.rs::spare_builder_cli_real_clone_scrubs_after_login_and_dissociates,
test:crates/farhelm-supervisor/src/launch.rs::direct_cache_fetch_is_quiet,
test:crates/farhelm-supervisor/src/launch.rs::d2_real_git_prepares_checkout_with_explicit_bare_policy,
test:crates/farhelm-supervisor/src/launch.rs::d1_fake_git_hook_agent_run_in_order_with_exact_argv

### R-YJK2A: The cache holds only branches and tags

enforced_by: review

### R-F9B9M: The commit-graph workaround

The clone alone passes `-c core.commitGraph=false`; the upstream fix is Git commit `3d8e4004c6`.

Why: Git before 2.55.0 can lose a cached commit's tree during dissociation.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d2_real_git_clones_with_a_commit_graph_in_the_cache

### R-HECCG: The cache lock spans the clone

The lock file's modification time is the eviction clock.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::concurrent_checkouts_serialize_cache_fetch_and_copy, review

### R-P6FAG: Rebuilding a broken cache

Git manages its own locks inside the bare cache. The new selector is published atomically and its parent directory
synced before the previous generation is removed. A failed rebuild leaves the previous selection in place.

enforced_by: review

### R-S861H: A path per cache generation

Why: a Git child can survive its owner's abrupt termination and reopen an absolute filename after Farhelm's flock is
released.

enforced_by: review

### R-ECH2D: Moving off the legacy cache path

enforced_by: test:crates/farhelm-supervisor/src/repo_cache.rs::legacy_cache_is_retained_until_migration_succeeds

### R-CD385: Who runs `gc --auto`

Before migration the legacy path is the one consolidated.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::consolidation_core_locks_cache_and_preserves_checkout_use,
review

### R-47P4S: Startup, daily and requested cache sweeps

At startup, a cache still in use belongs to a shim that survived a supervisor restart. At runtime it can also belong to
a live clone. The daily sweep runs between attempts about 24 hours after startup or the last daily sweep, counting only
time the machine is awake. It also skips repositories whose attempt has been pending for less than a day, since a launch
stopped during its clone never settles its attempt. A clone that takes longer is still protected by its lock or claim.
Requested sweeps leave that schedule alone.

enforced_by: test:crates/farhelm-supervisor/src/repo_cache.rs::locked_cache_is_retained_until_guard_ends,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_daily_sweep_skips_pending_repositories,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_daily_sweep_stops_waiting_for_an_old_attempt

### R-PVFKG: What the sweep removes

The legacy trash is `<name>.git.trash`. The exact private names keep interrupted work from overlapping valid repository
names. A malformed selector leaves the affected generations in place for diagnosis. The sweep unlinks obsolete files and
symlinks and recursively removes real directories. A switch-off discard touches only the spare namespace (R-2RM31) and
its recovery record.

enforced_by: test:crates/farhelm-supervisor/src/repo_cache.rs::sweep_reclaims_only_unselected_owned_paths,
test:crates/farhelm-supervisor/src/repo_cache.rs::runtime_sweep_preserves_cache_generations_on_discard,
test:crates/farhelm-supervisor/src/repo_cache.rs::sweep_keeps_repo_generations_when_its_selector_is_malformed,
test:crates/farhelm-supervisor/src/repo_cache.rs::leftover_trash_symlink_is_unlinked_without_visiting_its_target

### R-Y79FZ: Cache eviction order

Beyond R-V7A8S.

enforced_by: test:crates/farhelm-supervisor/src/repo_cache.rs::stale_cache_is_removed_but_lock_survives,
test:crates/farhelm/tests/e2e/github_checkouts.rs::clearing_both_cached_copies_allows_a_fresh_checkout,
test:crates/farhelm-supervisor/src/repo_cache.rs::fresh_cache_is_retained, review

### R-PE2MX: The spare recovery record

A namespace is the owner directory `<checkout root>/.farhelm-spares/<owner>`. The record holds the outstanding namespace
locations and their directory identities, plus the identity of the intended or retained ready spare; it holds no Git
facts, credentials, durable build status or per-tree journal.

enforced_by: review

### R-9D0NT: Old spare locations

This holds even after a create selects another checkout root, and while an old root can't be opened, for example because
it was removed.

When the owner directory at the current root was removed and created again, preparation records the new one's identity
in place of the old and forgets the old ready checkout (R-AT4SS). An occupied ready slot there is still refused, and the
record is then left as it was.

enforced_by: test:crates/farhelm-supervisor/src/service/spare_builder.rs::a_missing_old_root_does_not_stop_the_attempt,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::a_replaced_namespace_at_the_current_root_is_recorded_afresh,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::old_root_is_remembered_until_its_live_claim_is_gone

### R-BC1YA: The namespace's identity

Beyond R-W0T59.

enforced_by: review

### R-X6FRP: Confined namespace lookups

enforced_by:
test:crates/farhelm-supervisor/src/spare_checkouts.rs::reserved_ancestor_symlink_is_refused_even_with_matching_namespace_identity,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::replaced_namespace_and_invalid_record_paths_are_retained

### R-3E8Q6: What namespace ownership authorizes

The directories are `.<name>:building-<uuid>`, `.<name>:claimed-<session uuid>-<generation>` and `.<name>:trash-<uuid>`,
including those of a builder interrupted before recording a per-tree identity. A building directory the builder refused
to publish because it was replaced is still removed. Unknown names and other repositories' entries are left alone.

enforced_by:
test:crates/farhelm-supervisor/src/spare_checkouts.rs::generated_orphans_are_cleaned_without_adopting_unknown_names

### R-NG5F5: Private names never collide with ready slots

enforced_by: test:crates/farhelm-supervisor/src/spare_checkouts.rs::private_names_are_strict_and_repository_scoped,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::generated_names_preserve_other_repository_ready_slots

### R-NR0GV: Cleanup never adopts a replaced spare

enforced_by: test:crates/farhelm-supervisor/src/spare_checkouts.rs::replaced_ready_spare_is_not_adopted

### R-N9JB5: The take and claimed leftovers

Taking whatever occupies the slot and removing leftover claims (R-348NA) both follow from anything inside
`.farhelm-spares` that Farhelm did not put there being out of band (R-AT4SS).

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_plain_file_stays_claimed,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_deleted_branch_falls_back_to_real_clone, review

### R-6CTF7: Confined spare removal

Beyond R-RAE6N: the rename to the trash name refuses to replace anything, and the remover works from opened handles.

Each selected spare removal emits one info completion event with its repository, original name, namespace path, outcome,
total and removal times in milliseconds, and counts of files and directories actually removed, including partial counts
after a failure.

enforced_by: test:crates/farhelm-supervisor/src/spare_checkouts.rs::confined_spare_removal_keeps_mount_contents,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::discard_logs_original_spare_name_and_counts, review

### R-VNXNX: The namespace barrier

A failed cleanup or barrier keeps the original identity and location, even when the removal itself completed. An
absence-only retry still needs the namespace barrier before it retires the evidence. The one exception is a namespace
replaced at the current root, which preparation records afresh (R-9D0NT).

enforced_by:
test:crates/farhelm-supervisor/src/spare_checkouts.rs::a_replaced_namespace_at_the_current_root_is_recorded_afresh,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::namespace_sync_failure_retains_original_evidence_until_durable_retry

### R-X4J3N: Startup keeps possibly live claims

Beyond R-348NA: the evidence is exact launch generations, preparation states and agent terminals. A live `NotStarted`
preparation that can begin cloning after the sample is kept. Failed or uncertain liveness observations keep possible
claims rather than inferring abandonment.

enforced_by: test:crates/farhelm-supervisor/src/spare_checkouts.rs::live_claim_survives_but_dead_generation_is_cleaned,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::uncertain_liveness_retains_claims_without_retaining_orphan_builds,
test:crates/farhelm-supervisor/src/service/core.rs::spare_claim_cleanup_requires_exact_clone_and_owned_terminal_evidence

### R-RAZEW: Spare cleanup shares the cache sweep

Beyond R-348NA.

enforced_by: test:crates/farhelm-supervisor/src/spare_checkouts.rs::held_cache_lock_skips_all_spare_cleanup,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::runtime_sweeps_skip_locks_and_protect_every_claim,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::daily_sweep_skips_pending_and_uses_the_cache_clock,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::cache_eviction_and_spare_retention_share_the_same_observation

### R-MYDGV: A surviving claim keeps its location

A cleanup failure is logged, at the current checkout root as well as at an old one, and the attempt goes on. Preparation
makes its own checks of the current root. When it refuses or the root cannot be verified, the failure is logged and the
attempt only consolidates the cache (R-YP1CQ).

A folder that can't be removed, for example because it is nested too deeply (R-93NKP) or holds write-protected folders,
doesn't stop the cleanup of the others. Each later cleanup tries it again.

Known gap, an exception to R-CH45P: folders that can't be removed add up (R-RAE6N).

enforced_by:
test:crates/farhelm-supervisor/src/spare_checkouts.rs::undeletable_leftovers_stop_neither_the_cleanup_nor_the_next_build,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::a_missing_old_root_does_not_stop_the_attempt,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_missing_root_keeps_the_cache_attempt,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::failed_spare_still_consolidates_once_without_publishing,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::old_root_is_remembered_until_its_live_claim_is_gone

### R-RX9VA: Cleanup bounds

The scan limit includes the call that proves the end of the directory. Neither limit truncates the record or silently
forgets old locations.

enforced_by:
test:crates/farhelm-supervisor/src/spare_checkouts.rs::oversized_record_and_incomplete_namespace_scan_fail_closed

### R-KK22G: Where a take runs

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_unchanged_avoids_cache_and_preserves_identity,
review

### R-JZFWY: Bounded metadata queries

The queries run with stdin closed and stderr discarded, and the existing bounded process-group runner owns kill and
reap. The actual fetch and merge inherit the terminal.

The check for files in the way (R-WM8AM) gets ten seconds because it reads the whole file list on every take; under one
second, large repositories would never use their ready checkout.

Known gap: the ancestry check (R-8DTSD) walks the newly fetched history within one second, so on a very large fetch it
can time out and decline to an ordinary clone after the fetch. The check for files in the way can do the same on an
extremely large repository, a very slow disk or with a slow clean filter.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_bounded_queries_decline_and_reap,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_keeps_hook_changes_the_update_does_not_touch

### R-4W9RX: Claiming a spare

The claim's session and generation come from the actual launch-status filename.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_concurrent_launches_have_one_winner

### R-YDC3X: Opening the take's directories

The destination is the allocated direct child of the checkout root; its current device/inode check and empty-directory
check remain mandatory.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_unsafe_destination_fails_before_claim

### R-RAMW3: Git facts come from the clone

enforced_by: review

### R-WM8AM: Refusals before the move

Beyond R-KTMR7: these are refusals of the take, not metadata the shim rewrites.

After the fetch and before the move, Git itself says whether the update would overwrite anything, through a dry run of
the fast-forward's two-tree update: `git -c core.fsmonitor= read-tree -n -m -u HEAD <full tracking ref>`. Any other
answer than success, a timeout included, refuses the take. That can also refuse a file that only looks changed to Git,
which costs an ordinary clone. An ignored file in the way need not refuse the take; the fast-forward then replaces it.

To compare a changed file, Git may run its clean filter in the claimed folder. The check runs no smudge filter or hook
there, nor a program set as `core.fsmonitor`.

Why: after the move the fast-forward would fail on such a file, when an ordinary clone is no longer possible.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_files_in_the_way_fall_back_to_real_clone,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_keeps_hook_changes_the_update_does_not_touch,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_refuses_unsupported_git_layouts_before_fetch

### R-EEY1T: Checks before the move

The preflight covers all raw top-level entries of the claim.

enforced_by: review

### R-HQY29: How the content moves

Beyond R-P0G71.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_unchanged_avoids_cache_and_preserves_identity

### R-N5ZT0: The final fast-forward

Beyond R-N2WX2: the shim runs
`git -c gc.auto=0 -c maintenance.auto=false merge --ff-only --no-verify-signatures <full tracking ref>` in the final
allocated folder. Interrupted or failed preparations stay non-restartable under the existing preparation state rule.

For a directly integrated agent the merge also passes `--quiet`, so its diffstat does not clutter startup notices
(R-P0G71). Git's errors still print.

A user's `merge.verifySignatures` setting is therefore not applied to this step. It completes a clone, and an ordinary
clone doesn't apply that setting either.

Why: so changed-file filters and `post-merge` see the final path.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::direct_spare_update_is_quiet,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_ignores_the_merge_signature_setting,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_updates_refs_filters_and_hooks_in_final_folder,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_final_merge_failure_retains_checkout_and_refuses_restart

### R-2N36C: Which launches register an attempt

Beyond R-4PYXC: the attempt carries the launch's frozen root, shell and switch. A pending recovery that actually creates
a terminal registers one too. Reconciling an already existing terminal, replaying an accepted key, and Restart do not.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_frozen_gate_replay_and_restart_keep_later_policy

### R-SPY06: Coalescing per repository

Beyond R-EXM5Q, a pending gate here is the pending clone gate and token. A `ClearCheckoutCaches` request of either scope
also invalidates every entry. Each becomes cache-only work with a new token, which cancels a running attempt without
publishing and keeps the consolidation its launch is owed (R-PY7ND).

enforced_by:
test:crates/farhelm-supervisor/src/service/spare_builder.rs::coalescing_preserves_one_attempt_and_replaces_changed_policy_gate,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_clear_cancels_running_and_pending_builds,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::pending_same_policy_replaces_gate_before_atomic_claim

### R-2JKFH: Replenishment after publication

The old cleanup keeps a new same-policy entry and its ready slot. This is replenishment after a new create, not a retry
after failure.

enforced_by:
test:crates/farhelm-supervisor/src/service/spare_builder.rs::create_after_publication_owes_replacement_before_old_cleanup

### R-7Y8AV: One serial worker

Beyond R-4PYXC: the ticker only wakes the worker.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_worker_serializes_repositories_and_scrubs_spawn

### R-HAR01: Runtime cache admission

Runtime admission opens the existing permanent lock; its deadline is the same ten-minute attempt deadline as login and
Git. Post-attempt cleanup tries that lock once. If the cache is busy, the worker keeps and logs its ownership evidence
for a later cleanup instead of adding another owed attempt.

enforced_by:
test:crates/farhelm-supervisor/src/service/spare_builder.rs::held_cache_admission_cancels_without_a_blocking_waiter,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::held_cache_admission_obeys_attempt_deadline,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::held_cache_cleanup_retains_record_and_building

### R-EH7G0: The attempt's clone gate

Beyond R-4PYXC: the gate reads the exact accepted origin, session and generation and the durable preparation state.
`NotStarted` and `CloneStarted` wait. A missing, corrupt, stale or terminal pre-clone refusal consumes the attempt
without poisoning a later create. `HookStarted`, `Ready`, a post-clone failure and `Failed` at clone authorize one
attempt.

Why: by then the visible clone command has returned and released its cache lock.

enforced_by:
test:crates/farhelm-supervisor/src/service/spare_builder.rs::clone_gate_includes_failed_clone_without_promoting_other_failures,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_unknown_and_stale_gates_allow_a_later_valid_create

### R-9QEWR: Cleanup with spares off

Beyond R-9D6XX, the cleanup discards the repository's spares. A repository skipped as busy is cleaned up by its launch's
own attempt if this supervisor registered one. Otherwise its spare goes with R-9D6XX's later discards.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_disabled_spares_wait_for_clone_before_cleanup,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::runtime_sweeps_skip_locks_and_protect_every_claim

### R-2RM31: Runtime discard

Beyond R-348NA, runtime discard (after a launch, daily, on switch-off and on an explicit clear) removes verified ready
objects its policy no longer keeps, and building and trash objects, through the same confined remover and namespace
barrier. It leaves every claimed name for startup.

enforced_by: test:crates/farhelm-supervisor/src/spare_checkouts.rs::runtime_discard_keeps_all_claims_for_startup,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::runtime_sweeps_skip_locks_and_protect_every_claim,
test:crates/farhelm/tests/e2e/github_checkouts.rs::declined_spares_are_removed_after_concurrent_launches_and_failed_clones

### R-TTN2M: Identity before the building folder

The identity goes in the recovery record (R-PE2MX).

enforced_by: review

### R-H1V4Z: Starting the guarded build

Beyond R-7PAXE: the worker starts its exact binary's guard before login initialization, with the owner pipe as the
guard's retained stdin. The guard verifies it leads its session and process group, starts the OS owner-EOF and
ten-minute deadline watches, then runs the frozen user's shell with `-l -i -c` and null stdin, execing
`internal build-spare`.

enforced_by: test:crates/farhelm/tests/spare_builder.rs::spare_builder_guard_refuses_undetached_invocation,
test:crates/farhelm/tests/spare_builder.rs::spare_builder_guard_deadline_precedes_clone_and_kills_rc_descendants

### R-EEYW6: The build's environment

A visible launch's terminal host child never gets `TMUX` or `TMUX_PANE`; a supervisor started inside the user's tmux has
them, and the build keeps them through the rc files only.

enforced_by: test:crates/farhelm/tests/spare_builder.rs::spare_builder_cli_real_clone_scrubs_after_login_and_dissociates

### R-B5V07: The build's GitHub token

The token file is the same current file a visible launch reads.

enforced_by: test:crates/farhelm/tests/e2e/github_checkouts.rs::a_host_checkout_clone_receives_the_managed_github_token,
review

### R-W6W7S: Cleanup during a spare build

Beyond R-3FFNQ: the shared synchronous cache core takes an explicit cleanup policy. Visible launches disable cleanup
(R-PY7ND). Background spare builds keep `gc.autoDetach=false`, `maintenance.autoDetach=false` and `gc.autoPackLimit=10`
on their cache fetch, so Git consolidates accumulated packs sooner and finishes before the cache lock is released. When
no spare is needed, or preparing or building one fails, the attempt consolidates the cache on its own (R-YP1CQ).

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::d2_real_git_consolidates_accumulated_cache_packs,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::failed_spare_still_consolidates_once_without_publishing

### R-YP1CQ: Cache-only attempts

Beyond R-4PYXC: the command is
`git -c gc.autoDetach=false -c maintenance.autoDetach=false -c gc.autoPackLimit=10 --git-dir <cache> gc --auto`, with no
fetch or clone. Cache-only work never marks the cache as used by a checkout and does not change the eviction policy.

A fallback pass never authorizes publishing the failed building folder. A repository with no cache on disk has nothing
to consolidate, which is success.

enforced_by: test:crates/farhelm/tests/spare_builder.rs::spare_builder_cache_only_uses_guarded_login_and_no_checkout,
test:crates/farhelm/tests/spare_builder.rs::spare_builder_cache_only_succeeds_without_a_cache,
test:crates/farhelm/tests/spare_builder.rs::spare_builder_cache_only_failure_has_no_completion,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::failed_spare_still_consolidates_once_without_publishing,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::cache_pass_respects_stop_policy_and_deadline,
test:crates/farhelm-supervisor/src/launch.rs::consolidation_core_locks_cache_and_preserves_checkout_use

### R-DJWKX: Where the cache flock is taken

The supervisor's separate preparation and cleanup critical sections never hold the cache lock around the login shell.

enforced_by: review

### R-HZE9X: A late helper cannot undo startup removal

Why: startup removal under the same lock then cannot be undone by a delayed clone helper whose rc files finished later.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::clone_core_verifies_target_under_cache_lock_before_any_git,
test:crates/farhelm/tests/spare_builder.rs::spare_builder_late_helper_refuses_removed_or_replaced_target

### R-408BM: The completion receipt

After a successful clone or cache-only consolidation, the helper publishes a fresh private 0600 bool receipt. Only a
successful direct shell exit lets the guard promote it, by a collision-refusing hard link, to the final completion name.

enforced_by: test:crates/farhelm/tests/spare_builder.rs::spare_builder_rc_exit_zero_has_no_helper_receipt,
test:crates/farhelm-supervisor/src/spare_build.rs::completion_marker_cannot_override_outer_refusal_or_another_run

### R-Z2AEG: The guard ends its process group

The guard also kills the group on owner-pipe EOF or read error, and on the deadline.

Why: Tokio's `Child` wait would otherwise close stdin.

enforced_by:
test:crates/farhelm/tests/spare_builder.rs::spare_builder_owner_sigkill_retires_guard_without_writer_inheritance,
test:crates/farhelm/tests/spare_builder.rs::spare_builder_tether_survives_wait_after_output_closes

### R-HTRKB: What authorizes publication

Timeout, overflow and I/O refusal stay failures. Reaping the direct child comes before private spec, receipt and result
cleanup.

enforced_by:
test:crates/farhelm/tests/spare_builder.rs::spare_builder_completed_clone_retires_held_and_closed_pipe_descendants,
review

### R-3JS56: Recording before publishing

The worker prepares opened handles outside the short policy gate; the namespace fsync follows outside the gate too.

enforced_by:
test:crates/farhelm-supervisor/src/spare_checkouts.rs::producer_records_before_publication_and_skips_occupied_slot

### R-JYYEB: Turning spares off around publication

Beyond R-9D6XX and R-BWWFN.

enforced_by: test:crates/farhelm-supervisor/src/service/spare_builder.rs::publication_rechecks_off_after_record_fsync,
test:crates/farhelm-supervisor/src/service/spare_builder.rs::off_after_publication_discards_recorded_ready,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::producer_records_before_publication_and_skips_occupied_slot

### R-A8B1N: One publisher

The cache lock and expected-target check (R-HZE9X) supply the filesystem ordering.

enforced_by: review
