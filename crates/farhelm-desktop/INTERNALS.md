# The desktop app process: internals

This file covers native integration, startup, supervisor replacement and the saved window frame. The GUI owns the window
side of the frame (`crates/gui/farhelm-gui/src/desktop.rs`). This crate drives the supervisor record and
identity-checked stop in `crates/farhelm-supervisor/src/managed_supervisor.rs`.

## Summary

**Where code goes**

- R-1CMFX: This crate supplies thin native glue missing from GPUI (status sounds, Mac keyboard navigation preference,
  macOS microphone capture with CoreAudio, AudioToolbox and AVFoundation, GIO download opening).
- R-YS429: The GUI's window side only forwards what the window reports and when it settles; the saved-frame rules live
  in this crate's `FrameKeeper`.
- R-EFNDQ: The desktop shell's native glue is the acknowledged manual-test gap; everything else must be coverable by
  tests without a human.

**Startup**

- R-CK10S: If the embedded helm task has ended, the app says on the startup-refusal surface, under its own title, that
  Farhelm stopped unexpectedly, and exits; there is no in-process helm restarter.
- R-GNYSX: After the second-launch check and before any runtime starts, the app runs the sessions' interactive login
  shell to learn the login PATH (a passwd lookup when `$SHELL` is unusable; how the shell runs in detail).
- R-H3HCV: The app gives the interactive login shell 30 seconds. On timeout it sends SIGKILL to the shell's process
  group and reaps the shell in the background if needed. A lookup error, unusable PATH or timeout refuses startup before
  bootstrap through R-8A7GJ. The refusal gives the reason, shell path, exit status and full OS spawn error when
  applicable, bounded single-line control-escaped stderr, remedy and, on timeout, the limit, without stdout or
  environment contents.
- R-FG4ZV: The app applies only PATH from the login shell, while it is still single-threaded; that reaches by-name tool
  lookups in the app, the embedded helm and a supervisor it starts.
- R-NGYT5: Restart to update and the missing-version reopen give the next app instance the PATH this instance inherited.
- R-PH6ZJ: Before serving, the embedded helm resolves any login PATH notice left by an earlier desktop version. A helm
  started without a desktop result leaves it alone. No launch creates or reopens one.
- R-JG7GH: At startup the app reads its installation's record through its own app folder before it resolves its version.
- R-QN65Y: If its own version's `farhelm` is gone but the same installation moved on to another version whose program is
  there, the app reopens itself once through a helper, marked with `FARHELM_DESKTOP_REOPENED`.
- R-80HT9: A reopened app whose installation id differs from the marker's refuses to start, and a reopened app never
  reopens again.
- R-5EKAR: On macOS the app raises its own soft open-file limit, best effort, before it starts the embedded helm, which
  holds one descriptor for every tunneled connection.

**Replacing the local supervisor**

