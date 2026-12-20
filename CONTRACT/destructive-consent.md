+++
kind = "spanning"
scope = "Consent covers only what was on screen; the supervisor refuses on liveness mismatch; bulk confirmation authorizes only listed identities; what Skip session confirmations skips and never skips; destructive and launch preconditions must be current"
+++

# Consent before destructive actions

This part is the promise that a destructive action does only what the user agreed to on screen. It spans the GUI, which
asks and freezes what it showed, the helm, which forwards the shown state, and the supervisor, which refuses at the
moment it acts when the session has more alive than that. The prompt's own mechanics (freezing, rewording, fallible
answers) are in the GUI prompt module's contract, Restart's own confirmation rule in the sessions-restart part, and the
bulk bar and marks in the session-list part.

## Summary

**What consent covers**

- R-MSEN9: A destructive confirmation authorizes only what the prompt on screen at the click said; a skipped prompt
  authorizes only the state the screen showed (exceptions: R-A4QZ1, R-M5PQW, and verified unreachable leftover agent
  runs on Delete or Replace, R-9BG71).
- R-9BG71: Destructive requests carry the shown state as a precondition (verified no-tabs on Delete/Replace showing no
  tabs; same failed run on Stop/Delete/Replace for non-ended direct Errors), enforced in bulk and with confirmations
  skipped; Delete/Replace ended-agent and failed-run preconditions cover the displayed run (and unconfirmed launches)
  without refusing verified unreachable leftover agent runs (warnings and Restart exception in detail).
- R-T55JR: A destructive prompt names the processes that are still running and says which ones the action would stop; a
  tab Close's question names the shell and everything it started as a whole.
- R-SBZ3E: A consent refusal deletes, replaces or stops nothing of the session's live agent or tabs (a Replace's new
  session already exists, and Restart's settle may end stray earlier launches before its final check), opens no prompt
  by itself, and the next attempt asks afresh from the current state (or skips again while Skip session confirmations is
  on).
- R-7KJS4: A terminal tab opened between a prompt that named open tabs and the click is closed with the others; the
  prompt need not name the exact tabs (accepted).
- R-A4QZ1: Once the main program has exited, consent for Stop, Delete or Replace also covers its leftover background
  jobs, reaped within the containment limits.
- R-2SRFP: Only what a destructive action or a launch is shown and fenced against has to be current.
- R-C8Q6V: GUI convenience state (labels, marks, remembered folders and selections, dialog order) may lag behind a
  delayed helm reply or an agent or CLI change (accepted).

**Skip session confirmations**

- R-CR7XB: The off-by-default Skip session confirmations switch skips exactly the listed Stop, Delete, Replace, Restart
  and tab Close prompts (list and exceptions in detail).
- R-KZ5JW: Skip session confirmations never skips an environment session's Delete, in either form, including bulk
  Delete.
- R-HXPNJ: Skip session confirmations never skips YOLO, host, trash or configuration-import questions, the Restart with
  / Replace with launcher, or the host-wide activity confirmation of environment Suspend and Stop and suspend. Only Stop
  and suspend excludes the clicked session's own Running status.
- R-0CP42: Settings' Sessions section holds the switch, off by default; its help names what it skips and what it
  excludes.
- R-1PRZX: Turning the switch off restores confirmations only once the helm saves it; a refused save keeps them skipped,
  reports beside the switch, and keeps Settings open.

**Bulk Stop and Delete**

- R-BTHWQ: Bulk Stop and Delete ask once when any target needs its ordinary confirmation, unless Skip session
  confirmations is on; a batch with an environment Delete always asks.
- R-MVW5B: The bulk question lists one row per target with status, name, full host and what the action will do,
  including Delete's conditional managed-checkout consequence.
- R-FMMJV: Environment rows in bulk Delete say which Delete they get and its consequences; a whole-resource Delete runs
  once per resource (details).
