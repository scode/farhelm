+++
summary = "farhelm uninstall: ownership evidence, locks, removal order, never ending sessions."
depends = ["crates/farhelm-helm","crates/farhelm-proto","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor"]
wire_depends = ["packaging/installer","crates/farhelm-desktop","crates/farhelm-helm/src/provisioning"]
implements = ["install-local","durability-and-upgrades"]
implements_rules = ["R-VH2PB","R-6GBV1"]

[[owns]]
path = "crates/farhelm/src/uninstall.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "scripts/test-uninstall.py"
tag = "move"
reason = "end-to-end test of install.sh followed by the installed farhelm uninstall (macOS only)"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "24 rule summaries come to 3.9 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# farhelm uninstall

What users and the other installation tools (the installer, the Mac app's updater, the desktop app) may rely on from
`farhelm uninstall`: how it proves what it may remove, the order it removes things in, the locks it shares with them,
the supervisor it may stop on macOS, and what it never ends. The product promises it implements are in the install-local
part; the rules here add how this command keeps them.

## Summary

**Ownership before anything is removed**

- R-1DBM1: `farhelm uninstall` establishes ownership before it asks for confirmation, differently per platform.
- R-FNGF0: Uninstall targets come only from fixed names and the installer's layout and must be user-owned regular files
  or real directories; records must not be group or world writable.
- R-MD97T: On macOS uninstall must run as a versioned program inside the app; otherwise it refuses and names
  ~/.local/bin/farhelm uninstall, or, for the program host setup installed, the host's menu in the app (detail).
- R-X6NCV: On macOS the ownership evidence is the app's record plus an exact layout check at every level; any file the
  installer never writes refuses the whole uninstall (installer temporaries: R-8XQS6).
- R-8XQS6: On macOS, uninstall accepts either app record shape and the installer's own regular `.farhelm-new.*`
  temporary files inside the app, removing those with the early pieces.
- R-92HBN: The terminal link is removed only while it is a symlink to this app's forwarder (its folder resolved);
  otherwise it is kept and reported.
- R-DEFSN: The link's folder need not match the record; an installer update accepts any record of this layout and
  rewrites it, so a moved ~/.local/bin does not strand the app.

**Removal order and failures**

- R-K70VX: Removal is ordered to keep `farhelm uninstall` runnable until all other required work succeeds (macOS order
  in detail).
- R-V27QE: A macOS failure after the retry command's own pieces start going can leave no runnable CLI; what is left
  holds no data, and the report says so (accepted gap).
- R-5N176: On Linux the flat CLI is removed last; receipt cleanup after it is nonfatal and reports retained metadata.
- R-ZDP63: Already-absent payloads count as completed removal while the rest of the installation can still be identified
  safely (R-RG8MT); no recursive deletion or rollback is needed.
- R-QZ6WA: Before removing, macOS uninstall moves the ownership record to its next `removing` generation and flushes it,
  so an update already under way refuses and an interrupted uninstall is recognizable.
- R-CT0VR: The uninstall preview is flushed before any mutation, and later progress is buffered so an output-pipe
  failure cannot interrupt removal midway.
- R-1782V: Filesystem failures and a failed stop of the desktop app's supervisor keep the CLI (except a late macOS
  failure: R-V27QE), report concrete paths and errors, and ask the user to fix and retry.

**Locks**

- R-PPCBS: On macOS uninstall takes the ~/Applications installation lock (waiting a few seconds, creating the folder if
  needed) and the lock folder older installers use; a volume that cannot be locked refuses.
- R-AGGYF: On Linux uninstall takes the earlier installers' install-directory lock in their exact shape (a 0700
  directory holding only `pid`).
- R-AGMA3: On Linux uninstall checks no runtime locks; stopping whatever still runs from the installation is the
  operator's job.

**The desktop app's supervisor (macOS)**

- R-VNP95: macOS uninstall first takes the helm locks of the two state directories it knows, before the re-check, so an
  app open on either refuses it with nothing stopped.
- R-4K52Y: The supervisor record is re-read and must equal the planned one before any stop.
- R-PNM5T: The supervisor stop is SIGTERM with a grace longer than its shutdown budget, never a kill; a stop that cannot
  be confirmed refuses with nothing removed.
- R-5P1FX: Only after the stop does uninstall take the supervisor locks; a holder then is reported as usually a
  supervisor it did not stop, with an `lsof` command (or only the path: R-697Z8).
- R-TN1R7: A refusal after a supervisor stop says it was stopped and that opening Farhelm starts it again; once removal
  has begun, the failure says that finishing the uninstall or reinstalling is the way on instead.

**Sessions**

- R-CR8RW: Uninstall ends no terminal: terminal hosts, agent hosts and their sessions keep running, even past the
  supervisor uninstall stops on macOS.
- R-TKN0C: The uninstall preview says sessions and their terminals keep running without the desktop app or the
  supervisor, and that uninstall does not end them.

## Rules

### R-1DBM1: Ownership first

