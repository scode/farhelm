+++
kind = "area"
scope = "Mac app self-update schedule and verification, interrupted-install recovery, signed advisories, update pill and Check now, What's new dialog and its record, local update policy per platform, updates never forced"
+++

# App updates

This part is how the installed Mac app keeps itself up to date: when it checks and installs, what it refuses to install,
how release advisories withdraw a release, what the version readout in the sidebar's top bar shows, how a user checks on
demand, and the **What's new in Farhelm** dialog after an upgrade. Remote hosts' updates are in the hosts parts; what
the installer itself promises is in the updater-installer shared contract and the install-local part.

## Summary

**Checking and installing**

- R-T6ZEB: The installed Mac app (in the standard layout, not a build from main) checks for the latest stable release
  shortly after start and again once a wall-clock day has passed since its last check. Opening a versioned Mac release
  elsewhere explains why this copy cannot update. Open a confirmed installation in Applications in your home folder,
  move the app back only if its place is empty, and check first in all other cases. Never replace anything.
- R-YPVHK: For a newer release, the app verifies signed checksums and the installer against compiled-in keys, then runs
  that installer pinned to the release in the background with no visible change.
- R-03PZA: While an installed update waits for restart, automatic checks refresh release information but install
  nothing; only an on-demand check replaces an unwithdrawn waiting update.
- R-E56Z2: Failed automatic update work is logged and retried at the next check, without changing the schedule.
- R-68QRQ: An install failure shows Check failed beside the version at once, with the reason in the hover; download
  failures after a good /latest probe count as install failures.
- R-2M1X2: A failed automatic probe shows Check failed only after probes have failed for at least three days in the
  current streak (streak rules in detail).
- R-ZJSF9: The self-updater follows the stable channel only; prereleases are not offered.
- R-FCGYX: The desktop self-update does not apply to a build from main, the desktop app on Linux, or remote hosts (which
  have their own Update actions and setting).
- R-0HWDW: A desktop setting, on by default, installs updates automatically; off stops startup/daily checks and
  background installs (one already under way: see detail), while on-demand checks and the red readout still work.
- R-8JGY2: Updates are never forced: desktop auto-updates can be turned off, an installed update waits for the next
  start, and remote hosts update only by action or setting.

**Releases that cannot be verified or installed**

- R-VJ0SC: A release that fails verification is never installed; the readout then warns that this Farhelm can no longer
  verify its updates and must be reinstalled (persistence rules in detail).
- R-R56KD: A release failing update verification is not installed, and the reinstall it asks for trusts get.farhelm.io
  over TLS alone (accepted).
- R-HQ7FJ: An app more than one key rotation behind cannot verify the latest release and must be reinstalled with the
  install script, which trusts TLS; the same is the recovery if both keys are lost.
- R-E5MAA: When the installer refuses because the installation is below its upgrade floor, the readout shows the same
  lasting reinstall warning with uninstall-then-install instructions (older apps: ordinary failure).

**The installation as the updater finds it**

- R-MGK8H: Every update check first reads the installation as the installer left it, under the same lock that installs
  and uninstall take.
- R-D93D2: After an interrupted install or uninstall, the updater installs nothing and the readout shows the reinstall
  mark with the command that finishes it, until a check finds it complete.
- R-K3BGZ: Every way a check stops before installing (interrupted, busy, unreadable installation) still reads release
  advisories, so withdrawals show and a withdrawn waiting update loses its restart offer.
- R-0711V: An installation record that exists but cannot be read is shown as a failed check. When the app's place holds
  no installation with a record, a user's check says that this copy can't be updated; an automatic one stays quiet.
- R-SKPW1: A concurrent install/uninstall, or one changing the installation mid-update, is not a failure: automatic
  checks retry about a minute later silently; a user's check says why it did nothing and leaves the automatic schedule
  as it was.
- R-2GE82: If the app's own version is gone at start, it reopens once on another version of the same installation if
  present; otherwise it refuses to start with one sentence (cases in detail).

**Release advisories**

- R-YNAR0: Every update check also reads the signed release advisories.
- R-DP6FW: When the running release was withdrawn, the version readout carries a warning whose hover includes the
  maintainer's reason.
- R-F3P3A: Automatic and on-demand checks never install a withdrawn target; a newer unwithdrawn release can still be
  installed normally.