- R-X4PSX: Bulk Stop never suspends. It excludes session-owned billed environments and unresolved hosts at draw, press,
  confirmation and each dispatch. Skipped rows stay marked and explain why even with confirmations off. Rows name the
  agent and tabs ended and any container left running. Each target shown with no tabs carries a separate no-tabs
  precondition.
- R-G7ACS: A bulk answer authorizes only the listed identities and drawn consequences; a changed target rewords the
  question and nothing dispatches by itself (details).
- R-WDCMN: Cancel, Close and Escape dismiss the bulk question without clearing marks; after confirmation, focus returns
  to the marked count.
- R-849X5: Pending launches and actions on other sessions do not lock the bulk buttons; each action still refuses its
  own busy targets.

**Configuration import**

- R-D49ES: Configuration import always asks for confirmation (never skipped by Skip session confirmations), summarizes
  the inspected bundle (including SSH host tunnel access or clearing) and any version mismatch or discarded Settings
  drafts, warns that importing replaces active configuration, and authorizes only that exact inspected bundle SHA-256
  digest.

## Rules

### R-MSEN9: Consent covers only what the prompt said

This covers every destructive confirmation: Stop, Delete, Restart, Restart with, Replace and Replace with, a terminal
tab's Close, permanent deletion in the archived-checkout trash, whose answer applies only to the hosts and checkouts it
was asked about, and configuration import (which authorizes only the exact inspected bundle digest, R-D49ES). A tab
Close applies only to the tab its question named, or with the question skipped, to the tab on screen at the click
(R-453WA, R-M0DN7). It includes a prompt that rewords itself while it is open because the session changed underneath it:
the answer applies to the wording on screen at the click, never to a state the user was not shown. When Skip session
confirmations skips a prompt, the click authorizes only the state the screen showed, under the same guards (R-9BG71).
The exceptions are leftover background jobs after the main program exited (R-A4QZ1), processes that ignored hangup after
the session read as ended (`CONTRACT/process-cleanup.md`, R-M5PQW), and verified unreachable leftover agent runs
(earlier or half-started runs, or a run whose runtime was lost, not held by the displayed session) stopped by Delete or
Replace (R-9BG71).

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_confirmation_acts_only_on_what_it_showed,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_batch_acts_only_on_the_marks_shown,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_delete_keeps_the_shown_guard_after_an_agent_restarts,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_refuses_a_tab_shown_on_its_own_until_it_is_on_screen,
review

### R-9BG71: The supervisor refuses more than was shown

The request carries the precondition matching what was shown, and the supervisor refuses, at the moment it acts, when
the session has more alive than that:

- a Delete or Replace whose prompt said nothing was alive (or that asked nothing, because the session showed nothing
  alive) is refused if the agent or any terminal tab is running;
- a Delete or Replace whose prompt warned only about open terminal tabs is refused if the agent is running again;
- a Stop whose click showed no tabs is refused if any tab is open;
- a Stop whose click showed an ended agent is refused, before stopping anything, if the agent is alive again or cannot
  be confirmed ended;
- a Restart whose prompt did not say it stops a running agent is refused if the agent is working.

Exception: as for a Restart with no prompt, an idle, waiting or unknown agent is still stopped unasked (R-ZHVGQ).

A Delete or Replace that showed no open terminal tabs must refuse before teardown if any tab is open or the supervisor
cannot verify that none are open, even if the agent was shown as running. This includes Replace with and applies to
individual and bulk actions and when confirmations are skipped. A warning that explicitly covers all tabs still covers
them.

A directly integrated agent showing Error can still be running unless its listing reports that its agent has ended.
While the agent is not shown as ended, Stop, session Delete and Replace (including Replace with) may stop that displayed
run (plus any verified unreachable leftover agent runs on Delete or Replace), including in a batch or when confirmation
is skipped; if the displayed run has changed or cannot be identified, refuse before teardown (the same run having since
ended still matches). Once the listing shows the agent has ended, Stop, Delete and Replace follow the ordinary
ended-agent consent rules.