Beyond R-BEPD8 (ownership checks precede removal): ownership is settled before the confirmation, not only before
removal. On macOS the evidence is the app's record and its exact layout (R-X6NCV); on Linux the installer's layout and
receipt.

enforced_by: test:crates/farhelm/src/uninstall/app.rs::the_record_must_be_this_layouts_and_private,
test:crates/farhelm/src/uninstall/ownership.rs::missing_flat_record_names_the_ways_to_remove_it, review

### R-FNGF0: What may be a target

Beyond R-BEPD8: targets never come from arbitrary record fields.

enforced_by: test:crates/farhelm/src/uninstall/ownership.rs::symlink_and_nonregular_paths_refuse,
test:crates/farhelm/src/uninstall/ownership.rs::foreign_uid_classifier_refuses_a_real_record,
test:crates/farhelm/src/uninstall/ownership.rs::writable_record_refuses_before_hashing,
test:crates/farhelm/src/uninstall/app.rs::a_foreign_owner_refuses,
test:crates/farhelm/src/uninstall/app.rs::a_symlinked_payload_refuses

### R-MD97T: Which program uninstalls the Mac app

On macOS the installation is the app (`crates/farhelm/src/uninstall/app.rs`). The versioned program is
Contents/Versions/<version>/farhelm inside it, which is what ~/.local/bin/farhelm uninstall reaches through the
forwarder.

The program that the app put on a Mac it set up as a host (R-24ZQJ) is refused with the host's menu as the way on, since
that Mac need not have the Terminal command. The refusal also says that Farhelm.app, if present, has to go first
(R-5SQ6A).

enforced_by: test:crates/farhelm/src/uninstall/app.rs::a_cli_outside_the_app_layout_refuses,
test:crates/farhelm/src/uninstall/app.rs::a_hosts_program_refuses_with_the_hosts_menu,
test:scripts/test-uninstall.py::test_cli_outside_the_app_names_the_installed_command

### R-X6NCV: The Mac app's ownership evidence

The record is `farhelm-app-v2` with the terminal link's path. In place of checksums the layout is checked exactly, at
every level, so a file the installer never writes refuses the whole uninstall rather than being removed or skipped.

Why: the record carries no checksums because every other file changes on every update.

enforced_by: test:crates/farhelm/src/uninstall/app.rs::unexpected_entries_refuse_at_each_level,
test:crates/farhelm/src/uninstall/app.rs::the_record_must_be_this_layouts_and_private,
test:scripts/test-uninstall.py::test_foreign_bundle_entry_refuses

### R-8XQS6: Installer leftovers inside the app

The temporary files are regular `.farhelm-new.*` files, which an install or an uninstall killed mid-write leaves in the
app's folders.

enforced_by: test:crates/farhelm/src/uninstall.rs::installer_temporaries_inside_the_app_are_removed_not_refused,
test:crates/farhelm/src/uninstall/app.rs::the_extended_record_is_accepted

### R-92HBN: The terminal link

The folder is resolved because the installer spells the link's target with `$HOME` as its shell saw it.

enforced_by: test:crates/farhelm/src/uninstall/app.rs::the_link_is_removed_only_while_it_points_at_the_forwarder,
test:crates/farhelm/src/uninstall/app.rs::a_link_through_an_aliased_home_still_counts,
test:crates/farhelm/src/uninstall/removal.rs::a_retained_link_is_reported

### R-DEFSN: A moved link folder

The installer update accepts a record of this layout whatever link it names, because the app's location is fixed, so the
record can only be this installation's. A renamed home is covered the same way.

enforced_by: test:crates/farhelm/src/uninstall/app.rs::a_link_through_an_aliased_home_still_counts, review

### R-K70VX: Keeping the retry command

Beyond R-WHK6T (the CLI stays available until the other required removal steps succeed): on macOS the retry command is
the link, the forwarder, Versions/installed and the folders of the version uninstall runs as and of the Installed one,
so other versions, the main program, the icon and Info.plist go first. A failure among those leaves the command and a
record that still plans the rest.

enforced_by: test:crates/farhelm/src/uninstall/app.rs::the_installed_app_is_planned_with_the_retry_command_last,
test:crates/farhelm/src/uninstall/app.rs::the_installed_version_is_removed_late_too,
test:crates/farhelm/src/uninstall/removal.rs::every_failure_before_the_retry_command_is_retryable

### R-V27QE: A late failure on macOS

enforced_by: review

### R-5N176: The Linux order

enforced_by: test:crates/farhelm/src/uninstall/removal.rs::final_flat_receipt_failure_reports_retention_after_success

### R-ZDP63: Missing payloads are done work

Beyond R-G5RC2 (completed steps need no rollback and a retry tolerates them).

enforced_by: test:crates/farhelm/src/uninstall/app.rs::missing_payloads_from_an_earlier_attempt_are_completed_work,
test:scripts/test-uninstall.py::test_missing_payload_is_retryable

### R-QZ6WA: The removing generation