- R-ZNCTS: A withdrawn update waiting for restart loses its red marker and Restart to update; its warning says manual
  recovery is required before restarting (known gap in detail).
- R-DCHSH: The updater installs nothing over a withdrawn waiting update, even on demand.
- R-N7N21: When a safe update waits while the running version was withdrawn, the readout keeps its red marker and also
  explains the withdrawal; withdrawal and reinstall warnings can coexist.
- R-ZMHKB: Release advisories are kept only for the current run, with no disk cache; after relaunch, withdrawals are
  relearned at the next check.
- R-CY56F: A later verified advisory file can lift a withdrawal; a missing file, failed download or invalid content
  keeps the last verified information and never blocks an allowed update.
- R-K3NRV: With automatic updates off there is no background advisory fetch; a withdrawal can be learned only through an
  on-demand check.
- R-WE41H: Advisories do not affect the standalone installer, the helm or remote hosts.
- R-9NH0P: Advisory replay protection and directives other than release withdrawal are outside this behavior (known
  gap).

**The version readout**

- R-NR7SZ: When the installed version is newer than the running one and not known withdrawn, the top bar shows a tinted
  red pill with an up-arrow and the running version (details in detail).
- R-97BKZ: In light mode the reminder flashes the pill between its tint and solid red with white text, including any
  warning mark.
- R-EJ3YB: The update reminder (bouncing arrow and pill brightening) plays when an update becomes ready and then every
  15 minutes during recent input (timing and motion rules in detail).
- R-R5MY8: Clicking the update pill opens a menu with Restart to update and What's new (release notes page in the
  browser). Before starting the restart, let the user cancel if the app would lose unfinished input covered by R-WP6AH
  and name the affected sessions. On proceeding, quit and reopen on the new version with sessions still running.
- R-VA304: Without a waiting update, selecting the version checks for updates, hinted by a dim refresh glyph; where no
  updater runs the readout is plain text without it.

**Checking on demand**

- R-A2W40: With an active updater, check on demand from the local host row's Update, Check for updates in Settings → App
  or the ? menu, or the version when it is a check button. Install a newer unwithdrawn release unless a withdrawn update
  waits (R-DCHSH).
- R-38TP3: A user-started or user-joined check spins the refresh glyph with Checking…, then Installing…; with no glyph
  while an update waits, a separate spinner shows progress.
- R-2NWB4: The Settings Check for updates button shows Checking… or Installing… while progress is reported and cannot be
  activated until it ends. A line under the version shows the updater's current outcome or warning (cases in detail).
- R-M0TFZ: Beside the version, Up to date shows for about five seconds; Check failed has a warning look and stays until
  the next check starts or the user clicks it, with the reason in the hover (exceptions in detail).
- R-C5R6A: An automatically shown failure (or a user failure replacing it) stays until a check succeeds, a newer version
  is installed, or the user dismisses it beside the version (more in detail).
- R-ZD7S5: An installed update takes over with the red readout; an up-to-date answer while an update waits shows nothing
  beside it; a failure to restart into an update stays in the hover only.
- R-CN3TN: Inline update progress and outcomes are announced to screen readers; spinners stop moving under reduced
  motion while the text remains.
- R-KQ5YV: Automatic update work that no user joins shows no progress; only its qualifying failures show.
- R-WJQWR: With an active updater, the desktop app's Settings has an **App** section with the version, **Check for
  updates** and the per-installation auto-update switch.

**What's new after an upgrade**

- R-MQ7CY: After an upgrade to a stable release, the installed Mac app can show What's new in Farhelm at window start,
  after any pending Announcements.
- R-JY252: The What's new header shows the last seen-or-skipped release and the running release (or only the running one
  without a record), with category marks and counts.
- R-WCPCH: What's new lists releases newest first with date and change totals; each highlight has a category mark,
  optional headline and full text, plus Screenshot and All release notes links.
- R-KPTXP: The helm records the last release whose highlights were shown or skipped, and the app shows releases newer
  than the record through the running one (initial-record rules in detail).
- R-ER69Z: If the highlights request fails or the feed omits the running release, the app logs the failure and keeps the
  record for a later launch.
- R-8863Y: If the user starts working or another prompt takes focus before highlights arrive, the app does not show the
  dialog over it and leaves focus and the record alone.