Exception for Delete and Replace: ended-agent and failed-run preconditions on Delete and Replace (including Replace
with, bulk actions, and skipped confirmations) guard the displayed current run (or an unconfirmed launch with no
runtime) and open tabs, not verified unreachable leftover agent runs — earlier or half-started runs, or a run whose
runtime was lost, in recorded hosts no runtime holds — which Delete and Replace verify fail-closed and stop
automatically alongside leftover background jobs (R-A4QZ1). Foreign session tags, unreadable or corrupt launch records,
refused socket directories, unreadable recorded hosts, and open terminal tabs still refuse before teardown.

A tab Close carries no such liveness precondition: its question says that closing kills the terminal's shell and every
process it started, so the answer covers whatever runs in that tab at the click. What it must match is the tab
(R-MSEN9).

Why: these races are reachable in ordinary use because the command line and agents act on sessions while a GUI is open.

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::an_agent_only_confirmation_refuses_a_new_tab,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_failed_run_guard_spares_a_replacement_even_when_it_fails_the_same_way,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::marked_delete_sends_the_drawn_no_tabs_guard,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_guards_against_new_tabs_when_the_warning_names_only_the_agent,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_tabs_only_confirmation_refuses_a_running_agent_but_closes_tabs,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_guards_roots_and_ends_a_host_agent,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::stop_tab_consent_is_checked_for_host_tabs_and_for_an_ended_agent,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::ended_agent_stop_consent_refuses_a_restarted_host_agent,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restarting_a_working_session_without_consent_is_refused_and_kills_nothing,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_guard_sent_before_its_agent_ended_still_matches_that_run,
test:crates/gui/farhelm-gui/src/session_list/delete.rs::an_ended_direct_agents_error_row_takes_the_ended_agent_consents,
review

### R-T55JR: A destructive prompt says what it would stop

A tab Close's question names the terminal's shell and every process it started as a whole, not each program running in
the tab (R-9BG71).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/stop.rs::the_consequence_names_the_agent_only_while_it_lives_and_counts_the_tabs,
review

### R-SBZ3E: What a refusal does

