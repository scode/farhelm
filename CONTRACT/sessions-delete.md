+++
kind = "spanning"
scope = "Delete in any state: confirmations for open tabs, partial progress without rollback, archive never blocks Delete, Delete and Replace notices, viewer state after a failed Delete"
+++

# Deleting a session

This part is the promise of what Delete does to a session, from the confirmation to the notices it leaves behind. It
spans the GUI, the helm, the supervisor and its checkout archive: any of them can break it. Skip session confirmations
itself is in the destructive-consent part, the checkout archive and its trash in the checkouts and checkouts-trash
parts, and the notices bell in the notifications-notices part.

## Summary

**What Delete does**

- R-K3WPG: Delete removes the session and its stored state in any state, terminating the agent or shell and its terminal
  tabs if they are running.
- R-PAD9D: Delete's confirmation names the live program or open tabs. Unless skipped, it asks about interrupted sessions
  with or without Resume, names them and explains the loss of any chance to resume them in Farhelm. Deleting a session
  with an open terminal tab always asks (row menu, header, Delete shortcut, or bulk Delete of marked sessions), even
  with session confirmations skipped.
- R-W1MDY: Delete gives a live agent or shell its own chance to exit first, and the row stays until the supervisor
  confirms the whole process tree is gone (except a confirmed force-delete over an unreadable launch record, detail).
- R-GDF5Z: The client that started a Delete shows it as an expected wait on the row, the header and a scrim over the
  terminal, holding back the terminal's "Detached" notice until the answer arrives.

**Partial progress**

- R-1N89H: A failed Delete may leave partial progress with no rollback; it reports the failure visibly and a later
  Delete can finish cleanup.
- R-QV14R: Partial deletion alone is not a defect and needs no transactional recovery; the allowance covers Delete only,
  not removing attachment files during Stop.

**The checkout archive never blocks Delete**

- R-0H21T: Archiving never blocks deleting a session: if the checkout cannot be archived safely, Delete still removes
  the session, releases the checkout and leaves the folder (after a failed move, possibly at its journaled archive
  destination: R-74JV4).
- R-74JV4: A Delete or Replace that leaves a checkout unarchived is never silent: the notice says Farhelm could not
  finish moving the checkout to the trash (in a disposable environment, deleting it). It names the path, any possible
  journaled destination and, where known, the reason. It appears wherever the result is shown, with host and session
  context when known in the app's band and Copy path for recorded left-behind folders, and is also saved in the rail's
  notices bell (best effort). A later Delete's result never replaces it.

**Delete and Replace notices**

- R-CP3RF: Every cleanup notice of a Delete or Replace, such as a checkout left behind, is saved in the rail's notices
  bell even when the reply was timely; if the reply to the app had already timed out, so is the reason the operation
  failed or could not be confirmed, and so is any agent's Replace that leaves or may leave both sessions (a
  whole-environment Delete follows `crates/farhelm-helm/src/environment/CONTRACT.md`, R-3575J).
- R-3SVK0: An agent-requested Delete (`farhelm agent delete`) or Replace (`farhelm agent replace`) that succeeds always
  puts its Delete notices in the notices bell as well as in the agent's answer, even when its reply is timely. R-WJ1HG
  says where a failed removal puts a Podman warning. Also save an agent's Replace that leaves or may leave both
  sessions, even if the new program never started (R-5ET5A).
- R-BBMQG: A Delete or Replace notice in the bell names the host and session (when known) and shows the cleanup details
  (checkout left behind with path, Copy path when recorded, and reason, or unconfirmed container stop), or, for one that
  ended after its reply deadline or an agent's Replace that leaves or may leave both sessions, names the session and
  says that the Delete or Replace failed or could not be confirmed, and why. A late failure to delete a whole sandbox or
  container names the host, says which of the two it is and why it failed, and names no session (R-3575J).
- R-FN8KY: Reading a Delete or Replace notice in the bell, or dismissing its copy in the app's window, marks it resolved
  so it can be cleared.

**After a failed Delete**

- R-4QCZA: On a timely refusal of one non-environment session's Delete because Farhelm cannot verify what runs or read a
  launch record, the app offers once to delete it anyway, starting on Cancel, unless a known blocker remains or the user
  moved on.
- R-69EG5: If Delete fails after disconnecting a viewer, reconnecting to a surviving terminal and staying detached are
  both acceptable; implement the simpler, and neither is a defect.