- R-C6XH1: Without a matching record an answering supervisor is reused and only absence starts one; with one, the app's
  own supervisor is replaced when it was started from another program file or does not answer (after R-CDH7S's wait),
  and otherwise reused.
- R-XX1P7: A replacement does everything that could refuse before it stops the old supervisor: the new one's
  prerequisites, a `--version` run of its program, and opening its log.
- R-DQ15M: A discovery that fails outright counts as not answering only for the app's own supervisor; a foreign one is
  never replaced.
- R-CDH7S: An own supervisor running the current program that does not answer gets `MANAGED_SUPERVISOR_SERVING_WAIT` to
  answer before it is treated as wedged. One this launch started gets the same wait before the app refuses to open.
- R-M2ZZ2: The app stops an old supervisor with SIGTERM, kills it only after `ORDERLY_STOP_GRACE`, removes its record
  once it is confirmed gone, and then starts the new one.
- R-XQ8JT: A stopped supervisor counts as gone only when none of its threads can run; stops and launches wait for that,
  and one still exiting refuses the launch.
- R-WEQAE: The app starts its supervisor detached: in its own session, stdin and stdout on `/dev/null`, stderr appended
  to `supervisor.log` (mode 0600) in the state directory, which is moved aside at 16 MiB. If that supervisor exits
  during startup, the refusal names the log and quotes the error it wrote, if any. If it doesn't answer or connect in
  time, the refusal names the log.
- R-JGC69: `supervisor.log` is rotated only when a supervisor is about to start; a failed rotation falls back to
  appending.
- R-MPHND: The app does not pass `--exit-on-stdin-close` to its supervisor; the option stays for tests.
- R-F8CXT: A supervisor started by hand during a replacement races the new one; if it wins, this launch fails to start
  and the next launch reuses it (accepted gap).
- R-93MYF: A crash between spawn and record write leaves a supervisor the app treats as foreign, reused while answering
  and never replaced on update until it exits (accepted gap). On protocol mismatch, explain how to update an older app.
  For an older supervisor, explain its possible origins and how to stop the identified supervisor locally without
  rebooting (R-X4HJ6).

**The saved window frame**

- R-TFCB6: The window rectangle, maximized flag and optional stable display UUID are stored in desktop-window.json,
  version 3, in GPUI's logical pixels, separately from client credentials.
- R-YG515: A version 2 (physical-pixel) window record reads as unusable and takes the safe fallback once.
- R-K703W: Window persistence reuses bootstrap's resolved state directory, so it can never silently move to the current
  working directory.
- R-R7VWC: A missing window file keeps first-run defaults; a corrupt or unsupported record gets the centered safe size,
  fitted to the display. A valid record whose display or frame is unusable follows R-CXWY8.
- R-CXWY8: Where window positions are reported, a saved frame is restored at its saved position only if it fits entirely
  on its target connected monitor's full bounds (not its work area), checked without arithmetic overflow. When only the
  position or saved display is unusable, a usable saved size is centered on the target monitor instead of shrinking to
  the capped fallback.
- R-BPZK4: The saved frame is the window's origin with its content size.
- R-19MF7: On macOS each display is identified by its CoreGraphics UUID, so a window reopens on the display it was last
  ordinary or maximized on while that is connected, and otherwise on the primary one (gap for a display without a UUID
  in detail).
- R-3P5K0: On Wayland a reported position never replaces the remembered one; restore keeps a usable saved size and the
  maximized state and lets the compositor place the window.
- R-6M63Z: Fullscreen observations never replace the last ordinary frame or maximize state; a window restored maximized
  is not followed until it reports itself maximized.
- R-M9CM3: On macOS a window restored maximized is placed, hidden, at its ordinary frame and zoomed before it shows, so
  AppKit's next Zoom restores that frame.
- R-345Y1: On first launch keep the opening ordinary frame, or the safe default if already maximized, behind an
  immediate maximize. Save only the latest report after a second unchanged or on quit, whichever comes first. Write
  pending changes through a private sibling file and rename.
- R-RHD38: A crash within about a second of a move or resize can lose that change, parent-directory durability is best
  effort, and save failures only warn (accepted gaps).

## Rules

### R-1CMFX: Native glue lives here, thin

Mac status sounds use AppKit's `NSSound`. Linux opens saved downloads through GIO.

On macOS, AVFoundation handles microphone permission, CoreAudio lists inputs and AudioToolbox captures audio for the
GUI's `VoiceRecorder`. Linux refuses capture (R-VZAZZ).

enforced_by: review

### R-YS429: The frame rules live in `FrameKeeper`

The window side is `crates/gui/farhelm-gui/src/desktop.rs`; the rules are `FrameKeeper` in `window_state.rs`. The window
side reports the frame, the display it is on where the platform identifies one, whether the window is maximized (on
macOS within the zoom slack of R-DQP79) and fullscreen, and says when the window has settled. Which report becomes the
saved frame and display is decided only in the keeper.

enforced_by: review

### R-EFNDQ: The manual-test gap

enforced_by: review

### R-CK10S: An ended embedded helm ends the app

Beyond R-K4T2F (a helm that has ended inside the app makes the app say its helm stopped and exit): the app says so on
its existing startup-refusal surface (R-8A7GJ), with a title and words of its own instead of those for an app that
cannot start. They say that Farhelm stopped unexpectedly, that sessions keep running and to open Farhelm again, and then
say how the helm ended, with its error if it gave one.

enforced_by: test:src/lib.rs::an_ended_helm_says_farhelm_stopped_and_sessions_keep_running, review

### R-GNYSX: Learning the login PATH

On macOS and Linux the dynamically linked app falls back to local passwd lookup before starting the timer. The shell
runs in its own session with stdin and stdout on `/dev/null`. It passes PATH as one argument to `/bin/sh` to write a
private file. The app drains stderr, keeping a bounded prefix through exit or timeout including queued bytes. It never
waits for background jobs. On success it keeps the reader open while setting PATH single-threaded, then one thread
discards output until the last writer closes. Writers may pause if the buffer fills during the handoff. Nothing spools
to disk. On failure the app exits without a background reader.

enforced_by: test:src/login_path.rs::noisy_startup_preserves_the_shells_path_bytes,
test:src/login_path.rs::background_job_can_write_stderr_after_lookup,
test:src/login_path.rs::login_failure_reports_only_bounded_stderr_before_descendants_exit, review

### R-H3HCV: The lookup is bounded

The timeout covers the shell wait after the shell selection in R-GNYSX. If the kernel has yet to report the shell's exit
after SIGKILL, reaping runs in the background. On failure the refusal may include the shell path, exit status, OS spawn
io::Error and a bounded, control-escaped single-line excerpt of stderr (preserving R-8A7GJ's single-line stderr
contract), while omitting stdout and environment contents.

enforced_by: test:src/login_path.rs::timeout_ends_the_startup_process_group,
test:src/login_path.rs::login_failure_reports_only_bounded_stderr_before_descendants_exit,
test:src/login_path.rs::distinguishes_a_shell_that_cannot_start_from_one_without_a_path,
test:src/login_path.rs::slow_startup_can_finish_within_the_shell_deadline,
test:src/lib.rs::login_path_failures_refuse_before_bootstrap

### R-FG4ZV: Only PATH, applied early

No other variable from the login shell is applied. The lookups it reaches include those that libraries make.

enforced_by: review

### R-NGYT5: A relaunch gets the inherited PATH

The PATH goes to the next instance's opener.

Why: an app started with `open -n` inherits the opener's environment, and would otherwise take the login PATH as the
PATH it started with.

enforced_by: test:src/lib.rs::a_relaunch_gets_the_path_this_instance_was_started_with

### R-PH6ZJ: The lookup result and its notice

The app reaches the helm only on success (R-H3HCV). Resolution follows R-R41H3 and R-DEVQF.

enforced_by: test:crates/farhelm-helm/src/lib.rs::desktop_login_path_notice_tracks_startup_and_resolution, review

### R-JG7GH: The installation is read first

The record is read in `crates/farhelm-desktop/src/bundle.rs`; it is what a missing version is judged against (R-QN65Y).

enforced_by: review

### R-QN65Y: The reopen after a version moved on

Beyond R-2GE82 (the app opens itself again, once, if the same installation is still at its place on another version
whose program is there): the app compares the installation it read at startup with what is at the same place now. The
same installation id, a different Installed version and that version's program present mean the version moved on while
the app was starting. The app then runs a helper that waits for it to exit and then runs
`open -n --env FARHELM_DESKTOP_REOPENED=<installation id>` on the bundle, and exits.

enforced_by: test:src/bundle.rs::a_missing_own_version_reopens_only_into_the_same_installation_once,
test:src/bundle.rs::the_reopen_waits_for_this_app_and_marks_the_new_one

### R-80HT9: A reopen happens once, into the same installation

Beyond R-2GE82: the id differs when another installation was put at the place meanwhile.

enforced_by: test:src/bundle.rs::a_missing_own_version_reopens_only_into_the_same_installation_once, review

### R-5EKAR: The app raises its open-file limit

The new limit, and what happens when it cannot be raised, are those of R-HS9EM. A supervisor the app starts inherits the
raised limit, and one it reuses keeps the limit it has.

Why: macOS starts apps with a soft limit too low for the tunnel connection caps (R-8GDN4, R-ES0QW).

enforced_by: test:/crates/farhelm-supervisor/src/open_files.rs::the_soft_limit_is_raised_but_never_lowered, review

### R-C6XH1: Reuse or replace

The decision is `plan_local_supervisor` in `crates/farhelm-desktop/src/lib.rs`, made from the record and from discovery.
Program files are compared by resolved path, device and inode, not by version. Not answering at all means holding the
state directory without serving.

Why: every untagged build reports the same version, so versions cannot tell builds apart.

enforced_by: test:src/lib.rs::the_app_replaces_only_its_own_supervisor_and_only_when_it_must,
test:crates/farhelm-supervisor/src/managed_supervisor.rs::the_same_path_with_a_replaced_file_is_a_different_program

### R-XX1P7: Refuse before stopping anything

The prerequisites are a session program path the shell can use. The `--version` run is there because a file that cannot
run would otherwise look like a predecessor that does not answer.

enforced_by: test:src/lib.rs::a_replacement_refuses_a_program_that_does_not_run,
test:src/lib.rs::a_program_folder_holding_a_colon_fails_the_desktops_prerequisites

### R-DQ15M: A failed discovery

enforced_by: test:src/lib.rs::a_failed_discovery_counts_as_not_answering_only_for_the_apps_own_supervisor

### R-CDH7S: A silent supervisor may still be starting

Not answering covers nothing listening, a failed hello and a check that does not finish; none of them ends the wait
early. The app reuses the supervisor if it answers within the wait. Treating it as wedged afterwards, and so
interrupting it, relies on its startup work surviving a kill (R-XDD1K). For a supervisor this launch started, the
refusal gives the last error a check met, if any, and the supervisor's own exit ends the wait once the check under way
returns.

Why: before binding its socket a supervisor waits for the state directory or migrates its database, and after binding it
runs startup sweeps (the launch directory, the repository cache, attachment reconciliation) before it accepts.

enforced_by: test:src/lib.rs::waiting_for_the_apps_own_silent_supervisor_ends_on_answer_exit_or_deadline,
test:src/lib.rs::waiting_for_the_managed_supervisor_goes_on_after_a_failed_check,
test:src/lib.rs::waiting_for_the_managed_supervisor_gives_up_after_the_wait,
test:src/lib.rs::waiting_for_the_managed_supervisor_reports_its_exit

### R-M2ZZ2: Stopping the old supervisor

`ORDERLY_STOP_GRACE` is the output-client shutdown budget plus five seconds. `STATE_DIR_CLAIM_WAIT` covers the handover
to the new supervisor. Confirmed gone is R-XQ8JT.

enforced_by:
test:crates/farhelm-supervisor/src/managed_supervisor.rs::the_orderly_stop_is_sigterm_and_a_kill_needs_permission,
review

### R-XQ8JT: Gone means every thread has finished

Not that its main thread reads as exited: on Linux an exiting process's main thread can read as a zombie while its other
threads are still exiting, after a kill or an orderly exit alike, and until the last of them has finished the process
holds the state directory's lock and its socket (connections to which the kernel then resets unanswered). A stop that
finds the process already gone, or sees it go on its own, waits for that too. A launch whose record names a process that
reads as gone waits a few seconds for it to finish before it looks for a supervisor. A supervisor still exiting after a
stop's few seconds refuses the launch.

enforced_by:
test:crates/farhelm-supervisor/src/managed_supervisor.rs::a_stop_waits_for_every_thread_of_a_process_whose_main_thread_exited,
test:crates/farhelm-supervisor/src/managed_supervisor.rs::a_stop_refuses_while_a_thread_is_still_exiting_at_its_bound

### R-WEQAE: How the app starts its supervisor

Beyond R-Y06B7 (the app's local supervisor runs detached and survives quitting the app): detached as a Linux supervisor
runs under systemd, in a session of its own (`setsid`). A launch that starts a supervisor first moves a log of 16 MiB or
more aside as `supervisor.log.1`.

The quoted error is the one a failed `farhelm supervisor run` ends with (R-99TQH), the last in the log since this start,
on one line, bounded and control-escaped. When there is none, as after a panic or a kill, or the log cannot be read, the
refusal names the log without quoting an error and adds the advice in R-8A7GJ.

enforced_by: test:src/lib.rs::the_supervisor_log_is_appended_to_and_rotated_at_its_size,
test:src/lib.rs::an_exited_supervisor_is_reported_with_its_error_and_its_log,
test:src/lib.rs::waiting_for_the_managed_supervisor_gives_up_after_the_wait,
test:src/lib.rs::supervisor_readiness_deadline_bounds_a_server_that_never_answers, review

### R-JGC69: When the log rotates

enforced_by: test:src/lib.rs::a_failed_rotation_appends_to_the_kept_log,
test:src/lib.rs::the_supervisor_log_is_appended_to_and_rotated_at_its_size

### R-MPHND: No stdin tether

enforced_by: review

### R-F8CXT: A hand-started supervisor races a replacement

The two race for the state directory.

enforced_by: review

### R-93MYF: A crash before the record is written

Without the record the app cannot tell which launch left that process running. If the app is older, update the app
before reopening it. If the supervisor is older, a manual process can be stopped where it was started. Identify a
leftover app supervisor by its state directory. An SSH-installed service may restart a stopped process and needs the
platform's user service manager. The app leaves the choice to the user.

enforced_by: test:src/lib.rs::a_refusing_local_supervisor_ends_startup_with_its_state_and_remedy,
test:src/lib.rs::an_older_app_never_advises_stopping_the_newer_supervisor,
test:src/lib.rs::recovery_checks_the_user_service_before_stopping_it,
test:src/lib.rs::native_supervisor_refusals_escape_only_peer_fragments, review

### R-TFCB6: The window file

The record is versioned and lives in the app's state directory. It uses the logical pixels GPUI reports for windows and
displays alike. The optional `display` field holds the UUID of the display the window was last on. It is absent on
Wayland, and on macOS until a display with a UUID has been remembered. Moving to a display without one leaves the field
as it was (R-19MF7). A record without the field is valid, and on macOS it means the primary display. On macOS the
rectangle's origin is applied relative to the display the record names, or to the primary display when it names none.

enforced_by: test:src/window_state.rs::a_legacy_record_uses_the_primary_display,
test:src/window_state.rs::record_parser_rejects_corrupt_and_unsupported_state,
test:src/state.rs::a_write_replaces_the_record_privately, review

### R-YG515: Physical-pixel records are not converted

Why: GPUI reports no scale factor for a display, and a window's only once it is open, so a physical frame could not be
converted to logical pixels before the window opens, nor across displays with different scales.

enforced_by: test:src/window_state.rs::the_placement_restores_a_fitting_frame_and_falls_back_otherwise

### R-K703W: One state directory

Persistence uses the state directory bootstrap already resolved, so it cannot move to the current working directory if
path resolution fails again.

enforced_by: review

### R-R7VWC: Missing and unusable records

Beyond R-PQG7D (when a saved window comes back and what replaces it): a missing file is a first run, not evidence of a
bad frame.

enforced_by: test:src/window_state.rs::restore_frame_picks_default_saved_or_fallback_by_record,
test:src/window_state.rs::record_parser_rejects_corrupt_and_unsupported_state

### R-CXWY8: The fit check

Beyond R-PQG7D: where window positions are reported (not on Wayland, R-3P5K0), the complete saved frame must fit the
display it is restored on: the saved one if connected, otherwise the primary. The check uses that display's full bounds,
not its work area (GPUI's visible bounds). A saved size is usable if it is at least 320 by 240 and fits those bounds. If
the saved display is gone or the position does not fit, a usable size is centered there. The capped fallback applies
only when the size is not usable.

enforced_by: test:src/window_state.rs::sliver_and_oversize_are_rejected,
test:src/window_state.rs::removed_monitor_uses_bounded_primary_fallback,
test:src/window_state.rs::outer_frame_validation_rejects_decoration_sized_overflow

### R-BPZK4: Origin and content size

Why: GPUI opens a macOS window by its content rectangle.

enforced_by: review

### R-19MF7: macOS remembers the window's display

On macOS GPUI reports every display at the origin and a window's position relative to the display it is on, and opens a
window on the primary display unless told otherwise. A position therefore means something only together with its
display. The app saves the display's UUID with the frame and names that display when it opens the window. A settled
maximized report updates the remembered display while keeping the ordinary rectangle. A fullscreen report, or a
maximized one from a display without a UUID, changes neither.

Gap: a display whose UUID macOS does not give cannot be remembered. A window last on one keeps the display and origin
remembered before it (updating only its size), or uses the primary display when no display was remembered.

enforced_by: test:crates/gui/farhelm-gui/src/desktop/tests.rs::restore_names_the_secondary_display_by_uuid,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::mac_positions_require_an_identified_display_only_after_opening,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::following_the_window_reports_its_frame_at_once_and_on_every_change,
test:src/window_state.rs::restore_checks_only_the_named_display_or_its_replacement,
test:src/window_state.rs::the_display_follows_zoom_but_ignores_fullscreen_and_unknown_positions, review

### R-3P5K0: Wayland placement

Beyond R-4DY53 (on Wayland Farhelm keeps a usable saved size and the maximized state but leaves placement to the
compositor): Wayland reports no global window positions, so a reported position never replaces the remembered one.

enforced_by: test:src/window_state.rs::without_positions_only_the_size_is_kept_and_the_placement_centers_it,
test:src/window_state.rs::wayland_centers_size_without_saved_position

### R-6M63Z: Fullscreen and a restored maximized window

Beyond R-81K6B (a maximized window first appears zoomed, and Zoom returns it to the ordinary frame behind it): until a
window restored maximized reports itself maximized, its reports are not saved.

enforced_by: test:src/window_state.rs::maximize_keeps_the_ordinary_frame_and_fullscreen_is_not_saved,
test:src/window_state.rs::a_window_restored_maximized_is_followed_only_once_it_is_maximized,
test:src/window_state.rs::fullscreen_exit_preserves_maximized_state_for_the_first_close

### R-M9CM3: Opening zoomed on macOS

This is how R-81K6B is met on macOS, and it depends on the vendored GPUI's window opening
(`vendor/gpui_platform_macos/src/window.rs`): GPUI positions the hidden window at its ordinary frame and calls AppKit's
Zoom before showing it.

enforced_by: review

### R-345Y1: Writing the frame once it settles

macOS reports each step of a zoom's animation as an ordinary frame, which must not become the remembered one. The window
side says when the window has stayed unchanged for a second, so a drag is written once, when it ends.

Why: GPUI gives the quit handlers 200 ms in all, which rules out a single write on close; the steps of a zoom must not
be remembered.

enforced_by: test:src/window_state.rs::an_immediate_zoom_survives_the_first_quit,
test:src/window_state.rs::the_steps_of_a_zoom_never_become_the_ordinary_frame,
test:src/window_state.rs::reports_only_make_the_frame_pending_and_a_flush_writes_the_last_one, review

### R-RHD38: What a crash or a failed save can lose

The rename is atomic for readers. Failures warn without preventing startup.

enforced_by: review
