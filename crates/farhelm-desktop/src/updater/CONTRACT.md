+++
summary = "The Mac app's self-updater: /latest probe, advisories, schedule, signed install handoff, readout state, upgrade highlights."
depends = ["crates/farhelm-helm","crates/farhelm-supervisor/src/installation","crates/gui/farhelm-gui/src/desktop"]
wire_depends = ["packaging/installer"]
implements = ["app-updates","install-local","durability-and-upgrades","security"]

[[owns]]
path = "crates/farhelm-desktop/src/updater.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-desktop/src/whats_new.rs"
tag = "move"
reason = "upgrade highlights fetched after an update (whats-new.json); part of the update flow"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/advisories/empty"
tag = "permanent"
reason = "golden signed advisories files, wrong-purpose and legacy cases"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/advisories/empty.minisig"
tag = "permanent"
reason = "golden signed advisories files, wrong-purpose and legacy cases"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/advisories/future"
tag = "permanent"
reason = "golden signed advisories files, wrong-purpose and legacy cases"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/advisories/future.minisig"
tag = "permanent"
reason = "golden signed advisories files, wrong-purpose and legacy cases"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/advisories/legacy.minisig"
tag = "permanent"
reason = "golden signed advisories files, wrong-purpose and legacy cases"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/advisories/README.md"
tag = "permanent"
reason = "golden signed advisories files, wrong-purpose and legacy cases"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/advisories/test-key.pub"
tag = "permanent"
reason = "golden signed advisories files, wrong-purpose and legacy cases"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/advisories/wrong-purpose.minisig"
tag = "permanent"
reason = "golden signed advisories files, wrong-purpose and legacy cases"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/updater-release/install.sh"
tag = "permanent"
reason = "golden release served to the updater: signed SHA256SUMS and install.sh plus refusal variants"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/updater-release/README.md"
tag = "permanent"
reason = "golden release served to the updater: signed SHA256SUMS and install.sh plus refusal variants"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/updater-release/SHA256SUMS"
tag = "permanent"
reason = "golden release served to the updater: signed SHA256SUMS and install.sh plus refusal variants"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/updater-release/SHA256SUMS.minisig"
tag = "permanent"
reason = "golden release served to the updater: signed SHA256SUMS and install.sh plus refusal variants"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/updater-release/test-key.pub"
tag = "permanent"
reason = "golden release served to the updater: signed SHA256SUMS and install.sh plus refusal variants"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/updater-release/variants/no-installer/SHA256SUMS"
tag = "permanent"
reason = "golden release served to the updater: signed SHA256SUMS and install.sh plus refusal variants"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/updater-release/variants/no-installer/SHA256SUMS.minisig"
tag = "permanent"
reason = "golden release served to the updater: signed SHA256SUMS and install.sh plus refusal variants"

[[owns]]
path = "crates/farhelm-desktop/tests/fixtures/updater-release/variants/wrong-comment/SHA256SUMS.minisig"
tag = "permanent"
reason = "golden release served to the updater: signed SHA256SUMS and install.sh plus refusal variants"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "one rule per reviewable promise with short details, so honest summary lines run a few points over 28%"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "about 26 one-line rules (schedule, probe, advisories, streak) whose details are mostly a product-rule citation and tests; the summary runs well over 29%"
+++

# The desktop updater: contract

The installed Mac app's self-updater (`crates/farhelm-desktop/src/updater.rs`, with the upgrade highlights reader in
`crates/farhelm-desktop/src/whats_new.rs`): what the window, the rest of the desktop app and the release tests may rely
on. The user-facing update promises are the app-updates part. The handoff to the installer is
`SHARED/updater-installer.md`, the site it reads is `SHARED/release-site.md`, and the readout's words and the What's new
dialog belong to the GUI's desktop module.

## Summary

**What the updater is and where it runs**

- R-V4RB9: The updater is native code in the desktop app's process with no helm part: no endpoint and no helm state; its
  requests are the app's own reqwest calls.
