# The desktop updater: internals

Rules for changing the updater's worker, its requests to get.farhelm.io and farhelm.io, its persisted setting and
failure streak, and the Restart to update helper. The worker's decisions are tested through plain injected functions
(the network, the installer, the clock and the setting), so they run on any platform without a network or a real bundle.

## Summary

**Schedule and single flight**

- R-BYZY5: One worker thread does all update checks and installs, single-flight across triggers; an on-demand request
  during a run joins it and shows that run's outcome.
- R-SHDSH: The worker wakes about once a minute and re-reads the Installed record, which is how a terminal install shows
  up.
- R-HYJF9: With automatic updates on, check shortly after startup, a wall-clock day after the last check or if the clock
  reads earlier than the last check. Retry a busy automatic check next minute even if the clock changes or a user
  joined. A busy check the user started leaves the schedule intact, including retries (R-ZM85R).
- R-MYEV3: The scheduling last-check time is in memory only, separate from the persisted probe-failure streak; the check
  shortly after startup covers restarts.

**The latest-release probe**

- R-XFRT4: The latest stable version comes from a plain HTTPS GET of https://get.farhelm.io/latest: at most 256 bytes,
  within a 30 s timeout, exactly one line `v<stable version>`.
- R-BM94E: A prerelease or any malformed answer at /latest is refused rather than installed and counts as a failed
  check.
- R-ZMKSM: The latest-release probe is one function, so a later channel setting can replace it.

**Advisories**

- R-CTYXR: After every /latest probe attempt, including a failed one, the worker fetches /advisories and, when that
  returns a body, /advisories.minisig, HTTPS only, with streaming caps; an automatic check starts no further request
  once automatic updates are off (R-K3NRV).
- R-3WZRC: Each advisories request has a 15 s total deadline; the body cap is 64 KiB and the signature cap 4 KiB.
- R-ET8X0: Only an authenticated UTF-8 advisories body with the fixed header replaces the last good snapshot, for this
  run only.
- R-7DF2T: Advisory fetch failures are only logged as no new information and never block an allowed update, start an
  offline streak or set `needs_reinstall` (a body 404 is quiet).
- R-R1J4N: The advisories snapshot maps bare stable versions to bounded plain-text withdrawal reasons.
- R-FG2CB: The updater does not infer a safe automatic replacement of a withdrawn waiting version from the Running
  record; that waits for stronger evidence (accepted gap).
- R-DZ4ZG: Advisories change nothing about supervisor startup, the meaning of Running, the standalone installer, the
  helm, remote hosts, or directives other than release withdrawal.

**Failures and the reinstall warning**

