+++
summary = "Managed checkouts and spares: registry and admission (intent lock then directory), plan before mkdir, archive on Delete that never fails Delete, membership for browse, the host-local repo cache; spare recovery records, guarded background builds, publication on a promoted receipt, take by no-replace renames with fallback to clone."
depends = ["crates/farhelm-common","crates/farhelm-proto","crates/farhelm-supervisor/src/checkouts/trash","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/store"]
exports = ["crates/farhelm-supervisor/src/checkouts/trash"]
implements = ["checkouts","sessions-delete","checkouts-trash","host-operation-waits"]
implements_rules = ["R-AJ5AV"]

[[owns]]
path = "crates/farhelm-supervisor/src/repo_cache.rs"
tag = "move"
reason = "host-local repo cache used by clone and spares; to src/checkouts/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/spare_builder.rs"
tag = "move"
reason = "(from spares) the per-repo spare scheduler; to src/checkouts/spares/ once it no longer needs super::core::Supervisor"

[[owns]]
path = "crates/farhelm-supervisor/src/spare_build.rs"
tag = "move"
reason = "(from spares) guarded spare build entry points (CLI re-export); to src/checkouts/spares/"

[[owns]]
path = "crates/farhelm-supervisor/src/spare_checkouts.rs"
tag = "move"
reason = "(from spares) spare records, namespace ownership, publication; to src/checkouts/spares/"

[[owns]]
path = "crates/farhelm-supervisor/src/spare_take.rs"
tag = "move"
reason = "(from spares) taking a spare into a new checkout; to src/checkouts/spares/"

[[owns]]
path = "crates/farhelm-supervisor/src/working_copies.rs"
tag = "move"
reason = "managed checkout registry, admission and archive; to src/checkouts/"

[[owns]]
path = "crates/farhelm/tests/spare_builder.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "managed checkouts and spares merged into one module (about 34 consumer rules on admission, archive, cache and spares); splitting spares out is a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "34 rule summaries come to 5.7 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 60 ordering and recovery rules across the registry, cache, spare records, take, scheduler and guarded build; splitting spares out is a module redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "62 rule summaries come to 9.8 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Managed checkouts

What the rest of the supervisor, the helm and users can rely on from managed checkouts and spares: what survives a
failed create, how Delete's archive move behaves, what the membership answer for the launcher means, what the host-local
repository cache promises, and what a spare take or a background build may and may not do. The product rules are in the
checkouts, sessions-delete and checkouts-trash parts; the rules here add the supervisor's side.

## Summary

**Registry and admission**

- R-GQ3YZ: A failure after a checkout is allocated atomically keeps an error session and its membership, so the only
  deletion handle is never lost.
- R-WYDPA: If a checkout's identity capture never committed, Delete retires the plan without adopting or moving the path
  and names that path in its diagnostic.
- R-HBDE5: Directory admission orders same-path creates against the archive move: a new reference commits before the
  Delete, or sees the directory as unavailable.
- R-1PNW8: Both `.farhelm-spares` and the archive directory `.farhelm-trash` are occupied names in a checkout root.
- R-37AVQ: Validated checkout destinations travel separately from cwd requests; only full-authority callers may preview,
  discover or create them, and restricted session clients cannot supply helm-owned configuration.
- R-GMX37: Shared proto validation builds the only HTTPS GitHub URL and validates naming; the supervisor validates again
  at admission.

**Checkout roots**

- R-R10CQ: A missing root resolves from its deepest existing directory ancestor plus only normal missing components;
  unresolved parents, dangling links and non-directory ancestors refuse.
- R-ZXVMG: A missing root has no filesystem occupancy, but preview still reserves the archive name; naming scans refuse
  incomplete results after 100,000 entries.
- R-JRGQJ: Create verifies the preview binding, creates the canonical root with the ordinary umask, re-resolves the
  configured spelling and requires the same canonical path (accepted gap in detail).

**Membership for the launcher**

- R-QRM58: `BrowseDirectory`'s `membership_only` mode skips child enumeration and the printable-label restriction, and
  its reply carries a required `managed_checkout` boolean.