- R-PVVC8: The updater is active only for a release build running as the main program of `~/Applications/Farhelm.app`
  whose bundle has `Contents/Versions/`.
- R-K1TMQ: Outside the updater's gate nothing updater-related is registered in the window's context, and every surface
  behaves as it does without an updater.
- R-36BCY: Only an installed Mac app running a stable build provides the window with an upgrade highlights check.

**Published state**

- R-0Z1WY: Only a user-started run, or an automatic run a user's request joined, publishes progress; an unjoined
  automatic run does not, and may keep showing an earlier failure notice.
- R-B4A43: The reinstall notice is held in memory only and lasts until a later check verifies and installs a release or
  finds nothing newer, or Installed moves past the running version; network and HTTP failures never set it.
- R-ZYV1J: A verification refusal creates no automatic inline failure notice; it sets the lasting reinstall warning
  instead.
- R-74RJN: An app more than one release-key rotation behind sees the verification-failure reinstall notice (known gap).

**Restart to update**

- R-82M7N: The restart entry point rechecks current eligibility, so a stale menu cannot restart into a withdrawal
  learned since it rendered.
- R-SQDGV: Restart to update quits the app the way closing its window does, leaving its supervisor running.
- R-K6TGZ: After Restart to update, the new main program replaces the previous version's supervisor in order; sessions
  and terminal-host terminals keep running and are adopted.

**The release-test override**

- R-B5G4J: Release tests can select a stable candidate before /latest names it by launching the app with
  `FARHELM_DESKTOP_UPDATE_LATEST=v<version>`.
- R-JRNFM: The override is captured once and shared by both triggers; it goes through the /latest parser, and an invalid
  value fails every check with no fallback to the site.
- R-J5S4Z: The override selects only a version; the newer-version comparison, the real download origin and the
  verification chain still apply.
- R-EDQ5V: The override reaches neither the installer nor the instance Restart to update opens.
- R-WVX02: Startup logs that the override is active; the UI wording is unchanged.

**Trust**

- R-J5C7V: The updater trusts only "which release is the latest" to TLS; a wrong answer can withhold updates or raise
  the reinstall notice, so the site's integrity matters for installed apps too (known gap).

## Rules

### R-V4RB9: No helm part

The updater runs in the same process as the window, which reaches it through its `UpdaterHandle`.

enforced_by: review

### R-PVVC8: The activation gate

Beyond R-T6ZEB (the installed Mac app in this layout, not a build from main, checks for updates): all of these hold. The
running program is the main program of `~/Applications/Farhelm.app`, both sides canonicalized
(`farhelm_supervisor::app_bundle::bundle_contents_of_main_program` recognizes the layout); that bundle has
`Contents/Versions/`; and the compiled version is a release rather than a development build. The same gate keeps the
desktop smoke test and Linux CI off the network.

Why: `scripts/install.sh` only ever writes that one path, so an app running from anywhere else would install every day
and never see its own Installed record change.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::the_updater_runs_only_for_the_installed_release_bundle,
test:crates/farhelm-desktop/src/updater.rs::a_symlinked_path_to_the_installed_bundle_counts

### R-K1TMQ: No updater, no update surfaces

Beyond R-VA304 (where no updater runs the readout is plain text without the refresh glyph): the handle exists only when
the updater started, which is how every surface knows whether to offer anything update-related at all.

enforced_by: review

### R-36BCY: Who provides the highlights check