- R-5ZTSZ: After a failed Delete, the cleanup failure stays visible until the user dismisses it, starts another
  operation on the session, or the window resets (R-FYHV7).
- R-NGMQG: Recovery after a failed Delete must not restart an agent.
- R-FKDYP: A session record retained after a failed Delete does not promise that its terminal or scrollback survived
  cleanup (accepted).

## Rules

### R-K3WPG: Delete removes the session in any state

Delete removes the session and its stored state, in any state, terminating the agent or shell and each of its terminal
tabs if they are running.

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::delete_removes_session_terminal_and_row,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::delete_works_on_a_terminal_less_session,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::deleting_a_session_takes_its_tabs_and_their_daemonized_descendants

### R-PAD9D: Delete's confirmation and open tabs

Delete's confirmation names the main program or open tabs when present, unless session confirmations are skipped
(R-CR7XB lists what still asks). From every entry point, ask before deleting an interrupted session even without Resume,
unless R-CR7XB permits skipping. Name each affected session and explain that deletion removes any chance to resume it in
Farhelm. A session with an open terminal tab is always asked about, whether its Delete comes from the row menu, the
header, the Delete shortcut, or a bulk Delete of marked sessions (whether one session or several are marked, from the
marked bar or the combined marked context menu), even with Skip session confirmations on; this is judged from the row as
drawn, like any consent. An excluded marked session (such as an environment session already being deleted, R-RY01J) does
not force confirmation for remaining tabless targets.

Why: so that a keystroke meant for a tab cannot end the session and every tab, and so Delete's confirmation policy does
not differ by entry point (R-KJ5VF).

enforced_by: test:crates/gui/farhelm-gui/src/session_list/delete.rs::a_shell_sessions_delete_question_names_the_shell,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::interrupted_rows_ask_with_or_without_resume,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_interrupted_delete_keeps_the_ended_guard,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::header_delete_warns_about_losing_resume,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::interrupted_targets_share_one_delete_question,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_confirmations_still_ask_before_deleting_a_session_with_open_tabs,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::open_tabs_keep_the_header_delete_asking_with_questions_skipped,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::the_delete_shortcut_asks_with_questions_skipped_while_tabs_are_open,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::with_confirmations_skipped_deleting_one_marked_running_session_with_a_tab_asks,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::with_confirmations_skipped_deleting_one_marked_ended_session_with_a_tab_asks,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::with_confirmations_skipped_one_session_with_tabs_makes_a_bulk_delete_ask_about_all,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_left_out_sessions_tabs_do_not_make_a_bulk_delete_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::marked_delete_asks_about_a_drawn_tab_that_has_since_closed,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::the_marked_menus_delete_asks_about_open_tabs_with_confirmations_skipped,
review

### R-W1MDY: Delete stops the process tree before the row goes

Stopping a live agent or shell during Delete can take a few seconds, since it gets its own chance to exit first.

A directly integrated agent gets the same chance: the supervisor ends its process tree with the same grace, and ends its
agent host after that.

A force-delete the user confirmed removes the row although a shell or host process behind the unreadable record may keep
running (R-M9NRD).

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::delete_kills_the_whole_process_tree,
test:crates/farhelm/tests/e2e/direct_agents.rs::delete_ends_the_agent_host_and_reaps_every_descendant,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_an_unreadable_launch_record_and_keeps_the_session,
review

### R-GDF5Z: A committed Delete is shown as an expected wait

From the moment a Delete is committed until the supervisor's answer arrives, the client that started it shows it
prominently, as an expected wait rather than an error:

- the row shows a spinner and replaces its title with the current step. It says it is stopping the agent, shell or
  command, stopping its terminal tabs when only those are alive, or deleting if both have ended.
- the open session's header shows the same in place of its actions;
- a scrim over its terminal says it again.

The terminal's own "Detached" notice, which the Delete itself causes, is held back meanwhile. If the Delete fails, the
row and header come back with the refusal shown, and a held notice appears. Other clients are not covered by this rule.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_pending_delete_shows_on_its_row_refuses_another_and_leaves_the_rest_alone,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_headers_delete_asks_even_with_nothing_alive_and_its_progress_replaces_the_actions,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_pending_delete_puts_a_scrim_over_the_terminal_until_the_helm_answers,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::the_terminal_holds_back_what_the_delete_does_to_it,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_refused_delete_shows_the_notices_it_held