- R-N7NPB: Got it, the ×, and Escape close What's new and record the running release.
- R-E34JP: Don't show again also turns off upgrade highlights; if the helm refuses the opt-out, a window notice says how
  to retry in Settings.
- R-2KD8R: While highlights are off, newer releases are skipped and recorded; turning them on in Settings resumes from
  the next upgrade.
- R-C87GV: The upgrade highlights check works with automatic updates turned off.
- R-RFQ5K: On an installed stable Mac release, App offers **Show what's new after updates** (on by default); the helm
  shares it and the last shown or skipped release.
- R-SFWZ0: Recording an ordinary dismissal of upgrade highlights is best effort; after a failed save they can reappear
  at a later window start or reset.

## Rules

### R-T6ZEB: When the app checks

The installed Mac app keeps itself up to date, the way Chrome does. It applies to an app running from
~/Applications/Farhelm.app in the standard install layout, not to a build from main. Because the interval is a day of
wall-clock time, a Mac that sleeps overnight still checks about daily.

Opening a versioned Mac release outside its installed location visibly explains that this copy cannot update there. Tell
the user to quit and reopen Farhelm from Applications in their home folder. If a complete, readable installation with an
Installed version is already there, explain that this is another copy. Otherwise tell them to move Farhelm.app back only
if its place is empty, to check first if that is uncertain or something else is there, and never to replace anything.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::automatic_checks_follow_the_wall_clock_daily,
test:crates/farhelm-desktop/src/updater.rs::a_moved_release_hands_the_window_only_location_advice,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_moved_apps_warning_leaves_the_last_session_and_rail_foot_reachable,
test:crates/gui/farhelm-gui/src/bootstrap.rs::the_moved_app_warning_reaches_the_window_without_an_updater,
test:crates/farhelm-desktop/src/updater.rs::the_updater_runs_only_for_the_installed_release_bundle

### R-YPVHK: Verify, then install in the background

The installer runs pinned to that release and is handed the verified checksums. Nothing on screen changes while it
works.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::a_verified_release_runs_its_installer_with_the_signed_checksums,
test:crates/farhelm-desktop/src/updater.rs::an_automatic_check_installs_a_newer_release_silently

### R-03PZA: A waiting update holds back automatic installs

Waiting means the installed version is newer than the running one. The automatic check still refreshes /latest and the
advisories.

Why: holding back avoids a third version replacing the folder of the one still running. The installer keeps only the
installed version, the version it replaced and the running one, and the running one is recorded by a supervisor this app
may not own.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::waiting_updates_keep_the_daily_metadata_schedule,
test:crates/farhelm-desktop/src/updater.rs::one_update_waits_at_a_time_unless_the_user_asks

### R-E56Z2: Failed automatic work retries on schedule

enforced_by: review

### R-68QRQ: Install failures show at once

Optional advisory failures are only logged.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::automatic_success_and_first_probe_failure_stay_quiet_but_install_failure_shows,
test:crates/farhelm-desktop/src/updater.rs::install_failures_show_the_cause_or_the_unchanged_record,
test:crates/farhelm-desktop/src/updater.rs::advisory_failures_never_block_updates_or_leave_the_worker_busy

### R-2M1X2: The probe failure streak

The three days are measured from the first failure in the current streak; a failed automatic probe starts the streak if
none exists. Any successful probe, automatic or on demand, ends the streak, even if the install that follows fails. The
streak start survives restarts. A missing value means no streak. A start in the future, or a clock that moved backwards
from the preceding probe, resets the start to now on a failed check. Turning automatic updates back on clears the
streak. A gap with no checks (sleep, quit, or automatic updates off) starts no clock on its own. A failed automatic
install, including a download after a successful probe, shows at once (R-68QRQ), and the next check tries again on the
unchanged daily schedule.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::automatic_probe_failures_show_at_the_exact_three_day_boundary,
test:crates/farhelm-desktop/src/updater.rs::backwards_and_future_clocks_restart_the_failure_streak,
test:crates/farhelm-desktop/src/updater.rs::probe_failure_persistence_survives_restart_and_file_failures_remain_live,
test:crates/farhelm-desktop/src/updater.rs::re_enabling_automatic_updates_clears_the_streak_even_during_a_probe,
test:crates/farhelm-desktop/src/updater.rs::a_long_gap_without_checks_does_not_start_an_offline_notice_clock,
test:crates/farhelm-desktop/src/updater.rs::install_failure_ends_the_probe_streak_and_equal_later_failure_reappears

