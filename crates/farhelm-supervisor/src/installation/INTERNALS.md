# The local installation: internals

Rules for changing the installation code itself: how the side-by-side layout is recognized, the locked update's order
and durability, the leftovers of a killed run, and the rebuild of a fresh app.

## Summary

**The layout**

- R-EW0R3: The layout is recognized by path alone, identically on every platform; only the Mac installer builds it, so
  elsewhere nothing changes.

**The locked update**

- R-792JG: Under the lock the installer opens `~/Applications`, which may itself be a link the user made, and below it
  the app and its folders without following links, and works only through them, following an app Finder moves.
- R-7G5AM: A locked update runs its steps in a fixed durable order, from the record's "installing" generation to its
  "complete" one (order in detail).
- R-JKRCD: An existing version folder whose `farhelm` matches the download byte for byte is reused, never rewritten; any
  other is replaced (conditions in detail).
- R-QMFRQ: A version folder is replaced by one swapping rename (`RENAME_SWAP`), so the name never goes empty; only a
  volume that cannot swap moves the old one to trash first.
- R-9B48K: Every installed file is written as `.farhelm-new.*` beside its destination and flushed before the rename;
  folders are flushed wherever a later step depends on them.
- R-R30DB: The installer re-signs nothing and quarantines nothing.
- R-92GS5: Recorded old-layout command copies are moved to visible replaced names before hashing; only matching contents
  are deleted, and a replacement is kept and reported.

**Leftovers of a killed run**

- R-R02EY: An interrupted run's trash or staging folder is deleted only after the folders its moves touched are flushed.
- R-1172X: At the next run the installer clears a killed run's staging and trash folders, told apart from a live run's
  by the installation lock, and removes a marked leftover lock folder (R-3WG6J): an approved start-up sweep.

**The rebuild**

- R-ZEZTS: A rebuild builds the whole app under a temporary name beside its place, flushes it and renames it in,
  restoring an existing app if that fails.
- R-76Z6P: The rebuild moves the app aside before checking it is the approved folder, then puts back anything else.

## Rules

### R-EW0R3: Recognized by path alone

Recognizing the layout is by path alone (`crates/farhelm-supervisor/src/app_bundle.rs`) and works the same on every
platform; only the Mac installer ever builds the shape, so elsewhere nothing changes.

enforced_by: test:crates/farhelm-supervisor/src/app_bundle.rs::a_program_in_a_version_folder_is_recognized,
test:crates/farhelm-supervisor/src/app_bundle.rs::other_shapes_are_not_the_versioned_layout

### R-792JG: Work through opened folders

Under the lock the installer opens `~/Applications`, following a link if the user made that folder one. It opens the app
and its folders below it without following links and reaches everything inside the app through those open folders, so if
Finder moves the app on the same disk meanwhile, the work follows the app it checked. Everything that takes the
installation lock opens `~/Applications` the same way, so all of it locks the folder the link leads to.

Why: refusing the link would lock out people who keep that folder on another disk.

enforced_by: test:install/tests.rs::the_update_follows_the_app_it_checked_when_finder_moves_it, review

### R-7G5AM: The order of an update

Before the installer inspects the installation, it clears the staging and trash folders a killed earlier run left beside
the app (R-1172X, R-3BARK). An update then follows these steps, each durable before the next depends on it:

1. writes the ownership record's next "installing" generation, durably, before any other step;
2. repairs what a killed earlier run left inside the app (a missing `MacOS/` or `Resources/`, and regular
   `.farhelm-new.*` files);
3. stages the new version's folder beside the app and renames it into `Versions/`;
4. renames a complete copy of `farhelm-desktop`, the icon and the forwarder (the forwarder only when its text changed)
   over the old ones;
5. flushes `MacOS/` (R-SMXDR);
6. writes the Installed record;
7. writes Info.plist;
8. flushes the folders whose names changed;
9. writes the record's "complete" generation.

enforced_by: test:install/tests.rs::an_update_stopped_after_each_step_starts_and_a_rerun_finishes_it,
test:install/tests.rs::cleanup_touches_only_this_modules_own_leftovers

### R-JKRCD: Reusing or replacing a version folder

An existing folder for the new version whose `farhelm` is byte for byte the verified download is reused, never
rewritten. Any other folder for that version (one without a `farhelm`, or with a damaged one) is replaced; a damaged
program only under its exclusive version lock, so a copy something still runs makes the install refuse instead. A
`farhelm` that is a link or a folder counts as missing.

Why: users of the existing file hold locks on it.

enforced_by: test:install/tests.rs::reinstalling_the_same_version_reuses_its_folder,
test:install/tests.rs::a_damaged_copy_of_the_version_is_replaced_unless_it_is_in_use

### R-QMFRQ: The version's name never goes empty

The replacement takes the version's name in one rename that swaps the two folders (`RENAME_SWAP`), so the version's name
never goes empty; only on a volume that cannot swap is the old folder moved to trash first.

enforced_by: test:install/tests.rs::a_same_version_replacement_never_leaves_the_name_empty

### R-9B48K: Durable writes

Every file is written as a `.farhelm-new.*` file beside its destination and flushed before the rename. Folders are
flushed at each point a later step depends on (`F_FULLFSYNC` on a Mac, `fsync` where that is unsupported).

enforced_by: test:dirs.rs::files_are_replaced_whole_and_links_are_never_followed, review

### R-R30DB: No re-signing, no quarantine

Why: re-signing could rewrite the running program's file in place.

enforced_by: review

### R-92GS5: Old-layout command copies

Both recorded old-layout command copies move to visible replaced names before hashing: only matching contents are
deleted, while a replacement (a file whose contents differ) stays under its visible name and is reported. The link's
folder is flushed.

enforced_by: test:install/tests.rs::old_layout_copies_are_checked_only_after_they_leave_the_public_names,
test:install/tests.rs::a_migration_refusal_reports_the_foreign_command_already_kept

### R-R02EY: Flush before deleting a leftover

A trash or staging folder an interrupted run left is deleted only after the folders its moves touched (the app's
`Versions/`, `~/Applications` and the leftover itself) are flushed.

Why: the interrupted run may have died before its own flush.

enforced_by: review

### R-1172X: Clearing a killed run's leftovers

Clearing a killed run's staging, trash and marked lock folder at the next run, told apart from a live run's by the
installation lock, is the kind of start-up sweep R-7NVTN says needs the maintainer's approval for the specific case; it
was approved as part of the race-free installer design. A marked lock folder is removed and the run goes on (R-3WG6J).

Why: an install that is killed or loses power has no quit path to clean up on.

enforced_by: test:install/tests.rs::cleanup_touches_only_this_modules_own_leftovers,
test:install/tests.rs::locks_held_by_others_refuse_before_anything_changes, review

### R-ZEZTS: Building a fresh app

The rebuild builds an app at the usual place (where there is an app without `Versions/`, or no app at all) whole under a
temporary name beside its place, flushed, and renamed into place, moving any existing app aside first and putting it
back if the rename fails; `~/Applications` is flushed after. An existing installation's id carries over; otherwise a new
one is minted.

enforced_by: test:install/tests.rs::a_fresh_install_builds_the_app_with_a_new_installation_id, review

### R-76Z6P: Check after moving aside

enforced_by: test:install/tests.rs::a_rebuild_never_moves_or_replaces_an_app_swapped_in_meanwhile
