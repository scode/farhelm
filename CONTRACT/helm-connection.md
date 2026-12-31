+++
kind = "area"
scope = "App embeds the helm; no web UI or remote helm; the window-helm link as an infallible ordered stream; whole-window reset; one UI holds the seat; no per-request deadline; stale-frame input acceptance"
+++

# The window and its helm

This part is the link between the desktop app's window and the helm the app embeds: what the window may assume while the
connection holds, the one reset that handles every break, the seat that lets one UI at a time hold a helm, and which
input that arrives before the screen catches up is still carried out. The window's own focus rules are in the
keyboard-focus part, and how a question freezes what it showed is in the prompt's module contract.

## Summary

**The app and its helm**

- R-76AVN: Farhelm's one face is the native desktop app `farhelm-desktop` for macOS and Linux (Wayland), which opens the
  UI in its own window and runs the helm in its own process.
- R-BXZMA: The desktop app starts or reuses a local supervisor beside it, so the machine it runs on is a host.
- R-RH35H: The embedded helm serves only its own app's window.
- R-01SVB: A helm runs only inside the desktop app: it is no process of its own, lives and dies with the app on the Mac
  and on Linux, and no `farhelm` command starts or installs one.
- R-SDEVM: Farhelm has no web interface: it serves no browser UI.
- R-CVX6K: A remote helm (a desktop app attached to a helm on another machine) is not offered now, but the helm concept
  is kept so that one may be supported later.

**While the connection holds**

- R-E2H8W: While the connection holds, the helm receives the window's commands in the user's order, answers each
  promptly, and every change a command causes is on screen when its answer arrives.
- R-E830M: The GUI sets no per-request deadline; a command the helm leaves unanswered too long counts as a lost
  connection to the helm.
- R-97RYH: An action the user started is never lost silently: it completes and reports its outcome, or, when the
  connection breaks first, the reset's generic notice is its report.
- R-HTCR3: Terminal streams and file transfers use their own connections; a dropped stream or a failed transfer alone
  does not reset the window.

**The reset**

- R-PT9X1: When the connection breaks, for any reason, nothing recovers individual actions; the whole window resets, the
  same way however it broke.
- R-RPC8S: During a reset the window goes inert behind "Reconnecting to the helm…" and reconnects to the same helm,
  making at most one connection attempt at a time.
- R-J5DDH: Once reconnected, everything the window held from the helm is discarded and rebuilt from what the helm
  reports now; terminals re-attach and replay as on any reconnect.
- R-SWM7Z: One generic notice covers a reset: "Lost connection to the helm. Anything you did right before may or may not
  have gone through."
- R-2N7QS: The window neither tracks individual actions across a reset nor reports which outcomes are unknown, except
  that it reports an attachment upload by file name (detail) and keeps a dictated recording and says when its upload may
  have arrived (R-MC1DX). Separately, the helm reports late failures and unconfirmed outcomes in the notices bell after
  its 20-second host reply bound (R-W9SPS).
- R-YDC47: Work the helm already accepted carries on through a reset, and the session list shows its result.
- R-EYM56: A file transfer still in flight when the window resets is covered by the generic notice. An attachment upload
  is also reported by file name (R-2N7QS). A dictated recording is kept instead (R-MC1DX).
- R-TQH4R: A reset keeps the selected session by id if it still exists, and the app remembers the last terminal chosen
  in each session. Kept dictated recordings (R-3J7J9) and results waiting in the downloads list (R-9XT34) stay too.
- R-F15FJ: The window itself, its size included, is outside the reset; settings come back with the rest of what the helm
  reports.
- R-KD04V: Everything else starts over on a reset: open dialogs and menus, unsaved edits and half-typed launcher drafts
  are lost and never replayed, restored or merged back.
- R-8BYNK: Duplicate launches around a reset are accepted; the GUI keeps no launch request keys or retry rules against
  them (the command line's and agents' idempotency keys are unaffected).
- R-ZN7G5: If the helm refuses the app's own credential, the window says it cannot connect and offers Retry instead of
  reconnecting in a loop, without restarting the app.
