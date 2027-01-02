+++
kind = "area"
scope = "Lifecycle operations other than the spanning promises: per-session exclusion, results surviving switching, Rename, Stop, Restart with, Clone, Replace, Replace with"
+++

# Session lifecycle operations

What the user can do to an existing session besides opening it: Rename, Stop, Restart with, Clone, Replace and Replace
with, and how those operations exclude each other and survive switching sessions. Restart's own promise is the
sessions-restart part, Delete's teardown the sessions-delete part, the consent rules and Skip session confirmations the
destructive-consent part, the marked bar the session-list part, and the environment-wide effect of Suspend and Resume
the environments-sandbox-sessions and environments-containers parts.

## Summary

**Operations and how they exclude each other**

- R-6YE9T: The client supports create, open, rename, restart, restart with, clone, replace, replace with, stop and
  delete on sessions.
- R-3QQC4: Sandbox and container sessions also offer Suspend, Resume and Stop and suspend.
- R-MCT2Z: Retired containerized sessions support only Delete.
- R-5EYGS: Marked sessions can be stopped, deleted, or restarted or replaced together from the session list's marked bar
  or combined marked menu. Eligible environment sessions also offer bulk Suspend, Resume and Stop and suspend.
- R-NJQ00: A pending Stop, Restart, Replace or Delete does not block opening other sessions, marking, clearing marks, or
  acting on other sessions.
- R-DEXZZ: While a session has an open lifecycle confirmation or pending request, another lifecycle action, New terminal
  or Clone on it is refused; opening it stays possible, even while its Delete is pending. While a Replace the user
  started runs, has timed out waiting for the host or waits for inline YOLO confirmation, the source chat's prompt box
  stays read-only with its text copyable and a short note explaining why. While YOLO confirmation waits, offer Cancel
  beside the box to unlock editing (busy while an answer is in flight, R-GYPW2).
- R-FYHV7: Lifecycle actions and their results survive switching sessions. A failure or partial result shows on the
  source row and at the top when reopened until the user dismisses it, starts another operation on the session or the
  window resets, except a Rename refusal that its open editor showed. Past the 20-second host reply bound, a neutral
  waiting line shows there until the action settles or the user dismisses it (exceptions in detail). Late failures and
  unconfirmed outcomes of plain Stop, Restart, Rename, Replace and one session's Delete show in the notices bell
  instead, as do tabs a plain Stop could not close or check. Farhelm always saves Delete and Replace cleanup notices
  there too.
- R-RZT7J: A view opened during a Stop or Restart observes that operation's completion, including any terminal refresh
  or reattachment it needs.
- R-WPQ75: A completed Replace the user started opens its replacement only if the source is still selected; otherwise
  the user stays where they are.

**Rename**

- R-W077Z: A list rename opens in a list-owned modal editor whose draft, selection, composition and source identity
  survive listing updates.
- R-XRY0V: A successful rename closes the editor. A refusal, late failure or unconfirmed outcome leaves the draft and
  reason visible for correction. At the 20-second host reply bound the editor stays open with a neutral message. Late
  success closes it only for that Save, with the draft unchanged and a non-stale session row showing the submitted
  title.
- R-SPGRC: Rename disables submission on the basis of a missing source only when a complete, authoritative listing omits
  it, and keeps the draft.
- R-HT9A2: The rename editor's header has the title field with Close (×) on its right. When the row is available, a line
  below the field shows the agent, host, directory and status with their marks. In quick-launch naming mode the header
  always explains, even before the row arrives, that the session has started, that naming it is optional and where to
  turn the prompt off (R-GSGD4). A body appears for an escaped view of the current title when escaping changes it, for
  unavailability, for a refusal, or for the waiting message or late result of a rename past the 20-second host reply
  bound. The footer shows "Rename session" ("Name new session" in naming mode), Cancel and Save.
- R-SA17S: Rename editor Tab order is Close, title, the body when it shows, Cancel, Save; focus starts in the title
  field; Close behaves like Cancel.

**Stop**

- R-B6ZV0: Stop ends the agent, shell or command with its whole process tree, then closes the session's terminal tabs;
  the session and its main terminal view remain.
- R-94YRK: Unless session confirmations are skipped, Stop and Stop and suspend ask before stopping a working agent or
  command (R-ZHVGQ) or a live shell, even without tabs, and before closing tabs. Use "shell" for Bash or Zsh and
  "command" for a command launch with no declared agent type. Explain that running work can end and count the tabs. If
  the program exited, name the remaining tabs. Ask once per batch.
- R-PHXYW: Stop tries to close every tab even if one fails. The reply says if open tabs could not be checked and names
  failed tabs as the user sees them (mixed versions in detail), with the reasons and advice of R-W9PAV. The client shows
  that notice, or, if a plain Stop in the app had already timed out, the rail's notices bell does.
- R-CBH9A: Restart and an agent exiting on its own leave tabs running; tabs can be opened after Stop, and another Stop
  closes them too.
- R-Y0HXW: Stop is refused, for anyone and changing nothing, on a session whose latest launch was never confirmed and
  has not been settled as failed, and that has no main terminal.