- R-8J0G9: The worker distinguishes probe, install and verification failures.
- R-AXW72: Installer exit 76 (the source is below the target's upgrade floor) maps to the lasting reinstall warning with
  an uninstall-first remedy, not a busy retry.
- R-BZ2CF: Verification failures and upgrade-floor refusals share the reinstall warning and its clearing rules; neither
  is persisted, and the floor is not checked from metadata before downloading.

**The setting and the probe-failure streak**

- R-NBFN5: Automatic updates are `install_updates_automatically` in desktop-client.json (locked read-modify-write);
  missing means on, a read or parse failure means off.
- R-Z68F2: desktop-client.json may hold `automatic_probe_failure_since` as serde's UTC `SystemTime` object; absence
  means no streak; full precision is kept.
- R-VZ9HG: The streak is read once at startup and memory is authoritative after that; writes are best effort, a bad file
  means no known streak, and failed writes are only logged.
- R-XMSDR: Lock order: every streak write takes the shared status lock before the state file's lock, settings saves
  included.
- R-9Y26F: Successfully changing automatic updates from off to on clears the streak in memory and on disk; an in-flight
  failure cannot restore a stale start over that reset.

**Upgrade highlights**

- R-W8665: The desktop compares SemVer precedence before any request, so no highlights request is made unless newer
  highlights are due.
- R-5NKHW: The highlights feed is read from https://farhelm.io/whats-new.json through the updater's worker-side
  streaming reader: 2 MiB cap, 10 s deadline, no redirects.
- R-YFCCM: The feed reader requires the running release in the result, selects stable releases in range, and permits
  screenshot links only to the official Release notes page.

**Restart to update**

- R-6XQYA: Restart to update spawns a detached `/bin/sh` helper that waits about a minute for the app to exit, then
  opens the bundle, or gives up without opening anything.

## Rules

### R-BYZY5: One worker

Beyond R-0HWDW (on-demand checks work whatever the automatic-updates setting): the worker is `Engine` in
`crates/farhelm-desktop/src/updater.rs`. An on-demand request that arrives while a run is in progress joins it, and that
run's outcome is then shown as the user's.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::a_request_during_an_automatic_run_joins_it

### R-SHDSH: The minute tick

Beyond R-NR7SZ (the update pill appears once Installed is newer than the running version): a wake that is not due for a
check only reads that one small file.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::a_version_installed_by_hand_shows_up_on_the_next_wake

### R-HYJF9: The daily check follows the wall clock

With automatic updates on, check shortly after startup and again 24 hours of wall-clock time after the last check
started (R-T6ZEB). A clock that now reads earlier than that start also makes a check due.

When an automatic check ends busy, retry on the next minute tick while automatic updates are on (R-ZM85R). This holds
even if the clock moved back into the previous 24-hour interval or a user joined the check. A busy check the user
started leaves both the daily deadline and any pending retry alone.

Why: a plain 24-hour timer would not do, because the timers on macOS stop counting while the Mac sleeps.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::automatic_checks_follow_the_wall_clock_daily,
test:crates/farhelm-desktop/src/updater.rs::a_busy_user_check_keeps_the_automatic_schedule,
test:crates/farhelm-desktop/src/updater.rs::busy_retries_survive_clock_corrections_until_a_check_completes,
test:crates/farhelm-desktop/src/updater.rs::joining_a_busy_automatic_check_keeps_its_retry_automatic,
test:crates/farhelm-desktop/src/updater.rs::a_busy_or_changed_installation_is_retried_quietly, review

### R-MYEV3: The last-check time is not persisted

enforced_by: review

### R-XFRT4: The /latest probe

A final newline is allowed. The site's side of /latest is `SHARED/release-site.md`'s.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::the_latest_release_comes_from_the_site, review

### R-BM94E: Only a stable tag is accepted

Beyond R-ZJSF9 (the updater follows only the stable channel): /latest never names a prerelease, so one named there is
refused, and so is anything else that is not exactly the one-line stable form.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::the_latest_release_comes_from_the_site,
test:crates/farhelm-desktop/src/updater.rs::a_stable_release_version_has_no_prerelease_or_build_metadata

### R-ZMKSM: One probe function

The function is `probe_latest_release`.

enforced_by: review

### R-CTYXR: Advisories follow every probe

Beyond R-YNAR0 (every update check also reads the signed release advisories): the fetches follow the probe attempt
whatever its outcome, under the same HTTPS-only streaming cap boundary as the probe. The signature is requested only
beside a returned body (a body 404 is quiet absence). Under R-K3NRV, an automatic check whose setting is turned off
starts no further request; one already started may finish.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::every_early_stop_still_reads_advisories_and_an_unreadable_record_is_shown,
test:crates/farhelm-desktop/src/updater.rs::withdrawal_checks_obey_trigger_privacy_and_probe_order,
test:transport_tests.rs::the_production_client_refuses_non_https_urls,
test:crates/farhelm-desktop/src/updater.rs::disabling_automatic_updates_stops_new_advisory_requests_unless_joined,
test:crates/farhelm-desktop/src/updater.rs::turning_automatic_updates_off_stops_an_update_still_downloading, review

### R-3WZRC: Advisory deadlines and caps

enforced_by: test:transport_tests.rs::statuses_caps_and_truncated_bodies_use_the_real_fetch_boundary,
test:transport_tests.rs::a_nonresponding_peer_hits_the_client_deadline

### R-ET8X0: What replaces the snapshot

Beyond R-ZMHKB (advisories are kept only for the current run): the fixed header is `farhelm advisories`.

enforced_by: test:advisories.rs::only_valid_text_and_the_fixed_header_can_replace_memory,
test:advisories.rs::authentication_refuses_every_wrong_envelope

### R-7DF2T: Advisory failures are no new information

Beyond R-CY56F (a missing file, a failed download or invalid content keeps the last verified information and never
blocks an allowed update): a body 404 is quiet absence. A missing signature beside a body, every other HTTP status, a
transport or body failure, and an authentication or content refusal are logged as no new information. None of these
starts an offline (probe-failure) streak or sets `needs_reinstall`.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::advisory_failures_never_block_updates_or_leave_the_worker_busy,
test:advisories.rs::optional_fetch_distinguishes_absence_from_invalid_publication,
test:transport_tests.rs::statuses_caps_and_truncated_bodies_use_the_real_fetch_boundary

### R-R1J4N: The snapshot

Bare means without the `v`.

enforced_by: test:advisories.rs::reasons_drop_controls_and_stay_bounded,
test:advisories.rs::malformed_directives_are_ignored_without_losing_valid_ones

### R-FG2CB: No downgrade inferred from Running

Beyond R-DCHSH (the updater installs nothing over a withdrawn waiting update, even on demand): the Running record is
`running-version` in the supervisor's state directory. Automatic replacement needs stronger attempted-version evidence.

Why: a supervisor can migrate its database and then fail before publishing the Running record, so an old or missing
record is not evidence that no newer program touched state.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::withdrawn_waits_refuse_every_automatic_and_manual_replacement

### R-DZ4ZG: What advisories do not touch

Beyond R-WE41H (advisories do not affect the standalone installer, the helm or remote hosts): supervisor startup and the
meaning of Running are unchanged too, and an unknown directive does nothing.

enforced_by: test:advisories.rs::a_future_file_authenticates_and_ignores_unknown_directives, review

### R-8J0G9: Three kinds of failure

They differ in visibility and lasting effect: R-0Z1WY, R-ZYV1J, R-B4A43 and R-AXW72.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::automatic_success_and_first_probe_failure_stay_quiet_but_install_failure_shows,
test:crates/farhelm-desktop/src/updater.rs::automatic_verification_failure_keeps_only_the_reinstall_warning

### R-AXW72: The upgrade-floor refusal

Beyond R-E5MAA (an upgrade-floor refusal shows the same lasting reinstall warning with uninstall-then-install
instructions): exit 76 is how the installer says the installed source cannot meet the target's upgrade floor, and the
remedy is to uninstall first and then run the installer command. The installer's exit statuses are
`SHARED/updater-installer.md`'s.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::installer_statuses_keep_floor_refusal_distinct_from_retry_and_failure,
test:crates/farhelm-desktop/src/updater.rs::a_floor_refusal_keeps_uninstall_advice_until_a_newer_installation_arrives

### R-BZ2CF: One warning for both causes

The ordinary clearing rules (R-B4A43) apply to either cause. The floor refusal is learned from the installer's exit.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::a_floor_refusal_keeps_uninstall_advice_until_a_newer_installation_arrives,
review

### R-NBFN5: The automatic-updates setting

Beyond R-0HWDW (the setting is on by default): the read-modify-write is that file's locked one.

Why: a saved opt-out must survive a failure to read it.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::automatic_updates_default_to_on_but_require_readable_state,
test:crates/farhelm-desktop/src/state.rs::the_automatic_updates_setting_survives_other_writes

### R-Z68F2: The streak field

The object has UTC `secs_since_epoch` and `nanos_since_epoch`. Old clients ignore the added field.

Why: exact precision avoids showing a notice early at the three-day boundary.

enforced_by: test:crates/farhelm-desktop/src/state.rs::the_probe_failure_streak_is_optional_precise_and_compatible,
test:crates/farhelm-desktop/src/updater.rs::automatic_probe_failures_show_at_the_exact_three_day_boundary

### R-VZ9HG: Reading and writing the streak

Beyond R-2M1X2 (the streak start survives restarts; a missing value means no streak): writes go through the existing
atomic writer. A missing, unreadable or malformed file supplies no known streak, with no per-field tolerance. A failed
write neither stops checks nor undoes memory.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::probe_failure_persistence_survives_restart_and_file_failures_remain_live,
test:crates/farhelm-desktop/src/updater.rs::failed_streak_and_setting_writes_preserve_their_distinct_contracts,
test:crates/farhelm-desktop/src/state.rs::malformed_probe_streak_refuses_the_whole_file

### R-XMSDR: Lock order

The shared status holds the streak under its lock.

enforced_by: review

### R-9Y26F: Re-enabling clears the streak

Beyond R-2M1X2 (turning automatic updates back on clears the streak): only a successful change clears it.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::re_enabling_automatic_updates_clears_the_streak_even_during_a_probe

### R-W8665: No request unless highlights are due

Beyond R-8YYQY (an app starting on a newer release with highlights on fetches the feed): the comparison is of the
running release against the saved record.

enforced_by: test:crates/farhelm-desktop/src/whats_new.rs::only_an_enabled_upgrade_needs_the_website

### R-5NKHW: Reading the highlights feed

Beyond R-8YYQY (a bare HTTPS GET with no redirects): the 2 MiB cap and the ten-second deadline, on the same streaming
reader the updater's other requests use.

enforced_by: review

### R-YFCCM: Selecting from the feed

Beyond R-KPTXP (the app shows releases newer than the record through the running one): a result without the running
release fails the check, and in range means newer than the saved record, through the running release.

enforced_by: test:crates/farhelm-desktop/src/whats_new.rs::the_feed_must_list_the_running_release_in_a_known_format,
test:crates/farhelm-desktop/src/whats_new.rs::select_the_interval_up_to_the_running_release,
test:crates/farhelm-desktop/src/whats_new.rs::screenshots_open_only_the_official_release_notes_page

### R-6XQYA: The relaunch helper

The helper runs in its own process group: a short `/bin/sh` script that waits, bounded at about a minute, for the app's
process to exit, then runs `/usr/bin/open` on the bundle.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::the_relaunch_helper_opens_the_bundle_after_the_app_exits,
test:crates/farhelm-desktop/src/updater.rs::the_relaunch_helper_gives_up_on_an_app_that_does_not_exit