- R-79819: Managed-checkout membership is reported only from allocated registry ancestors whose recorded directory
  identity still matches.
- R-66QX4: The membership answer is advisory and uses the canonical directory; ordinary create admission still validates
  the directory at launch.

**Delete's archive move**

- R-02QYE: Last-reference Delete journals the source identity and destination before one no-replace rename; parent
  fsyncs precede journal retirement and atomic metadata settlement.
- R-JT6BN: A rename the filesystem refuses outright rolls the journal back and leaves the checkout in place with a
  notice; any other rename error keeps the journal.
- R-WW20Z: Archive recovery accepts a matching already-moved destination but never adopts a foreign object at the
  source, and never falls back to copying or deleting.
- R-Y3B0X: After teardown and final retirement, Delete removes the private preparation lock and state files best effort;
  a leftover can never authorize another move.

**The repository cache**

- R-B2RTE: Each host keeps its repository cache under its own state directory, keyed by the lowercased owner and name;
  the path is not part of request fingerprints.
- R-C4TX6: A launch spec written before the cache existed refuses to start the clone stage; a restart of a Ready
  preparation needs no cache path.
- R-NNCYK: The cache commands run in the session terminal with the launch markers, environment scrubbing and
  `GIT_TERMINAL_PROMPT=1`; for a directly integrated agent they run in its agent host's child, their output shown as
  notices, with `GIT_TERMINAL_PROMPT=0` (detail). When the cache lock is held, a launch's own preparation first prints
  and flushes one line naming the repository without guessing who holds the lock, then waits. Background work waits
  silently.
- R-RY0K3: A cache error names the cache path and fails the clone stage; the clone stage covers the whole cache
  sequence, including the refusal to restart after an interruption.
- R-M9SDT: An unavailable cache fails the clone stage rather than cloning without it, and the checkout ends with no
  alternates and its GitHub origin.
- R-PY7ND: Automatic gc and maintenance are off for the visible refresh and clone; the background worker consolidates
  later, so a later launch may wait on the cache lock.
- R-FMJAG: A cache sweep failure affects only the repository or folder that failed. The sweep continues elsewhere and
  sessions can still start.
- R-FQSWW: `ClearCheckoutCaches` is full-authority only. The supervisor cancels running and owed spare builds and its
  spare worker skips busy repositories, leaves every claim for startup, keeps `.lock` files (R-WJ7CX) and answers once
  the sweep is done. `ReadyCheckoutsOnly` keeps shared repository caches. `All` clears both copies. See detail for
  partial failures and how to count removals.
- R-WJ7CX: Accepted gap: cache lock files are never removed, leaving one empty lock file per repository ever cached.

**Spares**

- R-YAZMV: The preparation shim may consume a complete spare only when the spec's private `keep_spare` field is true;
  the field defaults to false and is omitted when false.
- R-E3XBD: A usable spare claim prints `Farhelm: updating a checkout prepared earlier from GitHub.` and fetches with
  `--force --prune --prune-tags`, following the remote HEAD. For directly integrated agents, both fetch and merge also
  use `--quiet`.
- R-8DTSD: A take is refused unless the tracking branch survived pruning, matches the remote HEAD and is a descendant of
  the spare's HEAD.
- R-GEQ3K: Git below 2.17, or version output Farhelm does not recognize, uses the ordinary clone; 2.17 is the take's
  floor, not Farhelm's minimum.
- R-9ZF76: A refusal before any content moves, structural or for files the update would overwrite, falls back to an
  ordinary clone. A failed spare fetch fails the clone stage with no second clone or credential prompt. Before either
  outcome the shim tries to hand an opened, unused claim to runtime cleanup under the conditions in R-348NA.
- R-R11AS: Once any entry has moved, a failed take keeps the partial checkout and fails preparation without rollback;
  the shim never recursively deletes a claimed tree.
- R-G98RR: Background attempts are scheduled only for the supervisor's lifetime: no persisted schedule, no automatic
  retry, no startup rebuild of old Ready creates.