- R-2VNK1: A Stop shows a spinner and "Stopping…" on the session's row and at the top of the open session until it
  finishes or reaches the 20-second host reply bound, when the waiting line takes over (R-FYHV7).
- R-VZ9N7: Stop, Stop and suspend, and the teardown in Delete and Replace send Bash or Zsh a hangup so the shell can
  save its history.

**Restart with**

- R-XF9CS: Restart with edits launch settings and, where supported, the conversation before resuming.
- R-2YBBH: Restart with holds launch kind, agent type, host, folder or destination, session name and initial prompt;
  held agent type, host and folder stay visible. The mode explanation and accessible dialog title identify the session
  (R-9JKB8).
- R-JCMPE: A template may repeat a held value as a no-op, but any actual change to a held field is refused without
  applying any edit (comparison rules in detail).
- R-THAT6: In Restart with, search results and recent setups that set a held field show disabled and never apply, even
  when they name its current value; their help says which field is fixed, and a pick that reaches one is refused.
- R-RXD4A: The Restart with launcher shows the session's stored launch settings (for a directly integrated agent, launch
  settings rather than mid-session `/model` or `/effort` choices, and submitting it clears any persisted choices:
  R-QHC43), marks edited fields, and keeps its primary action inactive until a setting changes or a conversation is
  entered. Wait for a fresh check if the launch is disputed (R-YXP5M).
- R-0B625: An agent launch with a stored resume command, or a protocol-resumable direct launch, offers Restart with even
  without a captured conversation if it accepts a named one. Then require an ID and explain why (custom registration
  cases in detail). Claude (Farhelm) requires capture. Without it, explain why and suggest a new session to keep the
  history. A launch that selected old Grok never offers Restart with, even for a named conversation.
- R-V600X: The Restart with action reads "Restart", or "Stop and restart" while the shown agent is working, including in
  the background. The launcher's ordinary controls and rules apply.
- R-6S5D7: Restart with requires confirmation on its action for the same work as Restart, including while Waiting.
- R-19H3A: Restart with validates the edited launch as a create would before stopping anything; an invalid edit or
  refusal keeps the dialog and edits open with the reason.
- R-QV5GD: Restart with's held folder never uses or updates the per-host folder default; the folder's advisory check
  still applies.
- R-Q07H8: Restart with runs the resume command, so an edited start command of a command launch takes effect only on the
  next Clone or Replace.
- R-GAJC1: A command launch offers Restart with exactly when it offers Restart, except that a command declaring old Grok
  never offers Restart with. When unavailable, the Restart menu's Restart with entry stays visible, greyed, with a
  tooltip saying why.

**Clone**

- R-EFS5P: Clone opens an ordinary editable create form pre-filled from the source's host, title and launch, starting a
  fresh conversation unless one is named. A disputed launch delays opening the form (R-YXP5M).
- R-4M5QD: Cloning a managed-checkout session starts on a new managed checkout named `<title>-clone` (first free numeric
  suffix); other clones keep the directory, except that a Clone that opens on a new environment starts in its home.
- R-33S1Z: Clone leaves the source untouched and is an independent create through the same form and confirmation, fully
  editable and cancellable.
- R-YXP5M: Clone prefills the launcher from the source's stored agent choices (including omitted default fields) or
  command fields, never by parsing the composed command. Use the newest known launch. Explain why disputed defaults must
  wait for confirmation. Leave choices in open forms alone.
- R-1E95E: Cloning does not deduplicate titles; a duplicate title is allowed.

**Replace**

- R-FHFW5: Replace creates a new session (new id, fresh conversation) with the same host, directory and title, then
  deletes the source, including its temporary prompt attachments (R-A24HN).
- R-QK6P5: Plain Replace copies the stored launch exactly, except that an agent's Replace recomputes workspace trust
  (R-ZTZX0). There a Grok launch with a saved Custom `--cwd` is refused if it would grant trust (R-QTED7). For a new
  launch see R-NSDWM. On a YOLO question, "Replace as guarded instead" recompiles it; a command launch reruns its saved
  start command. If launch records disagree, show the host refusal, withhold the YOLO question and prevent a retry from
  an open question.
- R-P1BHA: Replace from the row menu asks for inline confirmation without opening the launcher.
- R-5ET5A: Replace creates before it deletes, so a failed create leaves the source untouched. If the following removal
  fails, the reply (for the app past the reply deadline, the notice in the notices bell) says that the new session
  started and that the original was not removed or may still exist. The user resolves it by hand (accepted gap in
  detail). The app's message shows no session ID and the helm logs both. An agent's reply names both full IDs. An
  agent's Replace that leaves or may leave both sessions also adds a notice without IDs even on a timely reply. A source
  already gone by then counts as removed.
- R-2RVX3: Replace is offered wherever Clone is offered, except that a legacy session (R-EY4Z6) or one that selected or
  declared Cursor (R-HPYP7) or old Grok offers only Replace with.
- R-4WWSV: After about two seconds, a pending Replace shows a shared spinner, host and elapsed seconds; a refusal keeps
  its ordinary explanation.