### R-ZJSF9: Stable channel only

enforced_by: test:crates/farhelm-desktop/src/updater.rs::a_stable_release_version_has_no_prerelease_or_build_metadata,
review

### R-FCGYX: Where self-update does not apply

Remote hosts have their own Update actions and the separate **Update remote hosts automatically** setting.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::the_updater_runs_only_for_the_installed_release_bundle,
test:crates/gui/farhelm-gui/src/desktop/updates/tests.rs::with_no_updater_nothing_runs_and_nothing_is_offered, review

### R-0HWDW: The automatic updates setting

The switch is in the desktop settings dialog. With it off, the red readout still appears for a version installed by
hand, and the user updates through an on-demand check or by running the installer. Turning it off also stops a
background update whose installer has not started yet, unless the user has asked for a check meanwhile; an installer
that has already started finishes, its download of the new version included.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::automatic_updates_default_to_on_but_require_readable_state,
test:crates/farhelm-desktop/src/updater.rs::turning_automatic_updates_off_leaves_on_demand_checks_working,
test:crates/farhelm-desktop/src/updater.rs::turning_automatic_updates_off_stops_an_update_still_downloading,
test:crates/farhelm-desktop/src/updater.rs::a_version_installed_by_hand_shows_up_on_the_next_wake

### R-8JGY2: Updates are never forced

Beyond R-03PZA and R-0HWDW: the desktop app installs new stable releases in the background by default, and with that
turned off the user updates by hand or pins a version with the installer. An installed update takes effect at the next
start of Farhelm, which **Restart to update** only brings forward. Remote hosts are updated by an explicit Update action
or by the separate automatic remote-host update setting, which starts on and can be turned off.

enforced_by: review

### R-VJ0SC: An unverifiable release and the reinstall warning

Since the app then cannot update itself, its version readout carries a warning saying that this Farhelm can no longer
verify its updates and must be reinstalled with the installer. The warning stays while the app runs, until a later check
verifies and installs or finds nothing newer, or a newer Farhelm is installed some other way. After a relaunch it
returns with the first check that fails the same way.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_unverifiable_release_runs_nothing,
test:crates/farhelm-desktop/src/updater.rs::an_unverifiable_release_leaves_a_lasting_reinstall_notice,
test:crates/farhelm-desktop/src/updater.rs::a_waiting_update_does_not_keep_a_stale_reinstall_notice,
test:crates/farhelm-desktop/src/updater.rs::a_reinstall_from_a_terminal_clears_the_notice

### R-R56KD: The reinstall trusts TLS

Beyond R-VJ0SC (the release is not installed and the app asks to be reinstalled): the installer, like any fresh install,
trusts get.farhelm.io over TLS alone.

Accepted gap: the reinstall path, and every fresh install, rests on TLS rather than the release signing keys.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_unverifiable_release_runs_nothing, review

### R-HQ7FJ: Falling behind the key rotation

The reinstall is `curl -fsSL https://get.farhelm.io/install.sh | sh`, which trusts get.farhelm.io over TLS and needs no
key.

enforced_by: review

### R-E5MAA: The upgrade-floor refusal

Accepted gap: apps released before this support show an ordinary install failure, with the installer's details in their
log.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::installer_statuses_keep_floor_refusal_distinct_from_retry_and_failure,
test:crates/farhelm-desktop/src/updater.rs::a_floor_refusal_keeps_uninstall_advice_until_a_newer_installation_arrives

### R-MGK8H: Each check reads the installation under the lock

enforced_by: test:crates/farhelm-desktop/src/updater.rs::no_install_without_a_readable_complete_snapshot,
test:crates/farhelm-desktop/src/updater.rs::an_update_hands_its_installer_the_locked_reads_expectation

### R-D93D2: An interrupted install pauses updates

Nothing is installed, automatically or on demand. The hover says that Farhelm does not update itself until the install
is finished and gives the installer command that finishes it; for an interrupted uninstall it says that running
uninstall again finishes it and that the installer keeps Farhelm.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_interrupted_installation_pauses_updates_with_a_notice

### R-K3BGZ: Every early stop still reads advisories

