+++
participants = ["crates/farhelm-desktop/src/updater","packaging/installer","crates/farhelm-supervisor/src/installation","crates/farhelm","releasing"]
parts = ["app-updates","install-local"]
+++

# The updater's handoff to the installer

How the desktop app's updater reads the installation, verifies a release and runs that release's `install.sh`, and what
the installer promises back: the environment it is started with, the expectation it compares, its exit statuses (74
busy, 75 state changed, 76 below the floor) and how success is judged. Every shipped updater runs future installers, so
the interface is permanent. What the user sees of updates is the app-updates part.

## Summary

**Reading the installation**

- R-YYY18: Every update check starts with a non-waiting locked read of the installation (ownership and Installed records
  via the app's folder), then releases the lock.
- R-G364H: Nothing is installed without a readable snapshot of a complete installation.
- R-ZM85R: A busy installation lock (or installer exit 74) ends the check as busy: nothing installed; automatic checks
  retry at the next minute tick silently; a user's check shows why and leaves the automatic schedule as it was.
- R-MF6M5: An unreadable snapshot, or a record present but unreadable or in an unknown shape, is a failed check; no
  installation at the app's place installs nothing, and only a user's check says so.
- R-NS21G: A record in the installing or removing state means an interrupted install or uninstall: install nothing,
  refresh advisories, publish `UpdaterState::interrupted` until a complete record is read.

**The expectation**

- R-S32AJ: The updater runs the installer with `FARHELM_INSTALL_EXPECT=<id or ->:<generation>:<installed or ->`; if the
  installation changed, the installer changes nothing beyond clearing an interrupted run's leftovers and exits 75,
  treated like busy.
- R-VVXST: A two-field record matched by a "no id" expectation is given its id by that installer run; the id is never
  minted before the comparison.
- R-0TP7K: Installers from before `FARHELM_INSTALL_EXPECT` ignore it.

**Verifying and running the installer**

- R-5FG5M: To install vX the updater trusts nothing on TLS alone: it verifies vX/SHA256SUMS and its .minisig with
  `verify_signed_sums` (any ring key, trusted comment `farhelm vX`).
- R-SQN3A: The updater downloads vX/install.sh and refuses unless its SHA-256 equals the signed `install.sh` entry; a
  missing entry is a refusal.
- R-XW4KD: Only after verification does the updater write the script and verified checksums to a private temporary
  directory and run it with /bin/sh; it never pipes curl into sh.
- R-EET3F: The installer runs with the app's environment minus every `FARHELM_*` variable, plus `FARHELM_VERSION` and
  `FARHELM_INSTALL_SUMS_FILE` (and `FARHELM_INSTALL_EXPECT`); HOME, PATH and proxies unchanged.
- R-92E25: Permanent contract: every shipped updater runs future `install.sh` with `FARHELM_VERSION` and
  `FARHELM_INSTALL_SUMS_FILE`, the only variables a future installer may require (newer updaters also pass R-S32AJ's
  expectation), and a checksum file that may list extra entries.
- R-6F174: The installer runs detached (own process group, stdin /dev/null, output to a file) so quitting the app
  mid-install neither kills nor signals it.
- R-YSM2V: Install success is judged only by `Contents/Versions/installed` naming the target after the installer exits,
  never by its exit status alone; output goes to the app's log.

**The upgrade floor**

- R-EZ49S: Before an update or rebuild, after the updater's expectation check, the locked installer checks the existing
  installation against the floor; fresh installs pass.
- R-F6CA5: A pre-`Versions/` installation is refused as below the floor, as is one whose Installed record is missing or
  unreadable; a readable unparseable version is exempt.
- R-2MV73: The floor refusal exits with status 76 and tells the user the data stays on disk and to run
  `farhelm uninstall`, then the installer, promising nothing about old data.
- R-JY5EJ: The documented manual-removal fallback covers releases without uninstall, an old uninstall that keeps a
  recordless app, and a missing or unreadable Installed record.
- R-3BARK: The floor gate precedes new update or rebuild writes but follows locked recovery of an interrupted run; the
  shell installer's permanent interface is unchanged by it.

## Rules

### R-YYY18: The locked read

Beyond R-MGK8H (every update check first reads the installation as the installer left it, under the same lock installs
and uninstall take): the read is `farhelm_supervisor::installation::snapshot`. The installation lock on ~/Applications
is taken without waiting and without the older installers' lock folder; the ownership record and the Installed record
are read through the app's folder; and the lock is released.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::no_install_without_a_readable_complete_snapshot, review

### R-G364H: No install without a complete snapshot

enforced_by: test:crates/farhelm-desktop/src/updater.rs::no_install_without_a_readable_complete_snapshot

### R-ZM85R: A busy installation

Beyond R-SKPW1 (a concurrent install or uninstall is not a failure; automatic checks retry about a minute later
silently, and a user's check says why it did nothing): a busy lock ends the check as "busy". Nothing is installed; an
automatic check shows no failure notice and runs again at the next one-minute tick instead of the next day; a user's
check shows the reason and leaves the automatic schedule as it was, quick retries included. An installer that finds the
lock busy past its own wait exits 74 (`BUSY`) and is treated the same. Automatic checks keep retrying quietly for as
long as the lock stays busy, including while another local account holds it (R-1FC7C).

enforced_by: test:crates/farhelm-desktop/src/updater.rs::a_busy_or_changed_installation_is_retried_quietly,
test:crates/farhelm-desktop/src/updater.rs::a_busy_user_check_keeps_the_automatic_schedule,
test:crates/farhelm-desktop/src/updater.rs::installer_statuses_keep_floor_refusal_distinct_from_retry_and_failure

### R-MF6M5: An unreadable installation is a failed check

Beyond R-0711V (an installation record that exists but cannot be read is shown as a failed check, and a user's check
says so when the app's place holds no installation with a record): a snapshot that cannot be read is a failed check too,
and so is a record in a shape this release does not read. Neither is taken for "no installation", which means that there
is no app at its place or that the app has no record; then nothing is installed.

Why: taking an unreadable record for "no installation" would stop every update without a word.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::every_early_stop_still_reads_advisories_and_an_unreadable_record_is_shown,
test:crates/farhelm-desktop/src/updater.rs::no_install_without_a_readable_complete_snapshot,
test:crates/farhelm-desktop/src/updater.rs::a_check_without_an_installation_keeps_an_earlier_failure

### R-NS21G: An interrupted installation

Beyond R-D93D2 (after an interrupted install or uninstall the updater installs nothing and shows the reinstall mark with
the command, until a check finds it complete): the state is recognized as a record in the `installing` or `removing`
state, an odd generation found with the lock free. The check still refreshes the release advisories and publishes
`UpdaterState::interrupted`, which the readout shows with the reinstall warning's mark and the command to run; only a
later check that reads a complete record clears it.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_interrupted_installation_pauses_updates_with_a_notice,
test:crates/farhelm-desktop/src/updater.rs::an_interrupted_installation_still_reads_release_advisories

### R-S32AJ: The installer compares the expectation

Beyond R-MGK8H: the record's id (none for a two-field record), its generation and the Installed version become the
expectation the installer is run with, as `FARHELM_INSTALL_EXPECT=<id or ->:<generation>:<installed or ->`. The
installer's locked work first clears the staging and trash folders, and any marked lock folder, that an interrupted run
left beside the app (R-3BARK, R-1172X), which can put an app that run had set aside back in its place. It then compares
the expectation through the same `Contents/` folder it then updates, before changing anything else. If the installation
changed, it changes nothing further and exits 75 (`STATE_CHANGED`), which the updater treats like a busy lock.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_update_hands_its_installer_the_locked_reads_expectation,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::an_update_runs_only_if_the_installation_is_as_expected,
check:scripts/test-install-sh.sh

### R-VVXST: The id is minted after the comparison

enforced_by: test:crates/farhelm-supervisor/src/installation/mod.rs::generations_advance_by_parity_and_mint_an_id_once,
review

### R-0TP7K: Older installers ignore the expectation

Old installers do not perform the comparison.

enforced_by: review

### R-5FG5M: Verifying the release

Beyond R-YPVHK (the app verifies signed checksums and the installer against compiled-in keys before running it): to
install version X, nothing is trusted on TLS alone. The updater downloads `https://get.farhelm.io/vX/SHA256SUMS` and its
`.minisig` and verifies them with `farhelm_helm::verify_signed_sums`, the rules the helm applies to its own downloads: a
signature by any key in the compiled-in ring, and the trusted comment `farhelm vX` (the release site's R-5EK31).

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::a_verified_release_runs_its_installer_with_the_signed_checksums,
test:crates/farhelm-desktop/src/updater.rs::an_unverifiable_release_runs_nothing

### R-SQN3A: Checking install.sh

It then downloads `https://get.farhelm.io/vX/install.sh` and refuses unless its SHA-256 equals the signed `install.sh`
entry.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_unverifiable_release_runs_nothing

### R-XW4KD: Verify, then run

The updater writes the script and the verified checksum bytes into a private temporary directory and runs the script
with `/bin/sh`, so verification comes first and a failed download is an error before anything runs.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::a_verified_release_runs_its_installer_with_the_signed_checksums, review

### R-EET3F: The installer's environment

The installer starts from the app's own environment with every `FARHELM_*` variable removed (an inherited
`FARHELM_INSTALL_TEST_BASE_URL` would redirect the download) and exactly two set: `FARHELM_VERSION` to X, and
`FARHELM_INSTALL_SUMS_FILE` to the verified checksum file, which the installer then uses instead of fetching its own, so
every archive it downloads is checked against signed hashes. From the race-free installer on, `FARHELM_INSTALL_EXPECT`
(R-S32AJ) is also set; old installers ignore it (R-0TP7K), so the two-variable contract of R-92E25 stands. `HOME`,
`PATH` and proxy settings stay what the user's own run would see.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::only_farhelm_variables_leave_the_installer_environment

### R-92E25: The permanent two-variable interface

The installer's interface to the updater is a permanent contract and part of the release site's permanent contract
(R-H8H0A): every shipped updater runs future releases' `install.sh` with exactly `FARHELM_VERSION` and
`FARHELM_INSTALL_SUMS_FILE`, and with a checksum file that may list more entries than the installer needs. Updaters from
the race-free installer on also pass `FARHELM_INSTALL_EXPECT` (R-EET3F, R-S32AJ), which older installers ignore
(R-0TP7K); every older updater passes only the two, so those two stay the only variables a future installer may require.

Why: a later installer that renames or drops either variable, or rejects extra entries, breaks every installed app's
updates.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::a_verified_release_runs_its_installer_with_the_signed_checksums,
check:scripts/test-install-sh.sh, review

### R-6F174: The installer runs detached

The installer runs in its own process group, with stdin from `/dev/null` and its output written to a file beside the
script rather than to a pipe the app reads. The worker copies that file into the app's log once the installer exits.

Why: an installer killed by a broken pipe would skip its own cleanup and leave its lock behind, and every later install,
automatic or by hand, would refuse until someone removed it.

enforced_by: review

### R-YSM2V: Success is judged by the Installed record

enforced_by: test:crates/farhelm-desktop/src/updater.rs::success_is_judged_by_the_installed_record

### R-EZ49S: The floor gate

Beyond R-E48FV (a fresh install is never below the upgrade floor): before update or rebuild, and after the updater's
expectation comparison (R-S32AJ), the locked installer checks the existing installation against the upgrade floor. Both
update-only (updater-started) and Terminal invocations use this gate.

enforced_by:
test:crates/farhelm-supervisor/src/installation/install/tests.rs::an_update_below_the_floor_preserves_the_existing_installation,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::unknown_installation_records_refuse_and_expectations_still_run_first,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::fresh_and_supported_or_unknown_sources_can_install

### R-F6CA5: What counts as below the floor

A pre-`Versions/` installation is known to predate the floor and is refused. A `Versions/` folder whose Installed record
is missing or unreadable is refused conservatively, because the source version cannot be established. A readable but
unparseable version is exempt (not treated as below the floor).

enforced_by:
test:crates/farhelm-supervisor/src/installation/install/tests.rs::fresh_and_supported_or_unknown_sources_can_install,
check:scripts/test-install-sh.sh

### R-2MV73: The floor refusal

Beyond R-DPG2Z (an installation below the floor is refused before the update starts, with steps): the refusal uses exit
status 76 (`UPGRADE_TOO_OLD`), distinct from the busy and changed-installation retries, and tells the user that the data
stays on disk and to run `farhelm uninstall`, then the installer, without promising the new release can use every
feature's old data.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::installer_statuses_keep_floor_refusal_distinct_from_retry_and_failure,
check:scripts/test-install-sh.sh

### R-JY5EJ: The manual removal fallback

Beyond R-WEQJZ (a release too old to have uninstall needs its files removed by hand, as the installation documentation
describes): the documented manual removal fallback also covers an old uninstall that retains a recordless app, and a
missing or unreadable Installed record that prevents the Terminal command from starting uninstall.

enforced_by: check:scripts/test-install-sh.sh, review

### R-3BARK: The gate's place in a run

The gate precedes new update or rebuild writes; existing locked recovery of an interrupted run's leftovers still happens
before inspection, so the gate sees the recovered installation. The shell installer and its permanent interface
(R-92E25) are unchanged by the gate.

enforced_by: review