**Replace with**

- R-VXX1F: Replace with opens the clone form pre-filled from the source to change what runs in place: agent or command,
  model, effort, permissions, prompt, title. The same check for disputed defaults applies (R-YXP5M).
- R-8885F: Replace, plain or with an override, never changes the source's host or destination; Replace with holds them
  as Restart with does, a template may repeat them and is refused only when it would change them, and search results and
  recent setups that set them show disabled and never apply, as in Restart with.
- R-FZD2N: Replace with creates then deletes the source under exactly Replace's contract and failure reporting, and is
  offered wherever Clone and Replace are.
- R-KAVJ2: Clone, Replace with and New are one launcher, differing only in what is pre-filled, what is held, and what
  launching does.
- R-2PHC8: Replace with's launch button confirms the delete. Warn before it strands an unsent draft or recovery text
  (R-WP6AH), even after the agent has ended. While the source's program or any tab is alive the form shows Replace's
  warning. Even with neither alive, if Restart can resume the conversation the form warns that replacing removes the
  session's link to it in Farhelm. Launch carries the precondition shown at the click (accepted same-text failed-run gap
  and pre-create check gap in detail). An open inline YOLO or hook-setup confirmation pins its captured non-ended
  direct-agent failed run across non-ended Error refreshes (live non-failed-run warning updates in detail).

## Rules

### R-6YE9T: The lifecycle operations

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_row_draws_stop_restart_replace_clone_and_delete_in_the_old_order,
review

### R-3QQC4: Suspend and Resume for environment sessions

Their environment-wide consequences are in the environments-sandbox-sessions and environments-containers parts.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::the_header_suspends_and_resumes_beside_stop,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::an_environment_sessions_stop_question_offers_stop_and_suspend

### R-MCT2Z: Retired containerized sessions offer only Delete

A retired containerized session offers no lifecycle operation other than Delete.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/retired_tests.rs::a_retired_rows_menu_holds_delete_alone_and_says_why,
test:crates/farhelm/tests/e2e/containerized_sessions.rs::retired_session_refuses_terminal_and_lifecycle_use

### R-5EYGS: Acting on marked sessions together

The marked bar and combined menu share the same environment actions and group targets by host (R-KS7NC).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_stop_asks_about_tabs_and_freezes_each_rows_preconditions,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
review

### R-NJQ00: Pending requests block nothing else

While a Stop, Restart, Replace or Delete request is pending, the user can still open another session from the sidebar or
the quick switcher, mark rows, clear marks, and act on other sessions.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_pending_stop_shows_beside_the_title_and_refuses_only_its_own_sessions_actions,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_pending_restart_survives_opening_another_session_and_leaves_its_stop_alone,
review

### R-DEXZZ: Each session excludes its own competing actions

Exception: opening the session is not excluded, even while its Delete is pending.

From confirmation of a Replace or Replace with the user started, keep the directly integrated agent's live prompt box
visible and read-only (R-0HQSX). This includes each source queued for bulk Replace, even before its request goes out.
The user can select and copy the draft, but can't type, paste, dictate, add or remove attachments, walk prompt history,
clear the draft with Ctrl+C or send. Other sessions stay usable (R-NJQ00).

Explain the wait in a short, calm note directly above the box. Reaching the 20-second host reply bound changes the note
to explain the timeout. Even if the user dismisses Replace's waiting line, keep the box read-only with that note until
the line would otherwise clear (R-FYHV7). The host could still remove the source session (R-0HQSX).

Keep the box read-only through Replace's inline YOLO question (R-1QBY8). Say what Replace is waiting for and put a
compact Cancel button beside that note. It cancels the same question shown on the row, header or card. Cancelling from
any of those places restores editing immediately without a refusal note. Cancel is busy and unavailable while the host
saves a permanent answer (R-GYPW2).

enforced_by: test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_yolo_row_cancel_restores_chat,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_replace_cancelling_yolo_on_the_row_restores_send_from_a_gone_session,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_locks_only_its_chat_across_switches_until_a_late_failure,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::bulk_replace_locks_a_queued_session_before_dispatch,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_timed_out_replace_with_settles_its_row_before_the_launcher_returns,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_pending_stop_shows_beside_the_title_and_refuses_only_its_own_sessions_actions,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::an_open_yolo_question_refuses_the_sessions_other_lifecycle_actions,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::a_container_suspend_past_the_bound_stays_pending_and_held,
review

### R-FYHV7: Results survive switching sessions

Switching to another session does not cancel or lose a lifecycle action or its result. The bell reports late failures
and unconfirmed outcomes of plain Stop, Restart, Rename, Replace and one session's Delete (R-W9SPS), and tabs a plain
Stop could not close or check (R-PHXYW). Delete and Replace cleanup notices, such as a checkout left behind, reach the
bell even after a timely reply (R-74JV4, R-CP3RF).

The user can dismiss a session's outcome line on the row, below the header or on the session's card. That changes
nothing about the action or its late report in the bell. The Rename editor keeps showing its own refusal (R-XRY0V), so
the row and header don't repeat it, even after Cancel. A refusal that arrives with no editor open to show it still goes
on the row.