- R-6VEA3: A background build uses the user's Git configuration, credential helpers (except where R-AJ5AV replaces them)
  and URL rewrites but can never prompt for credentials.
- R-M3R89: Startup discards leftover build artifacts without adopting a job; a failed build logs bounded diagnostics and
  leaves the ordinary visible clone available.
- R-1AJ7A: Not promised: instant exclusion across a supervisor SIGKILL, reaping every grandchild, or containing user
  code that changes its session or process group.

## Rules

### R-GQ3YZ: A failed create keeps its deletion handle

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_host_start_failure_after_allocation_retains_the_error_session_and_ownership,
test:crates/farhelm-supervisor/src/working_copies.rs::allocation_retained_membership_failure_keeps_planned_evidence

### R-WYDPA: An uncommitted identity capture

An existing candidate path stays ambiguous when identity capture never committed, so an explicit Delete preserves it.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::deleting_an_unresolved_plan_names_and_preserves_the_unknown_path,
test:crates/farhelm-supervisor/src/service/core.rs::an_ambiguous_planned_checkout_never_adopts_a_foreign_directory

### R-HBDE5: Creates and the archive move

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::a_delete_waits_for_a_create_holding_directory_admission_and_counts_it,
test:crates/farhelm-supervisor/src/service/teardown.rs::existing_create_after_last_reference_delete_refuses_the_archived_path

### R-1PNW8: Reserved names in a checkout root

Beyond R-YM25R: allocation also treats the archive directory as occupied.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::infrastructure_names_are_occupied_even_before_they_exist,
test:crates/farhelm-supervisor/src/working_copies.rs::the_legacy_archive_directory_name_is_never_a_free_checkout_name

### R-37AVQ: Checkout requests and their callers

Protocol 24 carries validated checkout destinations separately from existing cwd requests. Only full-authority callers
can preview, discover or create them; restricted session clients cannot supply helm-owned configuration.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::github_checkout_dispatch_paths_preserve_authority_and_require_configuration,
review

### R-GMX37: Validation is shared and repeated

The shared validation is in `crates/farhelm-proto/src/github_checkout.rs`; its clone URL is the only URL construction
for these checkouts.

enforced_by: test:crates/farhelm-proto/src/github_checkout.rs::valid_identifier_is_lowercased_and_yields_clone_url,
test:crates/farhelm-proto/src/github_checkout.rs::refused_identifiers_yield_no_url, review

### R-R10CQ: Resolving a missing root

Beyond R-B9MTB (symlink ancestors resolve canonically; unresolved `..` in a missing suffix and dangling symlinks are
refused): a missing root resolves by canonicalizing its deepest existing directory ancestor and appending only normal
missing components, and a non-directory ancestor refuses too.

Why: it keeps preview and create in agreement through symlinked ancestors such as macOS's temporary directory.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_are_empty_until_create_and_resolve_symlink_ancestors,
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_refuse_ambiguous_paths_reserved_names_and_changed_binding

### R-ZXVMG: Naming under a missing root

The archive name stays reserved in the preview of a missing root, so a title that would produce it is refused as
occupied. The 100,000-entry bound is `OCCUPANCY_SCAN_CAP` in `crates/farhelm-supervisor/src/working_copies.rs`.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_are_empty_until_create_and_resolve_symlink_ancestors,
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_refuse_ambiguous_paths_reserved_names_and_changed_binding,
review

### R-JRGQJ: Creating a missing root

Beyond R-1NYXP (a missing root and its parents are created at the first checkout with the ordinary umask): create
verifies the preview binding, creates the canonical root and its parents, then re-resolves the configured spelling and
requires the same canonical path before capturing the root identity. Atomic mkdir remains the checkout collision
authority.

Accepted gap: create may leave an empty root behind after a later refusal.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_are_empty_until_create_and_resolve_symlink_ancestors,
test:crates/farhelm-supervisor/src/service/core.rs::missing_checkout_roots_refuse_ambiguous_paths_reserved_names_and_changed_binding,
review