Beyond R-MQ7CY (after an upgrade to a stable release the installed Mac app can show What's new at window start): the
check is the What's new dialog's data. Other apps do not provide it.

enforced_by: review

### R-0Z1WY: Which runs publish progress

Beyond R-KQ5YV (automatic update work that no user joins shows no progress; only its qualifying failures show): an
unjoined automatic run does not publish its working activity, and it can retain an earlier failure notice while it
works.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_automatic_check_installs_a_newer_release_silently,
test:crates/farhelm-desktop/src/updater.rs::a_request_during_an_automatic_run_joins_it,
test:crates/farhelm-desktop/src/updater.rs::automatic_notice_survives_failed_runs_and_dismissal_until_a_new_qualifying_failure

### R-B4A43: How long the reinstall notice lasts

Beyond R-VJ0SC (a release that fails verification is never installed, and the readout warns that this Farhelm must be
reinstalled): the notice stays while the app runs, until a later check verifies and installs or finds nothing newer, or
the Installed record changes to a version newer than the running one (the user followed it, and the update marker now
asks for the restart). Since it lives in memory, a relaunched app shows it again once a check fails the same way, which
with automatic updates on is the startup check.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_unverifiable_release_leaves_a_lasting_reinstall_notice,
test:crates/farhelm-desktop/src/updater.rs::a_reinstall_from_a_terminal_clears_the_notice, review

### R-ZYV1J: No automatic inline notice for verification refusals

enforced_by: test:crates/farhelm-desktop/src/updater.rs::automatic_verification_failure_keeps_only_the_reinstall_warning

### R-74RJN: An app too many key rotations behind

Known gap: such an app cannot verify new releases and must be reinstalled.

enforced_by: review

### R-82M7N: Restart rechecks eligibility

enforced_by: review

### R-SQDGV: Restart to update quits normally

Beyond R-R5MY8 (Restart to update quits Farhelm and opens it again on the new version; sessions keep running): the app
quits after it has spawned the relaunch helper (R-6XQYA).

enforced_by: review

### R-K6TGZ: The supervisor handover after Restart to update

The new main program finds the previous version's supervisor by its record, running another program file than its own,
and replaces it in order (R-C6XH1, R-M2ZZ2). Terminals in terminal hosts keep running: the old supervisor's orderly stop
checkpoints them, and the new one adopts them from their hosts. The release brick test
(`releasing/mac-vm-test/BRICK-TEST.md`) exercises the real handover.

enforced_by: review

### R-B5G4J: Selecting a release candidate

The release tests are in `releasing/mac-vm-test/`.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::latest_override_preserves_both_triggers_and_version_order,
review

### R-JRNFM: The override is captured once and authoritative

The updater captures the override once, as an `Option<OsString>`, when it builds its dependencies; automatic and
on-demand checks share that probe. A present value goes through the same stable-tag parser as /latest, and an invalid
value, including one that is not UTF-8 or names a prerelease, fails every check.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_absent_latest_override_uses_the_site_each_time,
test:crates/farhelm-desktop/src/updater.rs::a_latest_override_is_authoritative_even_when_invalid,
test:crates/farhelm-desktop/src/updater.rs::a_non_text_latest_override_never_falls_back,
test:crates/farhelm-desktop/src/updater.rs::latest_override_preserves_both_triggers_and_version_order

### R-J5S4Z: The override changes only the version

enforced_by: test:crates/farhelm-desktop/src/updater.rs::latest_override_preserves_both_triggers_and_version_order,
review

### R-EDQ5V: The override stays with one launch

The installer's environment has every `FARHELM_*` variable removed (`SHARED/updater-installer.md`), and the relaunch
helper removes this override from its environment before it spawns the opener, so Restart to update returns the app to
the ordinary /latest probe.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::the_relaunch_command_removes_launch_only_settings,
test:crates/farhelm-desktop/src/updater.rs::only_farhelm_variables_leave_the_installer_environment

### R-WVX02: The override is logged, not shown

enforced_by: review

### R-J5C7V: What the updater trusts to TLS alone

Beyond R-R56KD (a release failing verification is not installed, and the app says to reinstall with the installer): a
wrong answer cannot make the updater run anything unsigned. It can withhold updates, by naming an old release, or, by
naming one that fails verification, put up the reinstall notice, whose recovery command trusts get.farhelm.io over TLS
alone. Anyone who controls the site can therefore get updating apps to ask their users to run that site's installer
unverified, so the site's own integrity still matters for installed apps, not only for fresh installs.

enforced_by: review