While Farhelm waits for the host's answer past the bound, the row and the open session's header show a neutral line. It
goes on success, when the action's late notice arrives, when the user dismisses it, on the session's next operation, on
a window reset or when the session is gone. The Delete of one session in an environment keeps its own notice (even on
late failure) and drops it also once the environment is being deleted or is gone (R-1CJK0). A whole-environment Delete
leaves no such message (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-P529B).

The line can stay until the session's next operation or a reset if the helm couldn't save the late notice or the action
succeeded while the window didn't have the row. If the user repeats an outstanding action, the first result can clear
the second waiting line early. A late failure of the second action still reaches the bell.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_refusal_stays_on_its_own_row_whatever_another_rows_stops_do,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::double_clicking_dismiss_keeps_marks_and_opens_no_row,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::cancelling_a_refused_rename_leaves_no_row_error,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_locks_only_its_chat_across_switches_until_a_late_failure,
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::the_suspended_card_says_so_and_resumes,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::only_the_helms_timeout_waits_for_a_late_restart,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::only_a_new_problem_for_this_stop_clears_its_line,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_pending_restart_survives_opening_another_session_and_leaves_its_stop_alone,
review

### R-RZT7J: A view opened mid-operation sees it finish

enforced_by: review

### R-WPQ75: Where a finished Replace leaves the user

Otherwise the replacement just appears in the list.

An agent's replacement just appears in the list (R-FEWG9).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_replace_of_the_open_session_opens_its_replacement_and_focuses_it,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_replace_after_the_user_opened_another_session_leaves_them_there,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_opens_its_replacement_only_where_the_source_was_open

### R-W077Z: The rename editor belongs to the list

The editor is owned by the list, not by the row-actions popup. Listing updates may reorder, filter, or temporarily fail
without moving the editor's text field, so its draft, selection, composition (IME) and source session identity stay
intact.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_reorder_under_an_open_editor_keeps_its_draft_caret_and_focus,
review

### R-XRY0V: Rename success and refusal

The title may already have matched when the user pressed Save. Two saves can also ask for the same title. Check the
result of the editor's own Save (R-W9HNJ), even if the row's waiting line has already cleared (R-0AM7N). If that Save
succeeds but the title differs, an available list omits the row or marks it stale, or the user has edited the draft
since pressing Save, clear only the waiting message. An earlier Save settling never closes the editor or prevents it
from showing the current Save's failure.

While the editor is open, a matching late failure or unconfirmed outcome replaces the waiting message with the reason
and leaves the editor open.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_same_title_save_waits_for_its_own_result,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_repeated_save_ignores_an_earlier_success,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_reopened_editor_ignores_an_earlier_failure,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_newer_failure_survives_an_older_completion_in_the_same_push,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_rename_failure_can_settle_without_a_row,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_success_without_a_row_clears_only_the_editor_wait,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_late_success_waits_for_an_available_listing,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::success_after_a_draft_edit_clears_the_wait_even_on_a_stale_row,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::an_unavailable_listing_still_reports_a_rename_failure,
test:crates/farhelm-helm/src/ui_channel_tests.rs::late_rename_keeps_the_last_submitted_save_in_either_reply_order,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_late_success_can_arrive_before_the_waiting_reply,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_late_success_keeps_a_retyped_draft,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_late_success_with_a_different_title_only_clears_the_message,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_supervisor_timeout_stays_a_refusal,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::an_untouched_save_sends_the_raw_title_and_success_closes_the_editor,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_refusal_keeps_the_draft_and_shows_the_helms_words_escaped

### R-SPGRC: Only proof of absence disables rename

A filtered, truncated, failed or stale listing that lacks the session does not disable submission on that basis.

Why: a filtered, truncated, failed or stale listing is not proof that the session disappeared.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_complete_listing_without_the_session_disables_save_and_keeps_the_draft,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_listing_that_proves_nothing_keeps_save_enabled

### R-HT9A2: Rename editor layout

The title field is in the header with Close (×) on its right. When the session's row is available, a line below the
field shows the session's agent, host, directory and status with their marks. In quick-launch naming mode the header
also holds the explanation R-GSGD4 describes. It is plain text with no tab stop, it does not depend on the row, and it
does not by itself make a body appear. A body appears when escaping the current session title changes it (showing the
current title with invisible and direction-changing characters made visible, per R-07RYQ, so ordinary titles stay
uncluttered), for unavailability, for a refusal, or for the waiting message or late result of a rename past the
20-second host reply bound. The footer shows "Rename session", or "Name new session" in naming mode, then Cancel and
Save.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_same_title_save_waits_for_its_own_result,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_title_with_hidden_characters_is_also_shown_escaped,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::an_ordinary_title_gets_no_escaped_line_or_body,
test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::quick_launch_explains_naming_before_and_after_the_session_row_arrives,
review

### R-SA17S: Rename editor keyboard