### R-QRM58: The membership-only browse

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::membership_only_accepts_launch_paths_without_listing_children

### R-79819: Where membership comes from

The supervisor canonicalizes the directory and checks the allocated working-copy registry ancestors against their
recorded directory identities, releasing the database lock before those filesystem observations. A missing, replaced or
unconfirmed-remount directory supplies no membership.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::directory_browse_reports_canonical_managed_membership,
test:crates/farhelm-supervisor/src/working_copies.rs::managed_directory_snapshot_rejects_replaced_and_missing_checkout

### R-66QX4: Membership is advisory

Both the launcher's advisory path check and the helm's trusted approval path use the canonical directory.

enforced_by: review

### R-02QYE: The journalled archive rename

Linux uses `renameat2` through its syscall with `RENAME_NOREPLACE`; macOS uses `renameatx_np(RENAME_EXCL)`.

enforced_by: test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_happy_path_archives_once_and_journals,
test:crates/farhelm-supervisor/src/working_copies.rs::reconcile_retries_the_commit_after_a_journalled_crash

### R-JT6BN: When the archive rename fails

Beyond R-74JV4: an outright refusal is no support for a no-replace rename (as on NFS, CIFS and some FUSE mounts), a
destination path too long (`ENAMETOOLONG`), or a cross-device, permission or read-only refusal; it moves nothing.

Why: on a network filesystem the move may have happened even though its reply was lost.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::a_refused_rename_rolls_the_journal_back_and_leaves_the_checkout,
test:crates/farhelm-supervisor/src/working_copies.rs::an_ambiguous_rename_error_keeps_the_pending_journal,
test:crates/farhelm-supervisor/src/service/teardown.rs::a_refused_archive_rename_leaves_the_checkout_with_a_notice

### R-WW20Z: Archive recovery

Beyond R-FW38M.

enforced_by:
test:crates/farhelm-supervisor/src/working_copies.rs::archive_move_fails_closed_on_a_foreign_object_at_the_source,
test:crates/farhelm-supervisor/src/service/teardown.rs::delete_after_reopen_preserves_foreign_source_when_archive_destination_matches

### R-Y3B0X: Delete's private leftovers

A crash or unlink failure can leave private evidence behind.

enforced_by: review

### R-B2RTE: Where the cache lives

Beyond R-V7A8S: the key is `<state_dir>/repo-cache/<owner>/<name>.git`, from the validated, lowercased owner and
repository pair. The supervisor passes that absolute path in the preparation's `repo_cache_path`.

enforced_by: review

### R-C4TX6: Launch specs from before the cache

Such specs deserialize with an empty `repo_cache_path`. A Ready restart skips Git entirely.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::missing_cache_field_refuses_clone_but_ready_restart_still_works

### R-NNCYK: Cache commands are visible

Beyond R-20EX4: these are the cache init, fetch and clone; `GIT_TERMINAL_PROMPT=1` keeps authentication prompts visible
and answerable. A directly integrated agent's preparation has no terminal to answer in: it runs in its agent host's
child, whose output shows as notices while the protocol starts (`crates/farhelm-supervisor/src/launch`, R-HRGEV), and
sets `GIT_TERMINAL_PROMPT=0`, so a fetch that needs credentials fails at once instead of waiting on input nobody can
give.

Before blocking on a held cache lock, the shim prints and flushes one line naming the repository, in the terminal or,
for a directly integrated agent, as a startup notice (R-8SQ2T). The holder can be another checkout, a background build
or cache cleanup, and the line does not claim to know which.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::git_preparation_prompts_only_when_the_launch_has_a_terminal,
test:crates/farhelm-supervisor/src/launch.rs::a_busy_cache_reports_the_wait_before_blocking

### R-RY0K3: Cache errors and the clone stage

Beyond R-HQ05T: the failure is the existing `Failed{stage: clone}` state, and the durable `CloneStarted` stage covers
the whole init, fetch and clone sequence.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::cache_git_failure_has_no_plain_clone_fallback,
test:crates/farhelm-supervisor/src/launch.rs::d3_clone_started_restart_is_refused_without_rerunning_anything

