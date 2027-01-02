+++
kind = "area"
scope = "Session notification bell and app/host notices: lost conversation tracking, Podman cleanup warnings, late-action notices, trash failures, announcement notices, fleet-cap and PATH notices, failed agent launches"
+++

# Notifications and notices

This part covers the two places Farhelm tells the user about something that went wrong or needs attention outside the
moment it happened: the bell on a session's row, which holds that session's notifications, and the bell in the
navigation rail, which holds notices about a host or the whole app. Sounds and ntfy alerts are in the
notifications-alerts part; Delete's own notices are in the sessions-delete part.

## Summary

**Session-tracking notifications**

- R-KNZ9K: When Farhelm loses track of a session's agent conversation in a way that matters later, it says so as a
  notification on that session, not only in a log.
- R-C7QWK: A silent-hook notification fires a minute after the user's first qualifying Enter, or after the agent is then
  first seen working where it reports only with a prompt and Farhelm can see that, if the conversation hook has not
  reported and the agent has not exited, for agents that report by their first prompt (qualifying Enter and accepted
  gaps in detail).
- R-FYSQJ: For Grok and Antigravity (TUI), the silent-hook timer starts only when Farhelm verified its own hook files
  for that launch.
- R-AX2Y8: After a supervisor restart, a hooked launch's silent-hook clock starts over and waits for the next qualifying
  Enter (R-C7QWK); launches stored before this behavior stay unchecked.
- R-QCJFR: Only a launch with a resume command can receive the silent conversation hook warning.
- R-X8YP0: A launch carrying an earlier capture gets no silent-hook warning.
- R-4JYT3: A missing conversation report cannot take away Restart for a launch that already has Resume off.
- R-MN1BR: A notification also covers a launch Farhelm could not add its conversation hook to, unless the user turned
  hooks off for that agent.
- R-H13YT: A notification covers a terminal Codex, Grok, Pi or OMP conversation record that Restart finds missing, which
  withdraws the resume offer. Also notify when Codex (Farhelm) refuses to read the session's saved thread on Restart,
  without treating that alone as proof the record is gone.
- R-VFKDN: A launch whose selected conversation is corrected by a recorded ancestor's report notifies, with per-agent
  wording (agents and wording in detail).
- R-NEB0H: When Restart gives up a Claude conversation to run the start command (R-KFY26), a notification on the new
  launch names the dropped conversation's ID, offers to copy it (eligibility and feedback in detail), and says how to
  try to reopen it, or where that is not possible. It stays unresolved (accepted gap in detail).