The body (R-HT9A2) holds only text, so while it shows it is one tab stop of its own, and the arrow and page keys scroll
it (R-A06TZ). Close uses the same cancellation and busy-state rules as Cancel.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::tab_walks_close_the_field_cancel_and_save_and_wraps,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::tab_reaches_a_shown_body_between_the_title_and_cancel_and_its_keys_scroll_it,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::the_header_close_closes_the_editor_like_escape, review

### R-B6ZV0: What Stop ends

Stop terminates the agent, shell or command and its entire process tree, including dev servers and other descendants,
then closes the session's terminal tabs and their processes under the same lifecycle claim. The process-cleanup part
states how far Farhelm can find a process tree.

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::stop_kills_the_whole_process_tree,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::stopping_the_agent_closes_a_host_tab_and_its_daemonized_child, review

### R-94YRK: Stop's question about work and tabs

On a Mac, bringing the window forward over Stop never presses it (R-RXA7R), even when Stop would ask no question.

Ask before stopping a working agent or command, a live shell or open terminal tabs. Use Restart's definition of work
(R-ZHVGQ), including confirmed background work while Waiting. Go by the agent's own status even if a blocked mark shows
Waiting. A live Bash or Zsh shell warrants a question regardless of activity. Use "shell" instead of "agent" for it, and
"command" for a command launch with no declared agent type.

Explain that stopping can end running work. Count the terminal tabs the action will close. When the main program has
already exited, name the remaining tabs instead. Stop and suspend includes this warning in its question (R-N0VYH). One
question covers a batch (R-BTHWQ). Skip session confirmations skips this warning (R-CR7XB). The supervisor checks each
Stop at the time it acts (R-9BG71).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::stop_asks_about_work_and_tabs_and_carries_what_its_row_showed,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::skipped_confirmations_stop_and_replace_on_the_click_with_their_rows_guards,
review

### R-PHXYW: A tab that will not close

Stop names tabs as they appeared before it closed any of them. It describes a hidden tab without a number of its own as
a closing terminal tab. The advice counts the agent as ended. An older app can show a different number than the notice
gives (R-ATZEG), and an older host may still name tabs by internal ID (accepted).

The notice in the bell appears once the Stop ends, and names the host and the session as well as the tabs. Reading it
marks it resolved, so that it can be cleared from the history. This covers the app's plain Stop, for one session or
several. A plain Stop's late failures also go to the bell (R-FYHV7). An agent's Stop answers the agent. Stop and suspend
follows R-KND66 instead and puts no such notice in the bell.

When Farhelm cannot read a host's folder of past launches, it cannot tell which tabs a session has until it can
(R-06A3M). A Stop that may close tabs still stops the agent and closes the tabs Farhelm knows of. Its notice says that
other open tabs could not be checked, without naming any. Those keep running and are listed again once the folder can be
read.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::stop_session_forwards_tab_guard_and_cleanup_notice,
test:crates/farhelm-supervisor/src/service/core.rs::stop_names_only_visible_tabs_by_their_position,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_signal_ended_tab_whose_last_sweep_fails_is_hidden_and_does_not_hold_stop,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_stop_keeps_its_tab_notice_in_the_feed, review

### R-CBH9A: Tabs outlive Restart and an agent's own exit

Delete and Replace's teardown end tabs as well (the sessions-delete part).

enforced_by:
test:crates/farhelm/tests/e2e/terminal_tabs.rs::restarting_the_agent_leaves_a_tab_attached_running_and_unswept, review

### R-Y0HXW: No Stop for an unconfirmed launch without a terminal

Examples: a create that was interrupted; a create whose host reported an error while its agent may still start; a
Restart that failed without knowing whether its agent started. The refusal applies to the GUI and every other client,
and changes nothing, open terminal tabs included. It says so and names Delete, which settles such a launch, and Restart,
which settles it too where offered, except that Restart refuses while another agent's host may remain in the session
(R-6BT3F).

A create that failed with no terminal or agent host left and kept its session (R-A2RY0, R-T6ZVQ) is settled as failed,
not unconfirmed: Stop treats its agent as ended and sweeps for what it left.

Why: with no terminal to probe, Stop cannot tell what is running.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_kept_sessions_next_operation_reaps_the_agent_its_create_had_pinned,
test:crates/farhelm-supervisor/src/service/handlers.rs::stop_refuses_an_unconfirmed_terminal_less_launch_whoever_asks,
test:crates/farhelm/tests/e2e/host_creates.rs::stop_refuses_an_unconfirmed_start_and_leaves_it_for_delete

### R-2VNK1: Stop shows its progress

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_late_stop_can_settle_before_the_timeout_reply,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_pending_stop_shows_beside_the_title_and_refuses_only_its_own_sessions_actions,
review

### R-VZ9N7: Shells get a hangup so they save history

The signal is SIGHUP. The supervisor's signal policy that delivers it is R-W2K13.

Why: so the shell can save its history on exit.

enforced_by: test:crates/farhelm-supervisor/src/service/sweep.rs::a_sigterm_ignoring_main_shell_ends_by_hangup, review

### R-XF9CS: Restart with edits launch settings