- R-K4T2F: A reset never crashes the window or leaves it dead: it ends rebuilt or on the cannot-connect state with
  Retry, except that a helm that ended inside the app makes the app say so and exit.

**One UI at a time**

- R-JF0J0: A helm accepts one UI at a time and enforces it: the UI's connection is its seat, and a UI that connects
  takes the seat, displacing the one holding it.
- R-D7EJM: A displaced window says another window took over and goes wholly inert, terminals included; nothing in it
  reconnects until the user explicitly takes the seat back from that window.
- R-H8XBP: Only the helm's own word, on the window's live connection, that another UI took the seat counts as a
  takeover; a connection that merely drops is a reset.
- R-HCTK3: Agent approvals follow the seat: a window holding it counts as an open Farhelm window for approval requests,
  and a displaced or disconnected one does not.
- R-8TQGA: Farhelm adds nothing to cope with several UIs at once; enforcing the seat may be deferred if it ever gets
  complicated, but the assumption of a single UI may not.
- R-3CSGD: The seat is enforced, and the test harness exercises it, although with the embedded helm a second UI cannot
  arise today.

**Input that arrives before the screen catches up**

- R-G9KB0: By default a pointer or keyboard action uses the target, consent and preconditions of the frame the user was
  shown, or is ignored when that frame has not been shown yet or its target is no longer in view (exceptions in detail).
  A screen reader's press acts only if a mouse press at the middle of its control would reach that control; otherwise it
  does nothing.
- R-5NHH8: An action taken in the sub-second window before the screen updates, or in a dialog hidden behind another, may
  be carried out as delivered (accepted), except that typing during a new shell's startup is refused visibly, never
  forwarded, saved or replayed.
- R-MJERP: A Cancel and a submit of one dialog that arrive together before a redraw may still submit, and confirming a
  dialog that another one covers confirms that dialog (accepted).
- R-YT23K: Guards the spec names explicitly, such as the approval cards' 700 ms pause and the preconditions destructive
  questions carry, still hold against early input.
- R-XRNS6: A key or click may act before a frame shows an arriving background update, but destructive confirmations,
  launches that retire a session, and Restart with act only on the action and consent already shown.
- R-NX2GG: A control the screen still shows after its target changed may be used, as long as the helm refuses what is no
  longer valid or the result is trivially undone (accepted).
- R-P2EH0: Enter honors an arrow selection even after scrolling, except for a direct agent's permission answers
  (R-N40W8) and live permission settings (R-51AQN).
- R-QH32R: Scrolling changes nothing else: a highlighted choice no longer offered is still refused as stale, and a
  disabled or held one is refused as it would be in view.

## Rules

### R-76AVN: The desktop app is the one face

One control plane, one face: the desktop app opens the UI in its own window and embeds the helm in its own process, on
macOS and Linux alike.

enforced_by: review

### R-BXZMA: The app's machine is a host

enforced_by: test:crates/farhelm-desktop/src/lib.rs::the_app_replaces_only_its_own_supervisor_and_only_when_it_must,
test:crates/farhelm-desktop/src/lib.rs::waiting_for_the_managed_supervisor_returns_once_it_answers

### R-RH35H: The helm serves only its own window

Beyond R-0RTR8 (the window reaches its helm over loopback only, on a fresh port each launch, with credentials minted for
that launch): the helm the app embeds serves that app's window and no other client.

enforced_by: review

### R-01SVB: A helm runs only inside the desktop app

Beyond R-D81RN (the user runs exactly one helm, the one the desktop app embeds): the helm is not a separate process. It
lives and dies with the desktop app, on the Mac and on Linux, and no command starts or installs a helm.

enforced_by: review

### R-SDEVM: No web interface

Why: dropping the browser and everything it brings was a large part of the point of the native app.

enforced_by: test:crates/farhelm-helm/src/lib.rs::the_helm_serves_no_page_and_no_sign_in

### R-CVX6K: No remote helm now, but the helm stays a concept

Why: a remote helm may still be supported later, and keeping the helm as its own concept is what leaves that possible.

enforced_by: review