### R-1N89H: Partial progress without rollback

Deletion may make partial progress before failing, including removing attachment files while retaining the session row
for retry. There is no rollback guarantee. The failure is reported visibly, and a later Delete is allowed to finish
cleanup. A retained row does not mean state already removed has been restored.

Accepted gap: a failed Delete may have removed some state, such as attachment files, while the row remains.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_delete_fails_closed_when_attachments_cannot_be_detached, review

### R-QV14R: Partial deletion is not a defect

Beyond R-1N89H: an explicitly requested Delete may partially remove a session's state before a later step fails,
including its attachment files while its database row remains listed for retry. The failure must be visible, and another
Delete must be able to continue cleanup. Rollback or preservation of already-removed files is not required; reviewers
must not flag partial deletion alone as a defect or require transactional recovery machinery for that accepted outcome.
This allowance applies to Delete, not to removing attachment files during Stop.

enforced_by: review

### R-0H21T: Archiving never blocks Delete

When the checkout cannot be archived safely, for any reason (its folder or root not matching what was recorded, the move
failing, or the outcome of an earlier move attempt being impossible to establish), Delete still removes the session,
releases the checkout from Farhelm's management, and leaves the folder behind (after a failed move, possibly at its
journaled archive destination). R-74JV4 says how the user learns of it.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::a_refused_archive_rename_leaves_the_checkout_with_a_notice,
test:crates/farhelm-supervisor/src/service/teardown.rs::archive_parent_sync_failure_completes_delete_with_a_notice

### R-74JV4: An unarchived checkout is never silent

Delete completes with a visible notice that Farhelm could not finish moving the checkout to the trash (or, in a
disposable environment, deleting it). The notice names the checkout path and, where known, the reason. Wherever Delete's
result is shown, the notice is shown with it. The app's window names the session and host with it when known, and offers
Copy path for each left-behind folder path kept with the notice (R-068V0). When a failed move leaves the folder's
location uncertain, that includes the archive destination when it is known. In the app's window it stays until the user
dismisses it or the window's session with its helm is reset; notices from several Deletes are shown together, and a new
one scrolls into view without moving focus. A refused or failed archive step does not fail Delete: the session and its
checkout registry row are retired and the reply carries the notice. After a failed move the folder may be at its
journaled archive destination, and the notice then names that destination rather than claiming the folder stayed put.

The notice is saved in the rail's notices bell once per deleted session, however the reply went (R-CP3RF, R-3SVK0), and
stays until the user clears it or its host is removed (R-GSDNM). Dismissing it in the app's window marks the saved one
read, which resolves it (R-FN8KY) and never deletes it. A save or mark that fails is only logged, and never fails the
Delete or Replace; a lost mark only leaves the entry unread.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::a_refused_archive_rename_leaves_the_checkout_with_a_notice,
test:crates/farhelm-supervisor/src/service/teardown.rs::archive_parent_sync_failure_completes_delete_with_a_notice,
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_passes_the_supervisors_notice_to_the_caller,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_reply_carries_the_source_deletes_notice,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::dismiss_marks_only_the_bands_saved_notices_read,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::a_path_notice_keeps_the_scroll_stop_and_tab_reveals_copy,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::a_delete_whose_checkout_was_not_archived_shows_the_helms_words_in_the_band,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::a_later_notice_joins_the_band_and_one_with_nothing_to_report_keeps_it,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::a_notice_added_to_a_full_band_scrolls_into_view_and_focus_stays,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::the_band_survives_switching_sessions_and_a_reset_drops_it,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::the_band_keeps_a_count_until_its_environment_moves_on,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_delete_names_every_folder_it_left_behind

### R-CP3RF: Delete and Replace outcomes reach the bell

A cleanup notice is saved once per deleted session, whether the client was still waiting, had stopped waiting or was an
agent (R-3SVK0). For the app, a failure or unconfirmed outcome is saved only when the client had stopped waiting; a
timely one is in the reply alone. For an agent, R-3SVK0 says what is saved.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_keeps_its_checkout_notice_in_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_passes_the_supervisors_notice_to_the_caller,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_reply_carries_the_source_deletes_notice,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_or_replace_failure_reaches_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_or_replace_that_lost_its_answer_is_unconfirmed

### R-3SVK0: Agent-requested Delete notices always reach the bell