Restart with opens the session launcher in restart mode before resuming the session's own or a user-named conversation.
For an agent launch it edits model, effort, permissions, wrapper prefix and conversation; for a command launch, command,
resume command and YOLO assertion. Claude (Farhelm) keeps the captured conversation and offers no ID field. What Restart
with may never change is R-2S4A6.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_marks_an_edited_command,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::claude_restart_with_requires_capture_and_never_asks_for_an_id,
review

### R-2YBBH: What Restart with holds

The held fields' editing controls are hidden. The explanation below the command field and the dialog's accessible title
identify the session (R-9JKB8). The primary action's accessible name includes the held agent type, host and folder.
Replace with can change the harness, and Clone can change the folder or host.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::restart_with_holds_its_destination,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::waiting_forms_follow_the_source_title_until_it_disappears,
review

### R-JCMPE: Templates against held fields

Templates and template shortcuts may repeat a held value as a no-op; an actual change is refused without applying any of
the template's edits. Equality: kind and agent compare with the active launch kind and its agent; host with its usable
recorded install identity; folder with the same text ignoring trailing slashes; name with the raw title, byte for byte.
Paths are not expanded or resolved. Initial prompts, and clearing a command's resume choice, remain refused. A template
holding only equal held values applies silently as nothing.

enforced_by:
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::restart_with_applies_equal_held_values_as_nothing,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::restart_with_refuses_a_change_to_a_held_field,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::restart_with_refuses_clearing_a_commands_resume

### R-THAT6: Search results and recent setups against held fields

A search result or recent setup that sets a held field shows disabled and never applies, even when it names the field's
current value, and its help explains which field stays fixed. A keyboard pick or an outdated row that still reaches such
a choice is refused with the same sentence beside the search box, and the draft stays unchanged.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::restart_with_refuses_a_held_field_and_says_why,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::replace_and_restart_show_recent_setups_disabled

### R-RXD4A: Restart with starts from the current settings

For a directly integrated agent, submitting Restart with replaces the launch and clears any persisted mid-session
`/model` or `/effort` choices (R-QHC43).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_marks_an_edited_command,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_marks_an_edited_wrapper,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_marks_edited_custom_flags,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_leaves_an_untouched_oversized_wrapper_unmarked,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_leaves_an_untouched_wrapper_word_with_a_space_unmarked,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_marks_unreadable_text_where_nothing_was_stored,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::new_marks_no_wrapper_or_flags, review

### R-0B625: Restart with without a captured conversation

For Codex (Farhelm), explain that the ID must be one Farhelm saved for Codex (Farhelm) on this host in this folder. Tell
the user to stop any other session using it first. The same capture and goal checks apply with or without an explicit ID
(R-93YG7, R-D5TWK).

Claude (Farhelm) requires a confirmed conversation. Until then, explain why Restart with is unavailable and suggest
starting a new session to keep the history.

For other agent launches except old Grok, a stored resume command or protocol support for resumption makes Restart with
available even without a captured conversation. Its conversation field is then required and explains why. A registered
custom agent also needs a current registration that supports resumption. The editor can open on the saved resume command
while the registration list is loading or unreadable: it keeps the required conversation field visible, explains the
wait beside it, and holds Restart until it has a usable entry. A known deletion of the registration, or its loss of
resumption, explains why Restart is unavailable and removes the conversation requirement. For a deletion the explanation
names the exact required ID, escaped per R-07RYQ. For an Agent tab session it also says **Supports session resumption**
must be on. A Command tab session uses its own resume command (R-XR5J9).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::unread_custom_registration_keeps_the_required_restart_conversation_visible,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::old_grok_recovery_explains_both_restart_refusals,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::disabling_custom_resumption_updates_restart_with,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::claude_restart_with_requires_capture_and_never_asks_for_an_id,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_requires_a_conversation_while_none_can_be_resumed,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_needs_no_conversation_once_it_can_resume,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::restart_with_is_offered_for_a_directly_integrated_launch

### R-V600X: Restart with's action and ordinary rules

The launcher's ordinary controls, templates, validation and Enter rules apply in restart mode. Update the action and
warning when background work starts or ends, even if the agent keeps waiting for the same answer.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_stops_a_working_agent_with_consent,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_warns_when_work_starts_behind_a_question,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_offers_the_launchers_own_choices,
review

### R-6S5D7: When Restart with asks before stopping

The "Stop and restart" action is the confirmation for a working agent. The working rule is Restart's (R-ZHVGQ). Plain
"Restart" gives no permission to stop a working agent, even when a subagent starts while the parent waits.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_stops_a_working_agent_with_consent,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_an_idle_agent_asks_no_consent

### R-19H3A: Validation before anything stops

An invalid edit leaves the agent running.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restart_with_refuses_a_bundle_loading_would_refuse_and_stops_nothing,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_explains_each_command_mistake_before_stopping,
review

### R-QV5GD: The held folder and the folder default

enforced_by: review

### R-Q07H8: Restart with runs the resume command