A Replace has already created its new session by the time of a refusal and reports both sessions. Restart settles stray
earlier launches before its final consent check (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`,
R-BB0YW), so a late refusal leaves only what that settle did to earlier launches and leaves the current agent and tabs
untouched. The next attempt asks again from the current state, skipping its question again if the setting remains on.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restarting_a_working_session_without_consent_is_refused_and_kills_nothing,
review

### R-7KJS4: Tabs opened after a tab-naming prompt

This holds whether the prompt named open tabs alone or together with stopping the agent.

Accepted gap: a tab opened after such a prompt was shown is closed without its own consent.

enforced_by: review

### R-A4QZ1: Leftover background jobs

This is the exception to R-MSEN9: when the main program has exited, consent for Stop, Delete or Replace also covers
those jobs, though the prompt (or the skipped prompt) showed only an ended program. The operation reaps the ones it can
identify within the containment limits of the process-cleanup part.

enforced_by: test:crates/farhelm/tests/e2e/host_terminals.rs::stop_reaps_a_child_that_outlived_its_killed_host,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_restart_reaps_a_daemon_left_by_a_self_exited_agent, review

### R-2SRFP: What has to be current

Other GUI state may lag (R-C8Q6V).

enforced_by: review

### R-C8Q6V: Convenience state may lag

Convenience state in the GUI (labels, marks, remembered folders and selections, the order dialogs open in) may lag
behind a delayed reply from the helm or a change an agent or the command line made. R-2SRFP bounds this.

enforced_by: review

### R-CR7XB: What Skip session confirmations skips

The off-by-default **Skip session confirmations** switch in Settings skips: session row, header and bulk Stop; session
row and bulk Delete; row Replace; header Restart, Replace and Delete; interrupted-card Replace; terminal-tab Close; and
the running-program check of the marked bar's Restart/Replace Replace (the session-list part). Each skipped action runs
on the first click through the ordinary action path, with consent from the state shown by that render.

Exceptions: an environment session's Delete (R-KZ5JW); a single session's Delete while it has an open terminal tab
(R-PAD9D, the sessions-delete part); and the questions of R-HXPNJ. Where Stop and suspend replaces plain Stop on a
billed session-owned environment, the switch skips only the clicked session's open-tabs question.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::skip_session_confirmations_runs_bulk_stop_and_delete_unasked,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::skipped_confirmations_stop_and_replace_on_the_click_with_their_rows_guards,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_confirmations_delete_on_the_click_with_the_rows_guard,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::skipped_confirmations_replace_from_the_card_at_once,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_skipped_restart_question_goes_ahead_with_consent_for_the_working_agent,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::the_delete_shortcut_with_questions_skipped_deletes_the_open_session_at_once,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::skipped_questions_close_at_once_side_by_side_and_a_refusal_shows_on_its_tab,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::with_confirmations_skipped_each_request_carries_the_drawn_rows_consent,
review

### R-KZ5JW: Environment Delete always asks

Beyond R-T5Y4Q (a sandbox session's Delete confirmations are never skipped): this holds for every environment session
and for both Delete forms, including bulk Delete: neither the Delete that asks the environment's Farhelm and may remove
the environment with its last session, nor the whole-resource Delete, is skipped.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::the_header_and_the_shortcut_always_ask_an_environment_delete,
review

### R-HXPNJ: What the switch never skips

The switch does not skip YOLO, host, trash or configuration-import questions, or the Restart with or Replace with
launcher. Host setup and removal keep their own separate choices (the Hosts switches). Environment Suspend and Stop and
suspend keep the host-wide activity confirmation of the environments-sandbox-sessions and environments-containers parts.
Stop and suspend still checks for activity even when the switch skips the open-tabs question (R-N0VYH).

enforced_by: review

### R-0CP42: Where the switch lives

Beyond R-CR7XB (what the switch skips): the switch is in Settings' Sessions section, off by default. Its help names
Stop, Delete, Replace, Restart and tab Close and notes the exclusions: YOLO, host, trash and configuration-import
questions, deleting a single session with open terminal tabs (R-PAD9D), and deleting a sandbox or container session
(R-KZ5JW).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::each_switch_saves_its_own_preference_field_under_the_preferences_key,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_skip_confirmations_help_names_configuration_import,
review

### R-1PRZX: Confirmations come back only once saved

Turning the session-confirmation opt-out off restores confirmations as soon as the helm saves the choice, not before. A
refused save leaves confirmations skipped, says so beside the switch, and the switch goes back to the stored choice.
Closing Settings waits for that save, so a refusal keeps Settings open with that error. The error stays until that
switch's next save starts.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_switch_save_keeps_a_waiting_close_open_on_its_page, review

### R-BTHWQ: When bulk Stop and Delete ask

Beyond R-KZ5JW (an environment Delete is never skipped): bulk Stop and Delete ask once when any target would need its
ordinary confirmation, unless **Skip session confirmations** is on; a batch containing an environment Delete always
asks, even with the switch on.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::skip_session_confirmations_runs_bulk_stop_and_delete_unasked,
review

### R-MVW5B: The bulk question's rows

The managed-checkout consequence for Delete is the same conditional one the single-session Delete states.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_delete_question_lists_each_target_and_cancel_keeps_the_marks

### R-FMMJV: Environment rows in bulk Delete

Rows of a sandbox or container the helm is connected to state both outcomes: the session and its checkout are deleted,
and if it is the last session there, the sandbox or container and all its files go too. Rows of one the helm could not
ask when the question opened name the whole-resource Delete consequence, including when several marked sessions share
it; that Delete runs once per resource.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_connected_environments_marked_sessions_each_get_their_own_delete,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::an_unconnected_environments_marked_sessions_share_one_whole_delete

### R-X4PSX: Bulk Stop rows

Stop names the agent and terminal tabs it ends, with a separate no-tabs precondition for every target whose displayed
state showed no tabs. A container row says that the container keeps running.

Bulk Stop never suspends a host. Sessions that require Stop and suspend and those whose host ownership or provider
Farhelm can't verify stay out of the question and the batch (R-RY01J). Check at draw, press, confirmation and each
dispatch. A host change can remove a target from the open question but never add one. A skipped row keeps its mark and
explains why it was skipped, even with confirmations off.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_stop_asks_about_tabs_and_freezes_each_rows_preconditions,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::marked_stop_sends_the_drawn_no_tabs_guard,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_stop_of_an_environment_session_says_what_keeps_running,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_host_change_narrows_the_bulk_stop_question

### R-G7ACS: A bulk answer authorizes only what it listed

The answer authorizes only the listed identities and drawn consequences. An accepted changed target rewords the question
and replaces its opening; authoritative disappearance can remove a target, while a filtered, partial, failed or
non-authoritative omission cannot. An old answer cannot authorize a replacement question. At the answer, the only
targets dropped are those that have stopped being displayed or marked and, for bulk Stop, those the host check excludes
(R-X4PSX). That check also applies when rewording the question and before dispatch. It can never add a target. Changed
facts or confirmation preferences never dispatch a destructive action by themselves.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_changed_target_rewords_the_question_which_never_gains_one,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_confirmation_rechecks_the_host_before_reword,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_batch_acts_only_on_the_marks_shown,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_answer_after_a_reword_acts_on_the_new_value_once_it_is_shown, review

### R-WDCMN: Dismissing and confirming the bulk question

The marked count stays programmatically focusable so focus can return to it.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_delete_question_lists_each_target_and_cancel_keeps_the_marks,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::the_count_is_focusable_but_not_a_tab_stop, review

### R-849X5: Bulk buttons are not locked by other work

Completion and failures use the ordinary rows and open-session surfaces.

enforced_by: review

### R-D49ES: Configuration import asks, and authorizes one file

Importing a configuration replaces this Farhelm's active configuration, so it always asks first, and Skip session
confirmations never skips the question (R-HXPNJ). The question summarizes the bundle the helm inspected (what it holds,
whether it includes credentials, and the Farhelm version it was exported from), says when that version differs from this
one, says which unsaved Settings drafts the import would discard, and warns that the import replaces the active
configuration.

If the bundle includes outbound tunnels for ordinary SSH hosts, the question gives the tunnel and host counts and
explains that the imported hosts can reach those local services once connected. If it includes none, the question warns
that importing clears any outbound tunnels configured on this Farhelm's ordinary SSH hosts.

The answer authorizes only the file that was inspected: the import request carries that file's SHA-256 digest as
`expected_sha256`, and the helm refuses a request whose bundle has a different digest before it takes any lock or
changes anything. A version mismatch is imported only when the request sets `allow_version_mismatch`, which the desktop
app offers only behind a blunt warning that importing across versions may result in undefined behavior; without it the
helm refuses. A refusal the helm gives before changing anything (the file, its digest or version, a blocker) keeps the
question open with the helm's reason, so the user can wait out a blocker or cancel and pick another file; an answer that
leaves it unknown whether the import committed closes the question instead (R-5YFKT).

enforced_by:
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_of_a_file_other_than_the_inspected_one_is_refused_before_any_lock,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_import_question_counts_ssh_tunnels_and_warns_about_local_access,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_import_question_warns_when_ssh_tunnels_will_be_cleared,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_version_mismatch_imports_only_when_the_request_accepts_it, review