The notices concerned are the checkout notice and any other cleanup warning the Delete, or Replace's removal of the old
session, reports, such as a Podman container whose stop could not be confirmed. They are saved to the notices history
even when the reply is timely.

A failed Delete keeps its session. The same applies when a Replace fails to remove the original. Unless it was
destroying the session's environment, a Podman warning it reports is in the agent's error and in that session's
notifications (R-WJ1HG), and adds no notice of its own to the notices history.

An agent's Delete that fails or can't be confirmed answers the agent alone. So does a Replace known to have left no
replacement session. One that leaves or may leave both sessions is also saved in the bell (R-5ET5A).

Why: the asking agent may not pass the notice on.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_preserves_the_card_guard_and_checkout_notice,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_delete_keeps_the_container_warning

### R-BBMQG: What a Delete or Replace notice in the bell shows

Beyond R-CP3RF (which notices are saved), such a notice names the host and, when it was recorded, the session. A
whole-environment failure names the sandbox or container alone (R-3575J). If a session Delete or Replace failed, it says
so and gives the reason. If its outcome could not be confirmed, it says that instead and never calls it a failure.
Otherwise it shows the Delete's cleanup details, including the path and reason for any checkout left behind and any
container whose stop could not be confirmed. Each left-behind folder path kept with the notice has Copy path (R-068V0).
Older saved notices have neither the button nor, for a cleanup notice, the session.

When a kept sandbox's or container's discarded checkout could not be moved aside, this notice says how the Delete ended,
and a trash cleanup notice can name the same folder (`CONTRACT/checkouts-trash.md`, R-20W3N). Both stay: only the second
offers Retry now and resolves when the folder is gone.

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::late_delete_and_replace_notices_say_how_they_ended_and_name_the_session,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::a_cleanup_notice_names_the_session_and_copies_each_recorded_path,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::a_whole_environment_failure_names_the_machine_without_a_session,
review

### R-FN8KY: Reading a Delete notice resolves it

Reading such a notice, or dismissing the window's copy of it (best effort, R-74JV4), marks it resolved, so that it can
be cleared from the history.

enforced_by: test:crates/farhelm-helm/src/notices.rs::a_late_checkout_notice_can_be_cleared_after_it_is_read,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::dismiss_marks_only_the_bands_saved_notices_read,
test:crates/gui/farhelm-gui/src/session_list/delete_notice_tests.rs::dismiss_leaves_a_notice_that_arrived_after_the_frame_unread,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_replaces_delete_notice_shows_in_the_band_while_the_replacement_has_work_running,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_containers_count_retires_when_it_is_deleted_and_its_notice_stays

### R-4QCZA: Offering to delete a stuck session

If Farhelm cannot verify what still runs, confirming stops whatever runs in the session and deletes it. If Farhelm
cannot read a saved launch record, confirming also accepts that an untracked shell or host process may keep running
(R-9BG71).

An environment session gets neither warning. It can be removed with its environment (R-9953G, R-0RC7R). A session on a
standalone sandbox host and a retired containerized session are eligible for both. Neither is offered when Farhelm
already knows it could not succeed, for example over another session's host or an unsafe socket directory (R-9BG71). A
refusal that comes after the app stopped waiting shows in the notices bell without the offer. Bulk Delete, Replace and
an agent's Delete never offer either override.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_refused_row_delete_warns_once_and_sends_only_the_confirmed_override,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_header_and_shortcut_never_skip_a_delete_warning,
review

### R-69EG5: Viewer state after a failed Delete

If Delete fails after disconnecting a viewer, automatically reconnecting to a surviving terminal and remaining detached
until the user reconnects are both explicitly acceptable. Prefer whichever is simpler to implement. Reviewers must not
treat either outcome alone as a bug, or require additional recovery machinery to choose between them.

enforced_by: review

### R-5ZTSZ: The cleanup failure stays visible

This holds whichever viewer outcome R-69EG5 produces. Apart from a window reset, Farhelm never hides the failure on its
own while the session remains (R-FYHV7).

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_refused_delete_shows_the_notices_it_held,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_refusal_shows_on_the_row_until_the_next_delete_starts,
review

### R-NGMQG: Recovery never restarts an agent

enforced_by: review

### R-FKDYP: A retained record does not promise the terminal

Accepted gap: retaining the session record after failed cleanup does not guarantee that its terminal or scrollback
survived.

enforced_by: review