enforced_by: test:crates/farhelm/tests/e2e/command_shell.rs::restart_and_restart_with_use_their_command_resume_source

### R-GAJC1: When a command launch offers Restart with

The greyed entry's explanation is both a hover tooltip and the entry's accessible description.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_names_why_it_is_not_offered,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::old_grok_recovery_explains_both_restart_refusals, review

### R-EFS5P: Clone is a pre-filled create

Clone is the fresh-conversation counterpart to Restart's resumed one, unless the user names a conversation for this
start.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::the_menus_clone_and_replace_with_open_the_launcher_on_their_row,
review

### R-4M5QD: Where a clone starts

Beyond R-KEN4X (a managed-checkout session clones onto a new managed checkout of its repository): the summary is the
lifecycle view of the checkouts part's rules. The `<title>-clone` naming and its suffixes are R-YVWZJ, other sessions'
directories R-ZBF54, a sandbox or container session's fresh environment R-QFTN1 and R-AZ03K, and choosing an existing
folder again R-6F4CH. A Clone whose environment cannot be identified opens on an existing host and keeps the directory
(R-QNDMB).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_clone_of_a_managed_checkout_starts_on_its_repository_named_clone,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::clone_of_an_environment_session_starts_a_fresh_one_from_its_recipe

### R-33S1Z: Clone is an independent create

Cloning starts a brand-new create through the same form and the same confirmation as an ordinary create (the
session-creation part), so every field can be edited before submitting and the request can be cancelled like any other
create.

enforced_by: review

### R-YXP5M: Clone prefills from stored choices or command fields

The newest launch number wins even if an earlier Rename arrives last. If older records disagree and cannot be ordered,
explain why Clone, Restart with and Replace with must wait for a fresh check or a later confirmed launch. Never change
the choices in a form that is already open when the check completes.

For an agent launch, Clone carries its choices including omitted default fields; for a command launch, its command, YOLO
assertion, declared agent type and resume command.

enforced_by: review

### R-1E95E: Clone allows duplicate titles

The same as any other create.

enforced_by: review

### R-FHFW5: What Replace does

The source session owns its copies of files, pasted text, images and audio, including dictation. They live outside the
checkout (R-3N6VC). Stop and Restart keep those copies. Restart keeps the session's id and conversation too.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::replace_of_a_live_raw_session_creates_a_new_id_and_removes_the_old

### R-QK6P5: What Replace launches

If launch records disagree (R-YXP5M), keep the host refusal visible and withhold the YOLO question. A dispute arising
while the question is open also prevents retrying from those settings.

The usual answers in the app copy the stored launch exactly. An agent's Replace follows R-NSDWM. When the host asks for
YOLO confirmation, **Replace as guarded instead** recompiles the launch as R-W7PNN describes. For a command launch
Farhelm runs the saved start command; a command such as `claude --continue` resumes a conversation itself.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::replace_of_an_agent_launch_copies_its_stored_launch,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::guarded_answer_replaces_with_the_saved_choices_and_delete_guard

### R-P1BHA: Replace from the row menu

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_always_asks_and_carries_the_delete_guard_of_its_row,
review

### R-5ET5A: Create first, then delete

Replace, plain or with an override, runs the create before the delete. If the create succeeds and the removal that
follows fails, the reply says that the new session started and what is known of the original. For a Replace started in
the app, past the reply deadline the notice in the notices bell says so instead and names the original (R-CP3RF,
R-W9SPS). The words must identify the original without relying on the row they appear on, because Replace with… also
shows them in the launcher. The app's message shows no session ID. The helm logs both full IDs. An agent can act only on
an ID, so its reply names both. A result that leaves or may leave both sessions is also saved in the notices bell,
without IDs, even when the reply was timely, because the agent may no longer be listening (R-HFCDH). If the host answers
that the source no longer exists, there is nothing left to remove and Replace succeeds, on every kind of host.

Accepted gap: whether the source is still there after a failed removal depends on how the removal failed; the user
checks or removes it by hand. Replace never rolls the create back, which would kill an agent the caller just asked for,
and never claims success, which would hide a session or an uncertainty the caller needs to see.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_override_whose_create_fails_leaves_the_source_untouched,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_override_whose_delete_fails_after_a_successful_create_explains_cleanup,
test:crates/farhelm-helm/src/sessions_tests.rs::partial_replace_messages_identify_the_original_without_ids,
test:crates/farhelm-helm/src/sessions_tests.rs::agent_replace_reports_partial_outcomes,
test:crates/farhelm-helm/src/sessions_tests.rs::late_replace_reports_unconfirmed_removal_without_ids,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_or_replace_failure_reaches_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_whose_original_is_gone_by_its_removal_succeeds, review

### R-2RVX3: Where Replace is offered

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::old_grok_recovery_explains_both_restart_refusals, review

### R-4WWSV: A slow Replace shows its wait

After about two seconds waiting for the reply, the sidebar, session header and interrupted-session card share a spinner,
the host and elapsed seconds, updated about once a second. The status disappears on the reply. A refusal keeps its
ordinary explanation, including partial failure of the source's removal.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_replace_says_after_two_seconds_how_long_it_has_waited,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::the_cards_replace_shows_its_wait_and_refusal_in_the_card,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::the_wait_line_names_the_local_host_as_the_rest_of_the_app_does