### R-E2H8W: An infallible, ordered stream

The window and its helm behave as if joined by an infallible, ordered stream. A host that does not answer in time is an
ordinary answer, such as that the host timed out, not a missing one.

Why: a failing stream is handled by one UI reset (R-PT9X1) instead, so that complexity is not spread all over the place.

enforced_by:
test:crates/farhelm-helm-client/tests/real_helm.rs::a_command_s_changes_are_applied_before_its_reply_resolves,
test:crates/farhelm-helm-client/src/channel/tests.rs::a_reply_resolves_only_after_the_changes_sent_before_it,
test:crates/farhelm-helm-client/src/channel/tests.rs::an_out_of_order_reply_breaks_the_channel, review

### R-E830M: No per-request deadline

Beyond R-PT9X1: the GUI gives no command a deadline of its own. A command the helm leaves unanswered too long counts as
a lost connection to the helm and goes through the reset.

enforced_by:
test:crates/farhelm-helm-client/src/channel/tests.rs::the_watchdog_counts_a_queued_command_from_its_admission, review

### R-97RYH: No action is lost silently

enforced_by:
test:crates/gui/farhelm-gui/src/session_tests.rs::a_command_lost_in_a_break_reports_nothing_and_the_notice_covers_it,
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_stop_whose_caller_left_keeps_its_tab_notice, review

### R-HTCR3: Streams and transfers break on their own

A dropped terminal stream reconnects on its own, and a failed upload or download is that transfer's own visible outcome.

enforced_by: test:crates/farhelm-helm-client/src/terminal/tests.rs::an_unanswered_ping_reconnects_the_stream, review

### R-PT9X1: One reset for every break

The causes include a dropped connection, a machine that slept and a helm that stopped answering. The reset's steps are
R-RPC8S, R-J5DDH, R-SWM7Z, R-TQH4R, R-F15FJ and R-KD04V.

enforced_by:
test:crates/gui/farhelm-gui/src/session_tests.rs::a_command_lost_in_a_break_reports_nothing_and_the_notice_covers_it,
test:crates/farhelm-helm-client/src/channel/tests.rs::an_unanswered_ping_breaks_the_channel, review

### R-RPC8S: Reconnecting to the same helm

In the embedded topology the window reconnects to the helm inside its own app.

enforced_by: test:crates/farhelm-helm-client/src/channel/tests.rs::failed_attempts_back_off_one_at_a_time,
test:crates/farhelm-helm-client/tests/real_helm.rs::a_dropped_connection_reconnects_with_a_consistent_snapshot, review

### R-J5DDH: Rebuilt from what the helm reports now

Terminals re-attach and replay from their supervisors. With a remote session open, breaking or stalling the window's
connection leaves the window inert behind "Reconnecting to the helm…"; it then rebuilds, shows the generic notice, and
the session and its terminal come back as the user left them.

enforced_by:
test:crates/farhelm-helm-client/tests/real_helm.rs::a_dropped_connection_reconnects_with_a_consistent_snapshot,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_reset_rebuilds_the_list_keeps_a_listed_selection_and_shows_a_dismissable_notice,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_reset_reattaches_the_surviving_selection, review

### R-SWM7Z: The generic notice

The notice covers the gap: something done just before the break may or may not have happened.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_reset_rebuilds_the_list_keeps_a_listed_selection_and_shows_a_dismissable_notice,
test:crates/gui/farhelm-gui/src/session_tests.rs::the_first_connect_posts_no_notice, review

### R-2N7QS: No per-action fate