This covers a check that finds an interrupted install or uninstall, another install or uninstall running, or an
installation it cannot read, and every other way a check stops before installing.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::every_early_stop_still_reads_advisories_and_an_unreadable_record_is_shown,
test:crates/farhelm-desktop/src/updater.rs::an_interrupted_installation_still_reads_release_advisories

### R-0711V: An unreadable or missing installation

The second case is mostly an app that was moved or deleted while it ran; an app there without a record counts too. In
that case, neither a user's check nor an automatic one ends an earlier automatic failure (R-C5R6A), since nothing was
checked successfully.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::every_early_stop_still_reads_advisories_and_an_unreadable_record_is_shown,
test:crates/farhelm-desktop/src/updater.rs::a_check_without_an_installation_keeps_an_earlier_failure

### R-SKPW1: A busy or changing installation

Such a check does not count as the last check that R-T6ZEB's day runs from, whoever asked for it.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::a_busy_or_changed_installation_is_retried_quietly,
test:crates/farhelm-desktop/src/updater.rs::a_busy_user_check_keeps_the_automatic_schedule

### R-2GE82: The app's own version is gone at start

This happens when an update or uninstall removed it between the app opening and holding it. The app opens itself again,
once, if the same installation is still at its place on another version whose program is there. Otherwise its one
sentence says that Farhelm was uninstalled, that an install was interrupted and the installer finishes it, or to open
Farhelm again.

enforced_by:
test:crates/farhelm-desktop/src/bundle.rs::a_missing_own_version_reopens_only_into_the_same_installation_once,
test:crates/farhelm-desktop/src/bundle.rs::a_missing_own_version_refuses_the_same_way_before_and_after_resolution

### R-YNAR0: Checks read the advisories

enforced_by: test:crates/farhelm-desktop/src/updater.rs::withdrawal_checks_obey_trigger_privacy_and_probe_order

### R-DP6FW: A withdrawn running release

enforced_by: test:crates/farhelm-desktop/src/updater.rs::withdrawal_readout_preserves_activity_and_other_warnings,
review

### R-F3P3A: Withdrawn targets are never installed

The refusal comes before installation, on either trigger.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::withdrawn_targets_never_reach_the_installer

### R-ZNCTS: A withdrawn waiting update

This is a withdrawn version, newer than the running one, already installed and waiting for restart. Its red update-ready
marker and **Restart to update** are suppressed, and neither automatic nor on-demand checks replace it (R-DCHSH). The
version readout's hover carries the warning that manual recovery is required before restarting.

Known gap: an ordinary quit and relaunch can still open that withdrawn version, which is why the warning asks for manual
recovery first.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::withdrawn_waits_refuse_every_automatic_and_manual_replacement,
review

### R-DCHSH: Nothing over a withdrawn waiting update

Why: the updater cannot establish that replacing it would preserve local state.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::withdrawn_waits_refuse_every_automatic_and_manual_replacement

### R-N7N21: A withdrawn running version beside a safe update

The withdrawal warning shows independently of a waiting unwithdrawn update. When both warnings show, the hover gives
both reasons.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::withdrawal_readout_preserves_activity_and_other_warnings,
review

### R-ZMHKB: Advisories last one run

enforced_by: review

### R-CY56F: Lifting a withdrawal, and failed fetches

A missing file, a failed download or invalid signed content never causes a reinstall warning.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::withdrawals_survive_missing_and_failed_fetches_until_a_verified_lift,
test:crates/farhelm-desktop/src/updater.rs::advisory_failures_never_block_updates_or_leave_the_worker_busy

### R-K3NRV: No background advisories with automatic updates off

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::disabling_automatic_updates_stops_new_advisory_requests_unless_joined

### R-WE41H: Advisories are the desktop app's alone

enforced_by: review

### R-9NH0P: What advisories do not do

Known gap: there is no replay protection for advisories.

enforced_by: review

### R-NR7SZ: The update pill

"Update ready" is not an updater state: it is exactly this condition, whatever the updater is doing, however the newer
version got there (the app's own background install, or the installer run by hand in a terminal, which the app notices
within about a minute). The readout is in the sidebar's top bar. Its hover says which version is installed and that a
restart finishes the update. The tint deepens on hover.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::the_readout_is_red_exactly_when_a_newer_version_is_installed,
test:crates/farhelm-desktop/src/updater.rs::a_version_installed_by_hand_shows_up_on_the_next_wake,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::an_installed_update_turns_the_version_into_the_red_menu_toggle