Beyond R-YFVCG (an interrupted macOS uninstall blocks updates and pauses the updater): the record moves to `removing`
after the locks are held, and the app and its updater read that generation to tell an interrupted uninstall.

enforced_by: test:crates/farhelm/src/uninstall.rs::an_interrupted_uninstall_records_removing_first_and_a_retry_finishes

### R-CT0VR: Output cannot stop a removal halfway

enforced_by: test:scripts/test-uninstall.py::test_fresh_preview_and_remove, review

### R-1782V: Failures keep the CLI

Beyond R-WHK6T: the report names concrete paths and operation errors.

enforced_by: test:crates/farhelm/src/uninstall/removal.rs::every_failure_before_the_retry_command_is_retryable,
test:crates/farhelm/src/uninstall.rs::a_supervisor_that_does_not_stop_refuses_with_nothing_removed,
test:crates/farhelm/src/uninstall.rs::failing_to_record_the_removal_is_a_refusal_not_an_incomplete_uninstall, review

### R-PPCBS: The macOS installation locks

Beyond R-GNVT1 (only the installation lock is waited for): the lock on ~/Applications is a kernel lock, and the folder
is created when missing, so the lock is always taken. A volume where ~/Applications cannot be locked refuses, saying how
to remove Farhelm by hand.

Why: without locks uninstall cannot tell what still uses a version.

enforced_by:
test:crates/farhelm/src/uninstall/locks.rs::installation_locks_refuse_when_held_and_create_a_missing_parent,
test:scripts/test-uninstall.py::test_app_lock_interplay, review

### R-AGGYF: The Linux install lock

An installer that finds the lock refuses while uninstall runs, and clears it as stale after a crash.

enforced_by: test:crates/farhelm/src/uninstall/locks.rs::install_lock_matches_the_installers_shape_and_refuses_when_held

### R-AGMA3: No runtime locks on Linux

Beyond R-3A4GF (stopping sessions and Farhelm processes first is the operator's prerequisite).

enforced_by: review

### R-VNP95: Helm locks first

Beyond R-KRH2Q (macOS uninstall reads the state-directory locks): the runtime locks are taken in two steps because a
supervisor the desktop app started can outlive the app, and uninstall stops it. The two state directories are the one
the shell selects and the default one, which an app opened from Finder or the Dock uses whatever the shell says; an open
app holds its helm's lock.

An app that holds neither lock, but does hold its version's lock, is R-VXAVN's accepted gap: uninstall tests that lock
only after the supervisor stop (R-TN1R7). An app that holds none of these locks is not part of that gap.

enforced_by: test:crates/farhelm/src/uninstall.rs::an_open_app_refuses_before_its_supervisor_is_stopped,
test:crates/farhelm/src/uninstall.rs::a_lock_held_in_the_default_state_dir_refuses_despite_xdg

### R-4K52Y: The supervisor record is re-read

Why: a record replaced after confirmation must not be followed to a process the user was not shown.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_record_replaced_after_confirmation_is_not_acted_on

### R-PNM5T: How the supervisor is stopped

Beyond R-NNPAG (an orderly stop, never a kill, within a bounded wait): the grace is longer than the supervisor's own
output-client shutdown budget. Uninstall refuses with nothing removed, keeping the record, when the supervisor still
runs after the grace, when its last threads are still exiting a few seconds after it ended, or when the stop cannot be
confirmed because the process could not be read or signalled. The record of a supervisor confirmed gone is removed.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_supervisor_that_does_not_stop_refuses_with_nothing_removed,
test:crates/farhelm/src/uninstall.rs::the_apps_own_supervisor_is_stopped_and_the_uninstall_proceeds

### R-5P1FX: Supervisor locks after the stop

The `lsof` command shows which process holds the lock. R-697Z8 says when only the path is given.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_held_supervisor_lock_refuses_without_removing,
test:crates/farhelm/src/uninstall/locks.rs::runtime_locks_refuse_while_held_and_lock_a_missing_state_dir, review

### R-TN1R7: Saying the supervisor was stopped

This includes a refusal because a second supervisor did not stop. Removal has begun once its first step was tried; only
then does the report call the uninstall incomplete. Opening Farhelm is not offered then, since the app may be partly
gone.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_refusal_after_the_stop_says_the_supervisor_was_stopped,
test:crates/farhelm/src/uninstall.rs::a_removal_that_fails_after_the_stop_does_not_advise_opening_the_app,
test:crates/farhelm/src/uninstall.rs::a_second_supervisor_that_does_not_stop_reports_the_first_one_stopped

### R-CR8RW: Uninstall ends no terminal

Beyond R-3A4GF: terminal hosts, and the agent hosts of directly integrated agents, outlive the supervisor by design, the
one uninstall stops on macOS included.

enforced_by: review

### R-TKN0C: The preview says sessions keep running

A directly integrated agent's session keeps running the same way, in its agent host; the preview's words cover it
without naming agent hosts, which are not an interface (R-6GBV1).

enforced_by: review