### R-M9SDT: The clone depends on the cache only while it runs

Beyond R-HQ05T: the clone uses plain `--reference`, not `--reference-if-able`, so an unavailable cache fails the clone
stage. `--dissociate` copies the borrowed objects, so the checkout has no alternates and keeps its GitHub origin.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::cache_git_failure_has_no_plain_clone_fallback,
test:crates/farhelm/tests/spare_builder.rs::spare_builder_cli_real_clone_scrubs_after_login_and_dissociates

### R-PY7ND: No automatic cleanup in the visible stage

Beyond R-EFW47.

enforced_by: review

### R-FMJAG: Sweep failures are per repository

A lock, selector, detachment or directory-sync failure stops cleanup for the affected repository. Once paths are
detached and the owner directory is synced, a single removal failure leaves only that path for a later sweep. If legacy
trash cannot be cleared and the original legacy path still exists, the sweep defers that cache's eviction and keeps its
selector, while independently unselected debris stays eligible. Every sweep (startup, daily, switch-off discard and
explicit clear) logs failures where they happen, finishes sweeping the other repositories and reports incomplete
cleanup. A requested sweep's reply gives the number of failures and the first failure's text, cut to a limit.

enforced_by: test:crates/farhelm-supervisor/src/repo_cache.rs::sweep_skips_a_repo_with_an_unusable_lock,
test:crates/farhelm-supervisor/src/repo_cache.rs::sweep_keeps_repo_generations_when_owner_sync_fails,
test:crates/farhelm-supervisor/src/repo_cache.rs::sweep_continues_after_a_debris_removal_fails,
test:crates/farhelm-supervisor/src/repo_cache.rs::sweep_defers_eviction_only_when_legacy_cache_needs_the_trash_slot,
test:crates/farhelm-supervisor/src/repo_cache.rs::runtime_sweep_counts_unreadable_folders,
test:crates/farhelm-supervisor/src/repo_cache.rs::runtime_sweep_counts_partial_failures_once_per_repo, review

### R-FQSWW: Clearing cached repositories

A session-scoped connection gets `Unauthorized` (R-37AVQ, R-SJNQK). The request leaves the connection reader before
waiting (R-N7GHQ), and a client that goes away loses only the reply (R-S6GA7). If the worker has stopped, the request
fails.

`ReadyCheckoutsOnly` leaves the shared repository caches in place. `All` removes both copies. A repository counts as
cleared only when content was removed, so a repeated clear reports none. If another part could not be removed, the same
repository also counts as one failure. A cache folder that can't be listed counts as one failure, so a sweep that
couldn't look everywhere never reads as complete.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::github_checkout_dispatch_paths_preserve_authority_and_require_configuration,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_clear_cancels_running_and_pending_builds,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_stopped_worker_refuses_clears,
test:crates/farhelm-supervisor/src/service/core.rs::spare_builder_clear_survives_an_unpolled_reply,
test:crates/farhelm-supervisor/src/spare_checkouts.rs::runtime_sweeps_skip_locks_and_protect_every_claim,
test:crates/farhelm-supervisor/src/repo_cache.rs::runtime_sweep_counts_partial_failures_once_per_repo,
test:crates/farhelm-supervisor/src/repo_cache.rs::runtime_sweep_counts_unreadable_folders,
test:crates/farhelm/tests/e2e/github_checkouts.rs::clearing_both_cached_copies_allows_a_fresh_checkout, review

### R-WJ7CX: Cache lock files persist

Why: a waiting shim can still hold the lock file's inode.

enforced_by: test:crates/farhelm-supervisor/src/repo_cache.rs::stale_cache_is_removed_but_lock_survives

### R-YAZMV: The private spare flag

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_private_flag_is_omitted_and_defaults_false

### R-E3XBD: Updating a claimed spare

