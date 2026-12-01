# farhelm uninstall: internals

Rules for changing how uninstall removes an installation: the locks it takes and when, and on macOS the app folder it
holds and what it flushes. Tests inject failures at deletion boundaries and run the actual installer and compiled CLI in
private homes; on macOS the same filesystem acceptance harness (`scripts/test-uninstall.py`) runs headlessly in
on-demand CI and in the release gate.

## Summary

- R-VB57Y: The locks that exclude a concurrent install or update (and on macOS desktop startup) are taken after the
  confirmation, not before, and the plan is re-checked under them.
- R-ZV7F9: Once its locks are held, macOS uninstall holds the app folder without following links and refuses if it is
  not the planned folder (device, inode, installation id).
- R-EXSAF: Through the held folder uninstall takes every version's lock exclusively without waiting, its own version's
  by converting the shared lock it holds (conditions in detail).
- R-EJ6ZB: Removal inside the app goes through the held folder, never following a link; paths outside the app keep
  path-based removal.
- R-J1PGA: Leftover staging and trash folders go first, and every changed folder is flushed before the retry command's
  own pieces are removed.
- R-J058S: The Running records of the locked state directories are removed first, so the forwarder sends a retry to the
  Installed version, which goes late.

## Rules

### R-VB57Y: Locks after the confirmation

Beyond R-0J7PF (an install or update that starts while uninstall holds the locks refuses): the locks are in
`crates/farhelm/src/uninstall/locks.rs` and `lock_and_recheck` in `crates/farhelm/src/uninstall.rs`.

Why: some installer locks are directories that nothing removes when a process dies; holding them across the prompt would
turn a Ctrl-C there into stale locks.

enforced_by: review

### R-ZV7F9: The held app folder

Beyond R-4MCFN (after confirmation uninstall re-checks its plan under the locks): the folder is opened through
`removal::HeldFs`, and a Finder move between the plan and the lock is a change. The plan carries the app folder's device
and inode and the record's installation id, so an app put at the place while the confirmation waited counts as a change
too.

enforced_by: test:crates/farhelm/src/uninstall.rs::an_app_swapped_in_after_confirmation_refuses_without_removing,
test:crates/farhelm/src/uninstall.rs::a_plan_that_changed_after_confirmation_refuses_without_removing

### R-EXSAF: Version locks

Uninstall converts the one shared lock it holds as a running `farhelm` only when that lock is on the held app's program;
otherwise it refuses as a change. Every other version that still has its `farhelm` is opened and locked; a version whose
program is already gone is removal already done.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_version_in_use_refuses_naming_it_and_removes_nothing, review

### R-EJ6ZB: Removal through the held folder

The paths outside the app are the Running records, the link and the app's own name.

enforced_by: review

### R-J1PGA: Early removals and flushes

The leftovers are the staging and trash folders an interrupted install left beside the app. The flushed folders are
Versions/, MacOS/, Resources/, Contents/ and ~/Applications.

enforced_by: review

### R-J058S: Running records go first

enforced_by: test:crates/farhelm/src/uninstall/app.rs::the_installed_version_is_removed_late_too, review