### R-97BKZ: The light-mode flash

enforced_by: review

### R-EJ3YB: The update reminder

While the window is active, a brief bold bouncing arrow points to the pill and the pill brightens when an update becomes
ready, then every 15 minutes when there has been a click or keystroke in the last five minutes. A reminder due while the
window is inactive plays when it next activates. In an active but idle window it waits for input. When the top bar is
narrow or shows an update status beside the pill, only the pill brightens, with no arrow. With Reduce Motion on, the
pill stays visible without the animation.

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::reminder_starts_on_arrival_and_repeats_with_recent_input,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::idle_reminder_waits_for_a_press_without_retrying,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::activation_plays_a_reminder_due_while_inactive,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::narrow_and_busy_headers_keep_the_pulse_without_an_arrow,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::reduced_motion_leaves_the_pill_steady

### R-R5MY8: The update menu

Check for unfinished input (R-WP6AH) before starting the relaunch helper (R-SQDGV). Sessions keep running across Restart
to update, as they do across any quit. What's new opens `https://farhelm.io/docs/release-notes/` in the system browser.

enforced_by: test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::the_update_menu_offers_restart_and_whats_new,
test:crates/gui/farhelm-gui/src/desktop/updates/tests.rs::restart_to_update_quits_only_when_the_restart_started,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::restart_rechecks_sessions_and_update_before_relaunch

### R-VA304: The version is a check button

Hover and keyboard focus brighten the version and the glyph and turn the glyph a quarter. The reinstall warning keeps
its mark and the same check action. A build from main is an example of where no updater runs.

enforced_by: test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::the_idle_version_is_a_named_check_button,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::hover_and_keyboard_focus_brighten_the_version_and_turn_the_glyph,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::a_reinstall_warning_keeps_the_check_and_its_mark,
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_header_shows_the_wordmark_and_the_build_with_its_hover_help

### R-A2W40: Checking on demand

The local host row's Update (R-TSR6T in the hosts-ui part) and both Check for updates commands still check while an
unwithdrawn update waits. Selecting the version checks when it is a check button (R-VA304). The update pill opens its
menu (R-R5MY8). The result appears beside the version in the sidebar and under the version in Settings → App (R-2NWB4).
A check installs a newer unwithdrawn release if there is one, unless a withdrawn update waits (R-DCHSH).

Accepted: a third version can then replace a folder, because the user asked; with the default state directory the
running version's record still protects the version that is running.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::one_update_waits_at_a_time_unless_the_user_asks,
test:crates/gui/farhelm-gui/src/help_menu/tests.rs::check_for_updates_is_offered_only_with_an_updater_and_asks_it_to_check,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::in_the_desktop_app_the_local_hosts_update_asks_the_updater_to_check

### R-38TP3: Progress of a check the user sees

**Installing…** shows while a newer release installs. The glyph that spins is the readout's trailing refresh glyph when
the readout is a check button; when an update waits, the readout opens a menu instead and the separate spinner carries
the progress. Both use the app's stepped animation and stop moving under reduced motion, while the progress words
remain.

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::a_visible_check_spins_the_glyph_and_shows_its_words,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::a_waiting_update_shows_progress_with_its_own_spinner,
test:crates/farhelm-desktop/src/updater.rs::a_request_during_an_automatic_run_joins_it

### R-2NWB4: Update progress and results in Settings

The line comes from the same updater state as the sidebar's readout: up to date, a failed check with its reason, an
update waiting for a restart, or the reinstall, interrupted-install or withdrawal warning. The sidebar's expiry and
dismissal do not hide it. It offers no restart of its own, and there is no line when there is nothing to report.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::app_version_checks_once_and_follows_the_updaters_busy_state,
test:crates/gui/farhelm-gui/src/settings/tests.rs::app_reports_a_waiting_update_alongside_a_check_failure,
test:crates/gui/farhelm-gui/src/settings/tests.rs::app_keeps_the_warning_after_the_outcome,
test:crates/gui/farhelm-gui/src/settings/tests.rs::app_keeps_results_after_sidebar_expiry_and_dismissal

### R-M0TFZ: Up to date and Check failed

Settings → App keeps both for as long as the updater reports them, except that a waiting update replaces Up to date
there too (R-2NWB4). Exceptions beside the version: an automatically shown failure stays longer (R-C5R6A); an up-to-date
answer yields to a waiting update, and a failed restart has no outcome beside the version (R-ZD7S5).