Beyond R-EPYQH: the fetch is
`git -c gc.auto=0 -c maintenance.auto=false -c remote.<remote>.followRemoteHEAD=always fetch --force --prune --prune-tags <remote>`.
The remote HEAD key is passed on every take-capable Git.

For a directly integrated agent (`protocol_stdio`), both the spare fetch and the fast-forward merge also pass `--quiet`
so ref lists and diffstats do not clutter startup notices (R-8SQ2T, R-P0G71); Git still prints errors, and the
`Farhelm: updating a checkout prepared earlier from GitHub.` line stays.

Why `--force`: without it Git 2.20 and later refuses to move an existing tag and the fetch fails, while an ordinary
clone gets the tag where upstream has it now.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::direct_spare_update_is_quiet,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_updates_refs_filters_and_hooks_in_final_folder,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_unchanged_avoids_cache_and_preserves_identity

### R-8DTSD: When an upstream change refuses a take

After the fetch, the saved tracking branch must survive pruning and match the remote HEAD symref, and the spare's `HEAD`
must be an ancestor of it (`git merge-base --is-ancestor`; any other answer or a timeout refuses). So a take whose
upstream branch was rewound or diverged is refused. Beyond R-303V6: Git 2.48 and later notices a changed default branch
by refreshing the remote HEAD symref.

Why: a take must not keep removed commits through a no-op fast-forward, or fail after the move.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_deleted_branch_falls_back_to_real_clone,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_rewound_branch_falls_back_to_real_clone,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_default_branch_change_obeys_git_capability

### R-GEQ3K: The take's Git floor

Beyond R-SKGAD: 2.17 is the floor for the take's `--prune-tags`.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_off_old_unknown_and_empty_decline

### R-9ZF76: Falling back before the move

After opening the claim and before moving anything, the shim handles both a refusal and a failure by renaming the claim,
best effort, to a private trash name in the same namespace (R-348NA). A failed first move counts while the destination
is still known to be empty (R-R11AS). Runtime cleanup deletes the copy, normally after this launch's clone stage, or
with the repository's next cleanup when the launch's attempt coalesced into an earlier one (R-EXM5Q). A claim that
couldn't be opened or renamed stays for startup.

A refusal then clones into the still-empty allocation. A successful take makes exactly one fetch. A successful fetch
followed by such a refusal (structural, or files in the way, R-WM8AM) may then use the explicitly required ordinary
clone. R-VVXAA covers a failed fetch.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_files_in_the_way_fall_back_to_real_clone,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_rename_failure_boundary_retains_partial_checkout,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_trash_collision_keeps_claim_and_outcome,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_fetch_failure_never_clones_or_runs_later_steps,
test:crates/farhelm-supervisor/src/launch.rs::spare_take_refuses_unsupported_git_layouts_before_fetch

### R-R11AS: A failed move keeps what moved

Beyond R-DZ855: a failed first move permits an ordinary clone only if the destination is still known to be empty. The
shim removes only the emptied claim directory; supervisor cleanup owns leftovers.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::spare_take_rename_failure_boundary_retains_partial_checkout

### R-G98RR: No persisted spare schedule

Beyond R-EXM5Q: registration order governs only the current supervisor lifetime.

enforced_by: review

### R-6VEA3: Background builds never prompt

Beyond R-ZDHZA: the helper uses the same session-bin `PATH` projection, Git configuration, credential helpers and URL
rewrites as a visible launch. After the rc files run, it forces `GIT_TERMINAL_PROMPT=0`, `/bin/false` as the Git and SSH
askpass, and `SSH_ASKPASS_REQUIRE=never`.

enforced_by:
test:crates/farhelm/tests/spare_builder.rs::spare_builder_password_required_fails_without_prompting_or_completion

### R-M3R89: Build leftovers and failures

Beyond R-348NA and R-YVD31: only strictly named private artifacts are discarded.

enforced_by: review

### R-1AJ7A: What the build's process handling does not promise

The filesystem ordering comes from the cache lock and the expected-target check instead (R-HZE9X).

enforced_by: review