### R-VXX1F: Replace with changes what runs in place

Replace with opens the same create form Clone opens, pre-filled with the source's host, existing directory, title and
launch. The agent or command, model, effort, permissions, wrapper prefix, initial prompt, conversation selector and
title can all be edited before launching. The key use is starting an equivalent session on a different harness or
effort.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_prefills_the_source_and_holds_its_host,
review

### R-8885F: Replace keeps the host and destination

Beyond R-J31VM (Replace with keeps the source's directory and cannot choose a managed checkout). Common ground: the host
and the destination stay the source's, for plain Replace and for Replace with: its folder, and the managed checkout or
repository that folder belongs to. In Replace with their controls are held as Restart with's are (Folder is shown
read-only, with no Where switch, Browse or repository field). A template may repeat them, and is refused only when it
would change them. A search result or recent setup that sets them shows disabled and never applies, even when it names
the current values; a pick that still reaches one is refused with the reason, as in Restart with (R-THAT6). Clone is the
way to start a session in a different folder, repository or host.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_body_naming_another_folder_is_refused_before_anything_is_created,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_body_naming_another_host_is_refused_before_anything_is_created,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::replace_with_drops_an_equal_folder_and_refuses_another_destination,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::replace_and_restart_show_recent_setups_disabled

### R-FZD2N: Replace with is a Replace

As in R-5ET5A, a failed create leaves the source untouched. A failed removal gets the same report as in plain Replace.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_override_whose_create_fails_leaves_the_source_untouched,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_override_whose_delete_fails_after_a_successful_create_explains_cleanup,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::partial_replace_alert_identifies_the_original, review

### R-KAVJ2: One launcher

Clone, Replace with and New share the same layout, controls, search and validation. Launching either creates, or creates
then deletes the source.

enforced_by: review

### R-2PHC8: Replace with's launch button is the delete's confirmation

The warning beside the launch button follows the source's state as the client sees it. Include the loss of an unsent
draft or recovery text (R-WP6AH) even with Skip session confirmations on and even after the agent has ended. While the
source's main program or any tab is alive, the launcher shows Replace's warning. Once both the program and all tabs have
ended, including after a failure or interruption, it still warns about losing the link to the old conversation in
Farhelm if Restart offers to resume it. This says nothing about recovery outside Farhelm. Launching carries the
precondition matching what the launcher showed at the click (the consent rules R-MSEN9 and R-9BG71).

A YOLO or hook-setup question asked in the launcher keeps the failed run it was asked about, as plain Replace's own
question does. The run is the one the refused Replace named, for YOLO, or the one listed when the hook-setup question
opened. If there was none, it is the first one listed while the question is open. While the source shows an Error whose
agent has not ended, an answer may stop only the held run. A newer failed run is refused, whether it follows the held
one directly or after a spell in which the source ran again. Only the failed run is held: when the source starts
running, ends, or gains or loses tabs, the warning and the answer's precondition follow it (R-6DWQA).

Accepted gap: before submission the launcher itself follows the listing, a newer failed run included. Every failed
direct agent not shown as ended gets the same warning, so nothing visible changes when the source restarts and fails
again, and one frame later Launch authorizes stopping the newer run. Pressing the launcher's own Launch button while a
YOLO question is open is a new submission under the same terms, except while another launch is busy. Then nothing is
sent, the question stays, and the launcher says why (R-G2CDR, R-Q8HQG).

Known gap in the app's Replace: when the source is a directly integrated agent showing Error whose agent has not ended
and its failed run has already changed before create starts, single Replace refuses up front before creating anything.
Other preconditions — such as an ended Error row restarted before create, an unseen shell tab opened while the launcher
was open, or a source that changes during creation — are still checked only when removing the source after the new
session exists, leaving both sessions running with Replace's both-sessions-exist error.

An agent's Replace checks its whole guard before creating as well.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_waits_for_the_draft_warning,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_warns_about_a_running_source_and_sends_its_guard,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_follows_the_source_and_sends_the_guard_it_shows,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_waits_for_the_conversation_warning_after_a_late_resume_offer,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_follows_a_newer_failed_run_until_it_is_submitted,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::launch_beside_a_yolo_question_submits_for_the_listed_failed_run,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hidden_preparation_ending_releases_the_yolo_question,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::enter_keeps_the_waiting_yolo_question_until_an_edit,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_yolo_answer_keeps_the_failed_run_that_was_submitted,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_yolo_answer_keeps_its_failed_run_across_a_restart,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_yolo_answer_keeps_the_first_failed_run_its_question_showed,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_permanent_yolo_answer_keeps_the_failed_run_its_request_named,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_answer_keeps_the_failed_run_its_question_opened_on,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_question_holds_no_failed_run_before_it_opens,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_answer_keeps_its_failed_run_across_a_restart,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_answer_keeps_the_first_failed_run_its_question_showed,
review