enforced_by: test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::up_to_date_shows_for_five_seconds,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::check_failed_stays_until_dismissed_or_the_next_check

### R-C5R6A: An automatic failure stays

A newer version installed by any route counts. Later unsuccessful work does not silently clear it. Dismissing it hides
it only beside the version; Settings → App still shows it (R-2NWB4). A user's check takes precedence with its progress
and outcome. After dismissal, a later automatic failure shows again only if it qualifies under the same rules. Selecting
the version retries.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::automatic_notice_survives_failed_runs_and_dismissal_until_a_new_qualifying_failure,
test:crates/farhelm-desktop/src/updater.rs::success_clears_automatic_notices_and_manual_failures_take_precedence,
test:crates/farhelm-desktop/src/updater.rs::an_external_install_clears_a_retained_automatic_failure

### R-ZD7S5: Outcomes beside a waiting update

enforced_by: test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::a_failed_restart_shows_nothing_inline,
test:crates/gui/farhelm-gui/src/update_readout.rs::inline_feedback_follows_activity_and_waiting_update_precedence

### R-CN3TN: Accessible progress

Hover wording explains the readout's check or restart action.

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::the_spinner_runs_only_while_something_spins_and_stands_still_under_reduced_motion,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::update_answers_are_announced_per_request, review

### R-KQ5YV: Unjoined automatic work is quiet

Its qualifying failures are those of R-68QRQ and R-2M1X2.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::background_readiness_never_becomes_user_completion,
test:crates/farhelm-desktop/src/updater.rs::automatic_success_and_first_probe_failure_stay_quiet_but_install_failure_shows

### R-WJQWR: The App section

The **Check for updates** button sits above the automatic-updates switch of R-0HWDW. Automatic updates are a setting of
that app installation, not a helm preference.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::app_is_listed_under_general_while_the_desktop_updater_runs, review

### R-MQ7CY: What's new after an upgrade

enforced_by: test:crates/gui/farhelm-gui/src/whats_new/tests.rs::announcements_precede_upgrade_highlights,
test:crates/farhelm-desktop/src/whats_new.rs::only_an_enabled_upgrade_needs_the_website

### R-JY252: The dialog's header

The category marks and counts describe the highlights in the dialog.

enforced_by: review

### R-WCPCH: The dialog's releases

**Screenshot** opens the entry on the Release notes page in the browser, when it has a screenshot. **All release notes**
opens the full page and leaves the dialog open.

enforced_by: test:crates/gui/farhelm-gui/src/whats_new/tests.rs::only_a_curated_opening_bold_sentence_is_a_headline,
test:crates/farhelm-desktop/src/whats_new.rs::screenshots_open_only_the_official_release_notes_page, review

### R-KPTXP: The helm's highlights record

A new helm starts at the release that created it. An older helm with no record starts with the running release's
highlights. Otherwise the app asks for the finalized highlights when the running release is newer than the record, and
shows the available releases between them, through the running release.

enforced_by: test:crates/farhelm-desktop/src/whats_new.rs::select_the_interval_up_to_the_running_release, review

### R-ER69Z: A failed highlights check

The record is not advanced.

enforced_by: test:crates/farhelm-desktop/src/whats_new.rs::the_feed_must_list_the_running_release_in_a_known_format,
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_failed_check_can_retry_and_all_dismissals_record_the_release

### R-8863Y: Highlights never interrupt the user

enforced_by:
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_leaves_a_newly_focused_prompt_alone,
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_stays_hidden_after_the_prompt_closes,
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_stays_hidden_once_the_user_typed

### R-N7NPB: Closing What's new records it

enforced_by:
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_failed_check_can_retry_and_all_dismissals_record_the_release

### R-E34JP: Don't show again

It also closes the dialog and records the running release, as Got it does.

enforced_by: review

### R-2KD8R: Highlights turned off

Turning them back on is not retroactive.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::enabling_upgrade_highlights_starts_from_the_running_release, review

### R-C87GV: Highlights without automatic updates

enforced_by: review

### R-RFQ5K: The What's new setting

enforced_by: review

### R-SFWZ0: Recording a dismissal is best effort

An ordinary dismissal is **Got it**, ×, or Escape.

enforced_by: review
