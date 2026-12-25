# Desktop integration in the GUI: internals

Rules for changing the app bar, the version readout and its update controls, the Send feedback dialog, the window side's
maximized check and the What's new dialog. The readout's words come from pure functions in
`crates/gui/farhelm-gui/src/update_readout.rs`, tested without a window; the product promises are the app-updates,
desktop-chrome-and-ui and feedback-announcements-help parts.

## Summary

**App bar**

- R-Z7WHP: The sidebar's app bar shows the window's own build.
- R-EH6F1: The app bar leads with the Farhelm wordmark, embedded byte for byte from the packaging wordmark files and
  drawn in the file for the current appearance; long versions ellipsize before the wordmark shrinks.
- R-S1EJY: In the macOS window the app bar is half of the title band, keeping the traffic lights clear and the window
  draggable; Settings and help live at the host rail's foot.

**Version readout and update controls**

- R-PHEPN: Where the updater is active and no update waits, the version is a keyboard-reachable check button running the
  Help menu's check, with a dim refresh glyph that turns on hover or focus and spins during a visible check.
- R-JRY5B: Once Installed is newer than the running version and not known to be withdrawn, the version and an up-arrow
  sit in a tinted red pill that toggles the update menu (Restart to update, What's new), with its own progress ring.
- R-VFSME: Hover deepens the update pill's tint; in light mode the hover wash uses darker red text and darker amber for
  the warning mark.
- R-CRVYB: The update reminder pulses the pill and bounces a bold 13 px arrow for about 2.5 s when an update becomes
  ready and every 15 minutes while the window is active and in use; it stays still under reduced motion.
- R-QY1EB: The reminder runs on a one-shot ticker deadline, a burst of animation ticks and a one-shot wake on the next
  click or keystroke, with no polling timer.
- R-NCGJ2: A verification warning keeps its leading mark and a press still retries; without an updater the version is
  plain text.
- R-SY0MN: The update menu and the `?` menu are drawn from the same menu pieces as the session row's menu.
- R-922JP: A release that fails verification gives the readout a lasting warning mark whose hover says to reinstall with
  the install command, whether the check was automatic or the user's.
- R-X71FE: A user-seen outcome stays in the hover until the next run; later failed runs do not clear a retained
  automatic failure, which a successful check or a newly installed version clears; dismissal hides only its inline
  words, not the hover reason; manual progress and outcome take precedence.
- R-VG59V: While an unwithdrawn update waits, the hover names the waiting version and that a restart finishes it; a
  failed user check then names both.
- R-CY02B: The updater's activity type is shared with the readout's presentation without changing the transitions the
  updater's worker publishes.
- R-H7RFS: Inline expiry and dismissal are keyed by activity and request identity, so Installed-record or
  reinstall-warning changes never stretch the timer or revive hidden text, and an earlier request's callback is
  rejected.
- R-6JCBQ: Successful readiness has hidden "Update ready" words in the live region while the red toggle owns the visible
  outcome; the live region is keyed by request.
- R-2F4JF: The inline status has a persistently mounted polite live region beside either version rendering; what it
  shows is bounded ellipsized text, the reduced-motion-aware spinner and a keyboard-accessible dismiss button for
  failures.
- R-NC66B: Hover words and version marks do not depend on the inline status's visibility.
- R-YCZ4C: The version's hover help comes from pure functions of the window's build and the updater's state:
  `version_help` without an updater, the updater's `readout` (through `idle_tooltip` when idle) with one, and
  `check_help` for the check button.
- R-WE2S2: A development window's hover says it is a development build; without an updater, a release window's hover
  only names its version.
- R-5B3R0: The check button's hover leads with its action before the updater's status, so a reinstall command still ends
  the text.
- R-VCW6N: An idle installed app's hover also explains that the readout turns red once a newer version is installed and
  then offers the restart menu.
- R-9C6M7: Opening the releases page from the update menu uses the same external-link path as the Documentation item.

**Send feedback**

- R-9V4W8: The app composes the whole feedback submission: message, optional contact, displayed version, `desktop`, and
  the operating system the app was built for.
- R-12DR7: The dialog makes the version and operating system fit the caps before displaying them, so the displayed value
  is the sent value and a cap never refuses it.
- R-P84NV: The feedback dialog's Send is disabled while a send is in flight.

**The window frame**

- R-DQP79: A macOS window within two points of its display's visible area counts as maximized, so a window sized by hand
  to fill the display may be remembered as zoomed (accepted gaps in detail).

**What's new**

- R-YRHGM: The window passes the helm's saved highlights release and highlights choice to the desktop's check after its
  other startup dialogs.
- R-FRNBV: The window receives highlights as plain, bold and code text runs; a leading bold run ending in `.`, `?` or
  `!` with text after it is the headline.
- R-4XXBE: The highlights dialog uses the shared command dialog components and keeps wrapping body text and inline
  styles for older and newly curated entries.
- R-RGVVH: The highlights header counts displayed highlights by category; release labels show the feed's full change
  totals.
- R-0MQQJ: A reset or a change to either shared highlights preference during the read retires the answer; a focus-taking
  layer opened during the read retires an answer that would show highlights, even if it already closed.
- R-Z5RXG: If saving the highlights opt-out fails, the notice center posts the refusal after the dialog closes.

## Rules

### R-Z7WHP: The app bar shows the window's build

The bar is `crates/gui/farhelm-gui/src/sidebar/header.rs`.

enforced_by:
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_header_shows_the_wordmark_and_the_build_with_its_hover_help

### R-EH6F1: The wordmark

The files are `packaging/farhelm-desktop/wordmark-dark.svg` and `packaging/farhelm-desktop/wordmark-light.svg`, the
brand files every use of the name as a mark shares; the bar draws the file for the current appearance's ground.

enforced_by: test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_wordmark_is_the_file_for_the_appearances_ground,
review

### R-S1EJY: The app bar in the title band

enforced_by: test:tests.rs::the_band_rows_are_48_high_at_the_top_and_the_app_bar_keeps_the_lights_clear, review

### R-PHEPN: The version as a check button

Beyond R-VA304 (selecting the version checks, hinted by a dim refresh glyph), the control is
`crates/gui/farhelm-gui/src/update_readout/view.rs`, runs the same check as the Help menu's Check for updates, and its
glyph brightens with the version and turns a quarter on hover or keyboard focus.

enforced_by: test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::the_idle_version_is_a_named_check_button,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::hover_and_keyboard_focus_brighten_the_version_and_turn_the_glyph,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::a_visible_check_spins_the_glyph_and_shows_its_words

### R-JRY5B: The red update pill

Beyond R-NR7SZ (the tinted red pill with an up-arrow), the pill is a toggle (`Tier::UpdateReady`) opening the update
menu, with a ring of its own for progress since the toggle has no glyph to spin.

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::an_installed_update_turns_the_version_into_the_red_menu_toggle,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::the_update_menu_offers_restart_and_whats_new,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::a_waiting_update_shows_progress_with_its_own_spinner

### R-VFSME: The pill's hover

Beyond R-97BKZ (the reminder's light-mode flash), this is the hover wash.

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::update_pill_warns_in_ink_that_reads_on_its_current_fill,
review

### R-CRVYB: The update reminder

Beyond R-EJ3YB (the reminder plays on readiness and every 15 minutes during recent input), the reminder is
`crates/gui/farhelm-gui/src/update_readout/view/reminder.rs`: its pulsing frames deepen the pill's tint (in light mode
to the solid danger fill with white text and warning mark), and the arrow is bold, 13 pixels, and bounces toward the
pill for about two and a half seconds.

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::reminder_starts_on_arrival_and_repeats_with_recent_input,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::reduced_motion_leaves_the_pill_steady

### R-QY1EB: The reminder's timing mechanism

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::idle_reminder_waits_for_a_press_without_retrying,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::activation_plays_a_reminder_due_while_inactive, review

### R-NCGJ2: Warning mark and the plain version

Beyond R-VA304 (no updater: plain text), the warning mark stays and the version still retries when pressed.

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::a_reinstall_warning_keeps_the_check_and_its_mark,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::in_the_header_the_readout_replaces_the_plain_version_while_an_updater_runs

### R-SY0MN: Shared menu pieces

enforced_by: review

### R-922JP: The reinstall warning

Beyond R-VJ0SC (a release failing verification is never installed and the readout warns), failing verification means no
key in the ring verifies its signature, its trusted comment names another version, or its install script does not match
the signed checksum; nothing is run. The hover says this Farhelm can no longer verify its updates and must be
reinstalled with `curl -fsSL https://get.farhelm.io/install.sh | sh` (`REINSTALL_COMMAND`).

Why: the app then cannot update itself, which the user must not discover by accident.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::an_unverifiable_release_leaves_a_lasting_reinstall_notice,
test:crates/farhelm-desktop/src/updater.rs::the_reinstall_notice_keeps_each_activity_and_ends_with_the_command,
test:crates/gui/farhelm-gui/src/update_readout.rs::the_warning_mark_survives_a_waiting_update

### R-X71FE: How long an outcome shows

Beyond R-C5R6A (an automatically shown failure stays until a check succeeds, an install or dismissal), the user-seen
outcome is up to date, or failed with its reason, and dismissal keeps the hover reason.

enforced_by:
test:crates/farhelm-desktop/src/updater.rs::success_clears_automatic_notices_and_manual_failures_take_precedence,
test:crates/gui/farhelm-gui/src/update_readout.rs::failure_dismissal_survives_refreshes_but_not_another_check,
test:crates/gui/farhelm-gui/src/update_readout.rs::inline_feedback_follows_activity_and_waiting_update_precedence

### R-VG59V: Hover while an update waits

Beyond R-NR7SZ (the waiting update's hover names the installed version and that a restart finishes it), a failed check
the user started then names both the waiting update and the failure.

enforced_by: review

### R-CY02B: Sharing the activity type changes no published transition

The activity type is `Activity` in `crates/gui/farhelm-gui/src/update_readout.rs`; the desktop app's updater
(`crates/farhelm-desktop/src/updater.rs`) publishes it as its state's activity. Sharing it with presentation changes
none of the transitions the worker publishes.

enforced_by: review

### R-H7RFS: Expiry and dismissal belong to the request

Expiry and dismissal belong to the readout component. The same activity-and-request pair rejects a callback or dismissal
from an earlier request, even when watch delivery skipped checking between identical answers.

enforced_by: test:crates/gui/farhelm-gui/src/update_readout.rs::expiry_belongs_to_one_success_not_the_next_check,
test:crates/gui/farhelm-gui/src/update_readout.rs::coalesced_identical_results_belong_to_different_requests

### R-6JCBQ: Hidden "Update ready" words

Keying the region by request makes an identical later phrase a new node, which is announced again.

enforced_by: test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::update_answers_are_announced_per_request,
review

### R-2F4JF: The inline status region

Beyond R-CN3TN (inline progress and outcomes are announced; spinners stop under reduced motion), the region is mounted
beside either version rendering, persistently. It repeats the words that show, holds R-6JCBQ's hidden words when those
apply, and is otherwise there but empty. It takes no room itself. It exists only in the desktop app, where an updater
runs.

enforced_by:
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::check_failed_stays_until_dismissed_or_the_next_check,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::the_spinner_runs_only_while_something_spins_and_stands_still_under_reduced_motion,
test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::update_answers_are_announced_per_request, review

### R-NC66B: Hover and marks ignore inline visibility

Inline expiry or dismissal changes neither the hover words nor the version marks.

enforced_by: test:crates/gui/farhelm-gui/src/update_readout.rs::inline_presentation_tracks_only_rendered_feedback

### R-YCZ4C: Hover help comes from pure functions

The functions are `version_help` in `crates/gui/farhelm-gui/src/sidebar/header.rs` for a window without an updater; the
updater's `readout` in `crates/farhelm-desktop/src/updater.rs`, through `idle_tooltip` in
`crates/gui/farhelm-gui/src/update_readout.rs` when idle, for one with an updater; and `check_help` in
`crates/gui/farhelm-gui/src/update_readout/view.rs` for the check button.

enforced_by: review

### R-WE2S2: Hover for a development or plain window

enforced_by:
test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_window_without_an_updater_names_its_build_without_update_advice,
review

### R-5B3R0: The check button's hover order

enforced_by: review

### R-VCW6N: The idle installed hover

enforced_by: test:crates/gui/farhelm-gui/src/update_readout.rs::the_idle_hover_escapes_the_build_and_explains_updates,
test:crates/farhelm-desktop/src/updater.rs::the_readout_is_red_exactly_when_a_newer_version_is_installed, review

### R-9C6M7: The update menu's What's new opens like Documentation

The update menu's What's new item opens the releases page (`RELEASE_NOTES_URL` in
`crates/gui/farhelm-gui/src/update_readout/view.rs`) through `cx.open_url`, the opener the Help menu's Documentation and
Release notes items use (`crates/gui/farhelm-gui/src/help_menu.rs`).

enforced_by: test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::the_update_menu_offers_restart_and_whats_new

### R-9V4W8: The app composes the submission

Beyond R-6M9NX (the dialog's fields and plain display), the version is the one the sidebar already shows, and the
operating system is the one the app was built for (macOS or Linux).

enforced_by: test:crates/gui/farhelm-gui/src/feedback/tests.rs::send_sends_exactly_what_is_shown_then_thanks_and_closes,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::the_attached_os_names_the_platform

### R-12DR7: Machine fields fit before display

The dialog shortens an over-long value, replaces control characters, and uses `unknown` for an empty one.

Why: the user cannot edit these fields, so a cap must never refuse them.

enforced_by: test:crates/farhelm-proto/src/feedback.rs::machine_fields_are_fitted_to_their_cap,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::send_sends_exactly_what_is_shown_then_thanks_and_closes

### R-P84NV: Send is disabled in flight

enforced_by:
test:crates/gui/farhelm-gui/src/feedback/tests.rs::nothing_closes_the_dialog_or_sends_again_while_a_send_is_out

### R-DQP79: The zoom slack

GPUI's own maximized check on macOS wants the window's size to equal the display's visible area exactly, and a zoom GPUI
made came out a point short of it (the history has the case), so a save would forget that the window was maximized.
Within two points each way (`ZOOM_SLACK` and `fills` in `crates/gui/farhelm-gui/src/desktop.rs`) therefore counts as
maximized on macOS; on other platforms GPUI's answer stands. The desktop crate's frame rules (R-YS429) take this answer
as reported.

Accepted gaps: a window sized by hand to fill the display can be remembered as zoomed. Whether the zoom GPUI makes
before showing the window also comes out a point short has not been checked on a Mac.

enforced_by: test:tests.rs::a_window_within_two_points_of_the_visible_area_fills_it, review

### R-YRHGM: The window starts the highlights check

Beyond R-JY252 (the header names the last seen-or-skipped release and the running one) and R-MQ7CY (What's new comes
after any pending Announcements): the window reads the helm's shared preferences for the saved release (the last release
whose highlights were shown or skipped) and the highlights choice (on or off), and passes both to the desktop's check
(`check` in `crates/gui/farhelm-gui/src/whats_new.rs`) once Welcome and Announcements have had their turn.

enforced_by: test:crates/gui/farhelm-gui/src/whats_new/tests.rs::announcements_precede_upgrade_highlights, review

### R-FRNBV: The headline

Beyond R-WCPCH (each highlight has an optional headline): the window gets each highlight as runs of plain, bold and code
text, and only a leading bold run ending in `.`, `?` or `!`, with visible text after it, is drawn as the headline
(`headline` in `crates/gui/farhelm-gui/src/whats_new/view.rs`). The run styles are also part of the feed format
(`SHARED/release-site.md`).

enforced_by: test:crates/gui/farhelm-gui/src/whats_new/tests.rs::only_a_curated_opening_bold_sentence_is_a_headline

### R-4XXBE: The highlights dialog's drawing

The dialog is `crates/gui/farhelm-gui/src/whats_new/view.rs`.

enforced_by: review

### R-RGVVH: Counts in the header and beside each release

Beyond R-JY252 (the header's category marks and counts describe the highlights in the dialog) and R-WCPCH (each release
shows its total changes): the header counts only the highlights displayed, while each release label carries the feed's
full change total for that release.

enforced_by: review

### R-0MQQJ: When the highlights answer is retired

Beyond R-8863Y (highlights never interrupt the user): the answer belongs to the UI session and the preferences that
asked for it. A reset during the read, or a change to either shared highlights preference (the saved release or the
highlights choice), retires it. A focus-taking layer opened during the read retires an answer that would show
highlights, even if that layer has closed by the time the answer arrives.

enforced_by:
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_leaves_a_newly_focused_prompt_alone,
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_stays_hidden_after_the_prompt_closes,
review

### R-Z5RXG: A refused opt-out after the dialog closed

Beyond R-E34JP (a refused opt-out gets a window notice saying how to retry in Settings): the dialog has already closed
when the save of Don't show again is refused, so the refusal goes to the notice center.

enforced_by:
test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_failed_check_can_retry_and_all_dismissals_record_the_release