The generic notice (R-SWM7Z) is the window's only report of what a break did to actions in flight, with two exceptions.
An attachment upload the break cut off is also reported after the reset, naming the file and saying whether it was sent
(`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, R-6YTCT), because an attachment never disappears silently
(R-EDBS2). A dictated recording is kept, and says when its upload may have arrived (R-MC1DX).

The helm saves a notice for an action covered by R-W9SPS that fails or can't be confirmed after the bound, even if the
window reset before the bound. A failure or unconfirmed outcome within the bound while the window was gone has only the
generic notice.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_close_cut_off_by_reset_reports_only_in_the_bell,
test:crates/gui/farhelm-gui/src/session_tests.rs::a_command_lost_in_a_break_reports_nothing_and_the_notice_covers_it,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_reset_reports_a_cut_off_upload_in_the_new_agent_terminal

### R-YDC47: Accepted work is the helm's

The work is the helm's, so it does not depend on the window that asked for it.

enforced_by:
test:crates/gui/farhelm-gui/src/operations_tests.rs::a_reset_drops_pending_completions_without_cancelling_the_helms_work

### R-EYM56: Transfers in flight at a reset

enforced_by: review

### R-TQH4R: What survives a reset

enforced_by: test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::a_reset_keeps_even_presented_results,
test:crates/gui/farhelm-gui/src/session_tests.rs::the_selected_session_survives_a_reset_only_if_it_still_exists,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_reset_restores_the_chosen_tab_on_its_new_stream

### R-F15FJ: The window and settings across a reset

The window is not part of the UI session. Settings are helm state, which is why they come back from the helm.

enforced_by: review

### R-KD04V: Everything else starts over

The user redoes what was lost. What the helm stores is not lost, a manual unread mark on the open session included
(R-91S3P).

enforced_by: test:crates/gui/farhelm-gui/src/session_tests.rs::a_reset_closes_open_dialogs_so_take_back_stays_reachable,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_reset_rebuilds_the_list_keeps_a_listed_selection_and_shows_a_dismissable_notice,
review

### R-8BYNK: Duplicates around a reset

A launch sent just before the drop may or may not have happened; after the reset the user sees the real list, and
launching again without looking can start a second session. Idempotency keys the command line and agents use are
unaffected (the agent command-line parts).

enforced_by: review

### R-ZN7G5: A refused credential

A refused credential takes something genuinely broken. The window shows a terminal "cannot connect" state with Retry,
not a reconnect loop.

enforced_by: test:crates/gui/farhelm-gui/src/session_tests.rs::a_refused_credential_waits_for_retry,
test:crates/farhelm-helm-client/src/channel/tests.rs::a_refused_credential_waits_for_retry,
test:crates/farhelm-helm-client/tests/real_helm.rs::a_wrong_credential_is_not_retried_until_the_user_asks

### R-K4T2F: A reset never kills the window

The cannot-connect state is R-ZN7G5's. When the helm inside the app has ended, the app says its helm stopped and exits,
since nothing restarts the helm inside a running app.

enforced_by: test:crates/farhelm-helm-client/src/channel/tests.rs::helm_ended_is_final,
test:crates/farhelm-desktop/src/lib.rs::an_ended_helm_says_farhelm_stopped_and_sessions_keep_running, review

### R-JF0J0: One UI holds the seat

Enforcing the seat is a small check when the helm accepts a UI connection.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::taking_the_seat_displaces_the_holder_and_its_release_keeps_the_successor,
test:crates/farhelm-helm-client/tests/real_helm.rs::a_second_channel_displaces_the_first_until_it_takes_back

### R-D7EJM: A displaced window

None of its terminals re-attaches either. Taking the seat back displaces the other window in turn.

enforced_by: test:crates/gui/farhelm-gui/src/session_tests.rs::a_displaced_window_waits_for_take_back_then_rebuilds,
test:crates/farhelm-helm-client/src/channel/tests.rs::a_displaced_channel_reconnects_only_on_take_back

### R-H8XBP: What counts as a takeover

A displacement message on a connection the window has already replaced does not count.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::a_displaced_channel_says_so_and_ends, review

### R-HCTK3: Approvals follow the seat

The seat is released when its connection ends and when another UI takes it over. The approval rules themselves are in
part `agent-cli-approvals`.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::approvals_follow_the_seat_through_connect_disconnect_and_takeover

### R-8TQGA: One UI is an assumption

Accepted gap: if enforcing the seat ever needs more than a small check when a UI connects, the enforcement may be
deferred; the code still assumes one UI.

enforced_by: review

### R-3CSGD: Why the seat is enforced today

A second UI cannot arise today because the helm is embedded in the app and its credential is handed only to that app's
window. The enforcement exists for a future remote helm.

enforced_by:
test:crates/farhelm-helm-client/tests/real_helm.rs::a_second_channel_displaces_the_first_until_it_takes_back

### R-G9KB0: Input acts on the frame shown

A drop lands where the pointer was released. A screen reader's press on a control that is covered or scrolled away there
neither presses what is on top nor scrolls the control into view.

Exceptions: Enter on an arrow-key highlight out of view (R-P2EH0), and a stale control the helm will refuse or whose
result is trivially undone (R-NX2GG). The accepted gaps R-5NHH8 and R-MJERP allow early input to act as delivered except
during shell startup (R-7KJS4).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::local_home_replaced_by_home_ignores_the_release,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::a_replaced_recent_folder_ignores_the_release,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::a_repointed_folder_keeps_the_two_history_rows_distinct,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::the_same_folder_on_another_installation_ignores_the_release,
test:vendor/gpui/tests/accessibility_press.rs::a_screen_readers_press_reaches_only_the_control_it_was_asked_of,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_screen_readers_press_on_the_page_behind_a_dialog_does_nothing,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_delete_shortcut_refuses_a_newly_drawn_unshown_session,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_footer_drawn_but_not_yet_shown_takes_no_press,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::an_entrys_button_ignores_presses_until_it_was_presented_available,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::page_keys_scroll_the_global_questions_region_from_its_focused_answer,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_that_takes_focus_scrolls_its_row_into_view,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::enter_reveals_a_yolo_answer_after_the_listing_changed,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::enter_reveals_a_yolo_answer_below_a_row_still_in_view,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::update_and_rerun_start_nothing_once_the_host_is_at_another_address,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_retry_pressed_before_the_redraw_does_nothing_once_its_meaning_changed,
review

### R-5NHH8: Sub-second early input

Accepted: confirmed by the maintainer on 2026-10-10. New terminal is an exception (R-7KJS4). Explain and discard input
until the shell is ready.

enforced_by: review

### R-MJERP: Cancel and submit together

Accepted: confirmed by the maintainer on 2026-10-10, in the same decision as R-5NHH8.

enforced_by: review

### R-YT23K: Named guards still hold

enforced_by: test:crates/gui/farhelm-gui/src/approvals/answers_tests.rs::a_press_during_the_pause_sends_nothing, review

### R-XRNS6: Early input before a background update

A launch that retires a session is Replace with. Restart with follows the same rule whatever its agent's status, though
only a working agent's restart asks for consent to stop work (R-6S5D7). Goal consent is separate (R-D5TWK).

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_confirmation_acts_only_on_what_it_showed,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_waits_until_its_free_source_is_shown,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_an_idle_agent_waits_until_its_free_source_is_shown,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_waits_for_the_template_repair_to_be_shown,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::restart_with_wakes_only_a_host_shown_asleep,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::replace_with_wakes_only_a_host_shown_asleep,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::source_yolo_answers_wake_only_a_host_shown_asleep,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_long_host_name_leaves_its_phase_on_screen, review

### R-NX2GG: Stale controls the helm will refuse

For example, a question left open on a sandbox that has since been suspended may still be answered and get the helm's
refusal, and a pin drag may land where the release puts it.

enforced_by: review

### R-P2EH0: Enter on an arrow-key highlight

For a live permission change, show the entire choice, scope and risk again before accepting a fresh Enter, even after an
arrow pick. The ordinary rule below applies to other settings.

An exception to R-G9KB0's out-of-view rule: an item the user highlighted with the arrow keys is their explicit choice.
The GUI does not prove after layout that the highlighted row is still visible before acting on it. For a direct agent's
permission request, an option scrolled even partly out of view must be shown again before Enter can answer it (R-7Q1B1).

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::permission_arrow_does_not_authorize_an_offscreen_choice,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_arrow_pick_scrolled_out_of_view_still_runs,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::ask_arrows_reveal_the_pick_and_enter_checks_it_after_reconnect_and_resize,
review

### R-QH32R: Scrolling changes nothing else

enforced_by: review