- R-EZETZ: Other refused conversation reports (subagent, child agent process, overtaken by relaunch or delete, passing
  error) never notify (exception: OMP's unverified or mismatched reporter, R-KX083).
- R-S25PS: Each session-tracking notification says what happened and what the user can do, or what they lose; it never
  points at a log.
- R-TPNTJ: The silent-hook warning names the agent and its normal report timing and says Restart cannot resume until the
  report arrives. For an agent launch other than old Grok it adds that Restart with… can reopen the conversation by its
  ID. For custom commands see the advice on `{farhelm_args}` and Claude's `--settings` in detail. It calls a report due
  with the first prompt overdue only when Farhelm saw the agent work. For Grok Build 2.x, the warning and Restart's
  explanation both distinguish the conversation ID from the saved records, and only a missing ID report triggers the
  warning.
- R-7WX44: There is at most one notification of each such problem per launch of the session's agent.
- R-W6C2T: The never-reported and Restart-stopped-offering warnings resolve when Restart can resume that launch again;
  other kinds and older launches' notices stay.
- R-7SHMM: A resolved problem that returns in the same launch reopens its notification at the top as new and unread,
  even if cleared; repeats while unresolved do not.

**Podman cleanup warnings**

- R-1E79V: When Podman cannot confirm that a container stopped during Stop, Restart, a tab close, or a failed Delete
  that keeps the session (unless destroying its environment), the session's warning names the first four affected
  containers and counts any more. **Copy container ID** or **Copy container IDs** copies the IDs of the ones it names
  (eligibility and feedback in detail).
- R-0NRH2: A later Podman cleanup on the same launch that reports different containers updates the warning and makes it
  unread again.
- R-SH76K: Resuming the agent's conversation leaves the Podman cleanup warning in place.

**The session bell**

- R-ZD3HY: A session row with notifications shows a bell; a row without notifications shows none.
- R-22CEA: The session bell is grey when all is read and unmistakable when something is unread; its accessible name says
  how many are unread.
- R-0CABA: Clicking the session bell opens its notifications in an actions-menu-style list, never clipped by the
  sidebar, without opening the session.
- R-ACM8Z: The session notification list is newest first, shows each entry's age with full time available, and sets
  apart entries new since it was last opened.
- R-92FCZ: Notification text is shown as the supervisor wrote it; only links starting `https://farhelm.io/docs/` are
  clickable, any other address stays plain text.
- R-CX011: Resolved session notifications stay visible, greyed and marked "Resolved", count as read even if never
  opened, and never make the bell loud or appear as new.
- R-0NJM3: Closing the session notification list (click away, Escape, clicking the bell) marks everything it showed as
  read; there is no mark unread.
- R-82DE0: A failed mark-read of a session's notifications when their list closes is logged, not surfaced.
- R-MT19N: A clear button removes all of a session's notifications, and the bell disappears until a new one arrives.
- R-2S0ZX: Session notifications persist across supervisor and helm restarts and window resets; each session keeps its
  10 most recent, no time expiry; Delete removes them.
- R-AHHN1: Read and cleared state of session notifications is kept by the helm and shared by every client, like seen
  state.
- R-7GGBZ: Apart from ntfy waiting and blocked alerts, desktop or operating-system notifications are not part of v1.

**The rail bell**

- R-MQG5A: Host and app-wide notifications have a separate bell at the top of the navigation rail's footer, above Hosts,
  16px with neighboring quiet colors.
- R-ZHGRB: Unread items make the rail bell filled red with an unread count, and its accessible name reports that count.
- R-HN20X: Clicking the rail bell opens newest-first notice history beside the bell, showing when each notice was raised
  (with the full local timestamp available, or last failure time for stuck Trash notices).
- R-K4XZ4: Closing the rail notice panel (Escape, click outside, bell, focus leaving) marks unread items in its last
  drawn list read, off-viewport ones included (known gaps in detail).
- R-91YA1: Resolved rail notices are quiet even if never opened and stay greyed in the panel.
- R-Q48J6: **Clear resolved** removes the resolved items in the panel's last drawn list, including items outside the
  viewport (known gap in detail).
- R-BBQ36: Read and cleared state of host and app notices is kept by the helm across resets and restarts.
- R-GSDNM: Removing a host removes its notices; an unreachable host keeps its last known notices.
- R-FVDZW: Host setup, update and uninstall attention and session bells have presentations separate from rail notices.
- R-W9SPS: If the user's plain Stop, Restart (including Restart with…), Rename, session creation (including Clone),
  Delete, Replace, or opening or closing a terminal tab fails or can't be confirmed after the 20-second host reply
  bound, or a late Stop cannot close or check every tab, an entry in the rail's Notifications bell names the action,
  host, intended session and reason. It distinguishes a known failure, an unconfirmed outcome and a partial result.
  Reading the entry resolves it. Delete and Replace cleanup notices are separate entries. An agent's Replace problem
  stays separate from the app's Replace problem.

**Trash cleanup notices**

- R-T8NVH: Trash cleanup notices report trashed checkouts whose background cleanup failed, naming host and checkout,
  space when known, a reason, the folder's current path when unresolved and known (R-20W3N), and retry on restart.
- R-8P5AM: **Retry now** asks the same question as a Trash row's Retry (R-HVZFM), then makes one cleanup attempt through
  existing checks. With the host registry available and the host connected, it shows progress while this window awaits
  the answer to a delete of that checkout or the host's current listing shows it being removed. Otherwise it explains
  why retry is unavailable when there is no current connected listing showing that checkout stuck or a guarded operation
  blocks it.
- R-J7ZH8: **Open Trash** opens the existing Trash dialog, even while host management is visible or sessions are marked;
  closing it returns focus as R-DK175 says (the rail bell if it held focus).
- R-B0B63: A trash cleanup notice keeps its identity and read state while the failure recurs; it never re-alerts just
  because Retry or a restart reports it again.
- R-W86AT: Only a successful listing from a host able to report accepted cleanup can resolve a trash notice; a folder
  still being removed stays unresolved (details in detail).

**Announcement notices**

- R-7QMGA: A signed announcement feed that adds entries raises an unread app-wide **New announcement** notice; another
  delivery replaces it with a new unread one.
- R-CNFDP: **Open Announcements** loads the pending batch and closes the popover; on read failure the popover stays open
  with why; closing the dialog returns focus where it was before the bell's popover opened (R-DK175).
- R-V68AV: The New announcement notice resolves when no announcements remain pending.

**Session ceiling notices**

- R-D12S8: A host whose session list is cut at the limit gets a notice naming it (exception: R-FG2Z5).
- R-K6E7G: One app-wide notice appears when the unfiltered merged fleet holds more than 500 sessions and the list shows
  only 500; it can coexist with host notices.
- R-B3WX3: Session ceiling notices explain the limit and offer **Send feedback**, which opens the feedback dialog and
  returns focus as R-DK175 says when closed (the bell if it held focus). While unresolved, both suggest deleting
  sessions no longer needed. The unresolved host notice warns that older sessions may be hidden even while running. The
  unresolved fleet notice also suggests choosing one host or, for sessions that have not ended, a status.
- R-C3EGT: A ceiling notice resolves when its list fits again; a retained notice that reopens keeps identity and read
  state; one cleared while resolved is raised anew.
- R-FG2Z5: An older supervisor that does not identify its installation counts toward the merged fleet, but its own cut
  raises no host notice, only the list's count warning.

**The login PATH notice**

- R-4XSVF: The app-wide login PATH notice survives only in history. A failed lookup stops startup under R-0Q0JE without
  raising or reopening a notice.
- R-GX2M8: The PATH notice says tools such as ssh used the app's inherited PATH on an earlier launch and offers **Send
  feedback**. It does not claim to know why the lookup failed.
- R-R41H3: The next desktop startup with a successful lookup resolves any old PATH notice and marks it read. Its ID
  stays the same until cleared. A helm started without a desktop result leaves it alone.

**Failed agent launches**

- R-W070H: The notice about an agent's sandbox or container launch that failed with nobody waiting names the recipe,
  where it was being launched, why it failed and that the environment was removed. It belongs to no host, and reading it
  resolves it.

## Rules

### R-KNZ9K: Lost conversation tracking is a session notification

Most often it matters because Restart will then be unable to resume the conversation. These are the session-tracking
notifications.

enforced_by: review

### R-C7QWK: The silent-hook notification

The notification covers a launch whose conversation hook should have reported which conversation the agent is in and has
not, a minute after the first Enter the user sent it once the agent started. For an agent that reports only with its
first prompt, that Enter may have sent a command the agent answers by itself, such as `/model`, so the minute starts
when the agent is first seen working after it. Where Farhelm does not recognize that agent's working screen, the minute
still starts at the Enter, and the notification can follow such a command (its wording: R-TPNTJ). A launch whose agent
has exited gets none. The terminal still accepts input during checkout preparation; those lines, newlines inside a
bracketed paste or from Shift+Enter, and Enter while the latest screen reading shows a recognized dialog leave the timer
idle. With no screen reading yet, the ordinary Enter rule applies. This notification is for agents that report by their
first prompt: Pi and OMP report only after their first reply, which can take as long as the first turn, and do not get
it.

Accepted gaps: an outdated dialog reading can defer the clock to the next Enter, and for an agent timed from its work, a
turn too short to be sampled, or on a screen Farhelm does not recognize as working, leaves it idle until a later turn is
seen. In the other direction, any work Farhelm recognizes after the Enter starts the minute, also work that was already
under way or that a command started, so the notification can still follow such a command.

enforced_by: test:crates/farhelm-supervisor/src/service/capture.rs::hooked_launches_warn_once_after_input,
test:crates/farhelm-supervisor/src/service/capture.rs::only_a_real_enter_submits_a_line,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_bracketed_paste_is_wrapped_once,
test:crates/farhelm-supervisor/src/service/capture.rs::a_dialog_enter_waits_for_the_next_prompt_enter,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_does_not_notify_for_an_agent_that_reports_after_its_reply,
test:crates/farhelm-supervisor/src/service/capture.rs::a_submitted_command_is_no_missing_report_where_work_can_be_seen,
test:crates/farhelm-supervisor/src/service/capture.rs::an_ended_launch_gets_no_silent_hook_warning,
test:crates/farhelm-supervisor/src/service/capture.rs::exec_failure_after_handoff_suppresses_the_hook_warning

### R-FYSQJ: Grok and Antigravity start the timer only on verified hook files

Antigravity here is the TUI harness. Antigravity (Farhelm) has no hook files (R-QCJFR).

enforced_by: review

### R-AX2Y8: The silent-hook clock across a supervisor restart

A launch that received the hook starts its clock over once the supervisor restarts or the launch is relaunched, from the
next qualifying Enter as R-C7QWK describes, rather than recovering the time of an earlier Enter. Launches stored before
this behavior was introduced stay unchecked: they never get the silent-hook warning.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_reloaded_hook_warns_after_new_input_and_keeps_one_notification

### R-QCJFR: Only a launch with a resume command gets the silent-hook warning

A directly integrated agent's launch has no resume command and no hook: its conversation comes from its protocol
(R-H4XZZ), so it never gets the silent-hook warning.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_notifies_once_unless_the_store_holds_an_identity

### R-X8YP0: A launch carrying an earlier capture gets no silent-hook warning

A Resume carries its identity, so it gets no silent-hook warning even if its new hook never reports.

Silence alone does not invalidate the earlier capture.

enforced_by: test:crates/farhelm-supervisor/src/service/capture.rs::identities_and_unstarted_deadlines_stay_silent,
test:crates/farhelm-supervisor/src/service/capture.rs::late_grok_reports_suppress_new_warnings_but_only_resume_resolves_them,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_is_not_recorded_over_a_stored_identity_or_a_reporter_mismatch

### R-4JYT3: A missing report cannot take away Restart with Resume off

enforced_by: review

### R-MN1BR: A hook Farhelm could not add

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::hook_skips_notify_except_for_the_users_own_opt_out

### R-H13YT: A missing conversation record found by Restart

If Codex (Farhelm) rejects the metadata read of the session's own captured thread, tell the user to check that the
conversation still exists before retrying. A missing record can cause this refusal, but so can other failures. Keep the
capture. The warning records the refusal and stays unresolved (R-W6C2T). A failed goal lookup alone says nothing about
the saved conversation (R-D5TWK).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_record_restoration_resolves_and_reopens_its_notification,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_notify_only_when_withdrawing_a_missing_file,
test:crates/farhelm-supervisor/src/service/notifications.rs::resume_withdrawal_advice_depends_on_the_launch,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_thread_read_stays_visible_while_restart_is_offered

### R-VFKDN: A conversation corrected by a recorded ancestor

This covers Claude, Codex, Grok, Muse, Antigravity and custom agent launches whose selected conversation is corrected by
a report from a recorded ancestor of the process that reported it. For Codex, Grok and custom agents, the notice says a
Restart before now could have resumed the earlier conversation and that Farhelm now follows the conversation reported by
one of that process's ancestors. For old Grok, when compatibility of the earlier target was not established, the notice
instead describes the corrected selection and the need to verify that Restart can resume it. The Claude, Muse and
Antigravity notices describe what Restart would have resumed and name the agent process now followed. A higher recorded
ancestor can still correct the choice.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::grok_parent_corrects_a_child_first_selection,
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_ancestor_correction_is_verified_and_notified_once,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_corrects_ancestors_once_and_keeps_version_zero_resume

### R-NEB0H: Restart gave up a Claude conversation

An agent launch is pointed to Restart with. A command launch and a session from before launch kinds cannot name a
conversation there (R-ANCKG, R-EY4Z6), so they are pointed to a new Claude session, or to Replace with where the session
has its own sandbox or container, which New cannot choose (R-WZERZ). Restart with and Replace with keep the session's
folder, so for a conversation moved to another one the text points to a new Claude session there, and says that this is
not possible in a session's own sandbox or container. It does not promise that Claude still has the conversation. It is
posted whenever the old conversation stays cleared, also when Farhelm cannot tell whether the new run started, so it
says that the old conversation was not resumed. A Restart that failed and kept the old conversation posts nothing.
**Copy conversation ID** copies the ID. Since the label hides what is copied, the button requires a separately recorded
ID that passes `validate_named_conversation` and contains only ASCII letters, digits, `-` and `_`. The text still names
it even when the button is absent, including on older notifications saved without a separate ID. Copy keeps the list
open, retains keyboard focus and briefly shows and announces "Copied".

Accepted gap: when the supervisor crashes between clearing the conversation and saving the notification, or its database
cannot be written then, only the supervisor's log names it (R-XJFA6, R-DCCV6).

Why: the fresh start clears the session's record of the conversation, so this is where the user finds its ID.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::the_new_runs_report_does_not_resolve_the_dropped_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_fresh_start_that_goes_wrong_still_names_the_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_client_that_disconnects_still_gets_the_dropped_conversations_notice,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_fresh_start_that_fails_before_spawning_keeps_the_old_capture,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::copy_requires_valid_explicit_ids,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::keyboard_copy_keeps_the_list_open_and_confirms_the_last_click

### R-EZETZ: Other refused reports never notify

A report refused because it came from a subagent, from an agent process the session's agent started itself, was
overtaken by a relaunch or delete, or was turned away by a passing error is the system working. The one refused report
that notifies comes from an OMP launch whose reporter is unverified or mismatched (R-KX083, in the harness-omp part).

enforced_by: review

### R-S25PS: Notifications say what to do or what is lost

When nothing can be done, the notification says what the user loses.

enforced_by:
test:crates/farhelm-supervisor/src/service/notifications.rs::silent_hook_advice_follows_each_eligible_agents_restart_timing,
review

### R-TPNTJ: The silent-hook warning's wording

The warning names the agent and when it normally reports its conversation, using the same timing as Restart's
explanation, and says Restart cannot resume until that report arrives. For an agent launch with a resume command, other
than old Grok, it adds that Restart with… can reopen the conversation if the user has its ID. Where the agent reports
only with its first prompt and the clock started at the Enter alone (R-C7QWK), the user may have sent only a command, so
the warning does not say that the report should have arrived. For Grok Build 2.x both explanations distinguish the ID
from the saved records (R-S249S). Only a missing ID report triggers this warning. For agents whose hooks are passed as
launch arguments, it asks users of custom commands to check that they pass on `{farhelm_args}`. For Claude it also asks
them to check that the command does not pass its own `--settings` (R-ESR6G). Grok and Antigravity's warning invites
feedback from the help (?) menu, as it does for ordinary launches of the other agents. A Grok Build custom command gets
the `{farhelm_args}` check first, because that is how such a command normally gets the private backend Grok's reports
have to come from (R-SJG9F, R-ZWC3B). Its warning then asks for feedback if the command already passes them on.

enforced_by:
test:crates/farhelm-supervisor/src/service/notifications.rs::silent_hook_advice_follows_each_eligible_agents_restart_timing

### R-7WX44: One notification per problem per launch

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::session_notifications_cap_once_per_launch_and_follow_the_session

### R-W6C2T: Which warnings resolve

The warning that the agent never reported its conversation, and the warning that Restart stopped offering to resume, are
marked resolved when Restart can resume that launch's conversation again, including after a supervisor restart.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_late_report_resolves_silent_hook_history_across_supervisor_restart

### R-7SHMM: A returning problem reopens its notification

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::notification_resolution_guards_recurrence_without_trimming_history,
test:crates/farhelm-supervisor/src/service/core.rs::codex_record_restoration_resolves_and_reopens_its_notification

### R-1E79V: An unconfirmed container stop warns the session

R-WJ1HG (the process-cleanup part) says when this happens. A container that stopped but could not be removed raises no
warning (R-S3YVB). A Delete that destroys the session's environment records no session warning.

The button requires one to four separately recorded IDs, each exactly 64 ASCII hexadecimal digits. It copies the full
IDs in display order, separated by spaces, without the containers' names. Focus and feedback follow R-NEB0H.

enforced_by: test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_without_failing_stop_or_tab_close,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_delete_keeps_the_container_warning,
test:crates/farhelm-supervisor/src/service/teardown.rs::failed_delete_preserves_the_podman_warning,
test:crates/farhelm-supervisor/src/service/teardown.rs::failed_live_cleanup_keeps_the_podman_warning,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_on_restart_and_in_the_delete_reply,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_on_a_direct_agents_restart,
test:crates/farhelm-supervisor/src/service/sweep.rs::podman_warning_copies_only_the_four_ids_it_names,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::copy_requires_valid_explicit_ids,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::keyboard_copy_keeps_the_list_open_and_confirms_the_last_click

### R-0NRH2: A later Podman cleanup failure updates the warning

The existing warning is updated rather than another one added.

enforced_by: test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_without_failing_stop_or_tab_close

### R-SH76K: Resume does not resolve the Podman warning

enforced_by: review

### R-ZD3HY: The bell on a session row

The row layout is in R-D7JN9 (the session-status-row part).

enforced_by:
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::only_a_row_with_notifications_draws_a_bell_before_its_age

### R-22CEA: Loud and quiet session bells

enforced_by:
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::the_bells_name_and_help_count_the_unread_and_escape_the_title,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::the_bells_ink_and_drawing_follow_unread_selection_and_open

### R-0CABA: Opening the session bell's list

enforced_by:
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::the_bell_opens_its_list_beside_it_without_opening_the_session

### R-ACM8Z: The session notification list

The full time is available on the entry the same way the row's activity age has it.

enforced_by:
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::entries_are_newest_first_with_new_ones_set_apart_and_resolved_greyed

### R-92FCZ: Only docs links are clickable

A link to a page of Farhelm's docs opens the way the app's other external links do.

Why: a host's supervisor must not be able to put a link to anywhere it likes in front of the user.

enforced_by:
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::only_a_docs_link_is_clickable_and_it_opens_through_the_apps_opener,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::nothing_but_a_plain_docs_link_is_ever_a_link

### R-CX011: Resolved session notifications

enforced_by:
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::entries_are_newest_first_with_new_ones_set_apart_and_resolved_greyed,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::only_unresolved_entries_above_the_read_mark_are_unread

### R-0NJM3: Closing the list marks it read

enforced_by: test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::every_close_path_marks_what_the_list_showed_read

### R-82DE0: A failed mark-read is logged

The mark is best effort.

Why: a lost mark costs a bell that stays loud until the list is next closed.

enforced_by: test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::a_refused_read_mark_is_sent_again_on_the_next_close

### R-MT19N: Clearing a session's notifications

enforced_by:
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::clear_all_removes_the_bell_until_a_new_notification_arrives

### R-2S0ZX: How long session notifications last

Only an insert beyond a session's 10th drops its oldest notification; there is no time-based expiry.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::session_notifications_cap_once_per_launch_and_follow_the_session, review

### R-AHHN1: Read and cleared state is the helm's

enforced_by: test:crates/farhelm-helm/src/store.rs::notification_marks_only_rise_and_a_clear_also_reads,
test:crates/farhelm-helm/src/sessions_tests.rs::notification_routes_read_then_clear_through_the_listing

### R-7GGBZ: No desktop notifications in v1

ntfy waiting and blocked alerts are in the notifications-alerts part.

enforced_by: review

### R-MQG5A: The rail bell

It is distinct from the session bells and uses the same 16px size and quiet colors as its neighboring controls.

enforced_by: review

### R-ZHGRB: A loud rail bell

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::the_bell_reports_its_unread_count_in_its_name_and_beside_the_glyph

### R-HN20X: The rail notice panel

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::the_panel_lists_notices_newest_first_beside_the_bell,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::notice_ages_advance_without_a_push

### R-K4XZ4: Closing the panel marks what it drew

Escape, clicking outside, clicking the bell again, or leaving the panel with keyboard focus closes the panel and marks
the unread items in its last drawn list as read, including items outside the viewport. The bell then goes quiet.

Known gaps: the mark is best effort, and a failed mark is only logged and may leave the bell loud until another close.
The last drawn list can include an update before its frame reaches the screen (R-5NHH8), so an item can be marked read
that was drawn but not yet shown.

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::every_close_path_marks_only_the_unread_notices_shown,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::the_close_marks_only_what_a_frame_drew

### R-91YA1: Resolved rail notices are quiet

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::the_bell_counts_unread_unresolved_notices_and_the_panel_is_newest_first

### R-Q48J6: Clear resolved

Known gap: as for R-K4XZ4, the last drawn list can include an update before its frame reaches the screen.

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::clear_resolved_removes_only_the_resolved_notices_shown

### R-BBQ36: Rail notice state is the helm's

enforced_by: review

### R-GSDNM: Host removal and unreachable hosts

enforced_by: review

### R-FVDZW: Other attention is not a rail notice

enforced_by: review

### R-W9SPS: Late session actions in Notifications

A reply to the app that comes in time reports the result where the user acted and adds no such entry, even for an
unconfirmed outcome. Delete and Replace have separate rules for saving and showing cleanup notices (R-74JV4, R-CP3RF,
R-3SVK0, R-BBMQG). A late Delete that finds the session already gone adds nothing. Neither does a late close that finds
the tab already gone (R-W9PAV).

Names and reasons are bounded and escaped (R-BN9KY, R-07RYQ). A newer problem for the same session and action replaces
the older one with a new entry, so reading the old one cannot hide the new one. Closes of different tabs count as
different actions (R-W9PAV). An agent's Replace and the app's Replace also count as different actions. Each late failed
or unconfirmed create gets its own entry (R-RY0KN).

An agent's Stop, Restart, Rename, Delete or create answers the agent. So does its Replace, and one that leaves or may
leave both sessions is also saved here (R-5ET5A). A whole-environment Delete follows R-3575J. Stop and suspend, Suspend
and Resume have their own reporting (R-KND66, R-SQRNA).

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/farhelm-helm/src/sessions_tests.rs::timely_session_problems_stay_in_the_reply,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_close_of_an_absent_tab_adds_no_notice,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::late_delete_and_replace_notices_say_how_they_ended_and_name_the_session,
review

### R-T8NVH: Trash cleanup notices

A notice names the host and checkout, shows how much space was last measured when known, a short reason and the folder's
current path when unresolved and known (R-20W3N), and explains that Farhelm tries again when that host's supervisor
restarts.

enforced_by: review

### R-8P5AM: Retry now

enforced_by: test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::retry_now_follows_the_trashs_guards,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::retry_help_explains_each_trash_guard,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::only_the_stuck_checkout_being_retried_shows_progress,
test:crates/gui/farhelm-gui/src/trash/listing/tests.rs::retry_needs_a_capable_listing_showing_the_checkout_stuck

### R-J7ZH8: Open Trash

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::open_trash_opens_the_dialog_and_closing_it_returns_focus_where_it_was,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::open_trash_and_retry_work_while_marks_hide_the_trash_button

### R-B0B63: A recurring trash failure stays quiet

enforced_by: review

### R-W86AT: What resolves a trash notice

Only a successful listing from a host capable of reporting accepted cleanup can resolve a checkout it does not contain.
Failed reads, older hosts and cleanup receipts cannot resolve it.

enforced_by: review

### R-7QMGA: New announcement

enforced_by: review

### R-CNFDP: Open Announcements

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::network_announcements_open_from_the_bell_and_record_only_the_displayed_batch,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::closing_announcements_opened_from_the_bell_returns_focus_where_it_was_on_macos

### R-V68AV: The announcement notice resolves

enforced_by: review

### R-D12S8: The host session-ceiling notice

enforced_by:
test:crates/farhelm-helm/src/notices.rs::host_and_fleet_session_ceiling_notices_follow_independent_conditions

### R-K6E7G: The app-wide session-ceiling notice

enforced_by:
test:crates/farhelm-helm/src/notices.rs::host_and_fleet_session_ceiling_notices_follow_independent_conditions

### R-B3WX3: Ceiling notices ask for feedback

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::session_limit_notices_explain_the_two_lists_and_open_feedback,
review

### R-C3EGT: Ceiling notices resolve and reopen quietly

A renewed condition keeps the retained notice and its read mark, so it stays quiet.

enforced_by:
test:crates/farhelm-helm/src/notices.rs::host_and_fleet_session_ceiling_notices_follow_independent_conditions, review

### R-FG2Z5: Hosts that do not identify their installation

Such a host still counts toward the app-wide notice of R-K6E7G.

enforced_by: review

### R-4XSVF: The login PATH notice

enforced_by: test:crates/farhelm-desktop/src/lib.rs::login_path_failures_refuse_before_bootstrap, review

### R-GX2M8: What the PATH notice says

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::desktop_login_path_notice_explains_the_fallback_and_opens_feedback

### R-R41H3: Resolution of a historical PATH notice

enforced_by: test:crates/farhelm-helm/src/lib.rs::desktop_login_path_notice_tracks_startup_and_resolution

### R-W070H: The failed agent launch notice

R-6Y7V6 says when it is posted. The environment's host is gone by then, so removing a host never removes this notice.
Once read, it can be cleared from the history. Saving it is best effort.

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::failed_agent_launch_notices_name_the_destination_and_removal,
test:crates/farhelm-helm/src/notices.rs::failed_agent_launches_resolve_and_clear_by_run, review
