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

- R-MSEN9: Deleting a session, including through Replace, covers its temporary prompt attachments without a separate
  warning or recovery promise (R-A24HN). A destructive confirmation otherwise authorizes only what the prompt on screen
  at the click said, and a skipped prompt authorizes only the state the screen showed. Both have exceptions (R-7KJS4,
  R-A4QZ1, R-M5PQW, work that starts after a Stop click with confirmations skipped and verified unreachable leftover
  agent runs on Delete or Replace under R-9BG71, and accepted same-text failed-run re-arming in R-G7ACS and R-2PHC8). An
  answer to a question or card about an agent applies only to that agent, except a Stop card that couldn't describe its
  target in time (R-5PPQY). Ask separately before each Codex (Farhelm) resume with an active or unknown goal (R-D5TWK).
- R-9BG71: Destructive requests carry the shown state as a precondition (verified no-tabs on Stop/Delete/Replace showing
  no tabs; same failed run on Stop/Delete/Replace for non-ended direct Errors), enforced in bulk and with confirmations
  skipped, except on a single session's Delete the user confirms again after an override warning (detail). Stop, Delete,
  Restart and Replace from the app always require the same agent, even after that warning. Delete/Replace ended-agent
  and failed-run preconditions cover the displayed run (and unconfirmed launches) without refusing verified unreachable
  leftover agent runs (warnings, an unanswering main terminal or covered tab, and the Restart exception, in detail).
  Restart and desktop Stop (including Stop and suspend) refuse to stop work without consent, even while Waiting. With
  Skip session confirmations on, Stop can end work the same agent began after the click. Restart can end work only if
  the session showed work at the click. Recheck the thread, launch and goal on every Codex (Farhelm) resume, including
  bulk Restart (R-D5TWK). For an agent Stop card, a displayed zero guards against open tabs, but the displayed status
  never binds approval to an ended agent or a particular failed run (R-1K60C).
- R-T55JR: A destructive prompt names the processes that are still running and says which ones the action would stop; a
  tab Close's question names the shell and everything it started as a whole. Session and tab help warns that a tmux
  server first started there can end with it, taking work added from other logins too.
- R-SBZ3E: A consent refusal deletes, replaces or stops nothing of the session's live agent or tabs (Replace's new
  session may already exist, and Restart may end stray earlier launches before its final check or reconnect a working
  agent it found), opens no prompt by itself (except the override warning after a single session's Delete, detail), and
  the next desktop attempt applies the ordinary confirmation rules to the current state, including the limits on Skip
  session confirmations (R-CR7XB). A saved Always allow survives an agent Stop refusal. A later Stop covered by that
  permission can close tabs without asking (R-1K60C).
- R-7KJS4: Where the session list showed open tabs, Stop, Delete or Replace also closes a tab opened too recently for
  the list to show it, between the prompt and the click, or while a session in a batch waits for its turn (accepted).
  The prompt need not name the exact tabs. This includes Stop with the prompt skipped. The opening tab takes focus
  immediately. Early typing reaches its shell only once the tab is listed and ready, never while one of Farhelm's own
  questions is on screen, and not if the user has started a Stop, Delete or Replace of the session in this window since
  pressing New terminal (detail). A failure keeps focus until dismissal or departure.
- R-A4QZ1: Once the main program has exited, consent for Stop, Delete or Replace also covers its leftover background
  jobs, reaped within the containment limits. The help for these controls says they can stop background jobs even after
  the agent or shell exits.
- R-2SRFP: Only what a destructive action or a launch is shown and fenced against has to be current.
- R-C8Q6V: GUI convenience state (labels, marks, remembered folders and selections, dialog order) may lag behind a
  delayed helm reply or an agent or CLI change (accepted).

**Skip session confirmations**

- R-CR7XB: The off-by-default Skip session confirmations switch skips exactly the listed Stop, Delete, Replace, Restart
  and tab Close prompts, including the marked bar's replacement question, with the exceptions below. On Stop and suspend
  it skips only the questions about a working agent, a live shell or open tabs. Replacing a session with an open
  terminal tab, an unreliable last status, an unsent draft or recovery text (R-WP6AH) still asks.
- R-KZ5JW: Skip session confirmations never skips an environment session's Delete, in either form, including bulk
  Delete.
- R-HXPNJ: Skip session confirmations never skips goal, YOLO, host, trash or configuration-import questions, the Restart
  with / Replace with launcher, or the activity and mixed-selection warnings for Suspend and Stop and suspend. Only Stop
  and suspend can exempt work confirmed by a fresh reading on the sessions it stops (R-N0VYH).
- R-0CP42: Settings' Sessions section holds the switch, off by default. Its help names what it skips, including the Stop
  question about work, live shells and tabs on Stop and suspend. It names the exclusions, including activity and
  mixed-selection warnings, Delete and Replace with open terminal tabs or an unreliable last status and Replace when it
  would lose an unsent draft or recovery text (R-WP6AH).
- R-1PRZX: Turning the switch off restores confirmations only once the helm saves it; a refused save keeps them skipped,
  reports beside the switch, and keeps Settings open.

**Bulk actions**

- R-BTHWQ: Unless confirmations are skipped, bulk Stop and Delete ask once if any target needs it and Restart/Replace
  asks once before any replacement. Unless skipped, Delete asks about interrupted targets even without Resume. Name them
  and explain the loss of any chance to resume them in Farhelm (R-PAD9D). Environment Delete and bulk Delete or Replace
  of any target with open terminal tabs or whose last known status is no longer reliable (R-CR7XB) always ask. So does
  replacing a session with an unsent draft or recovery text (R-WP6AH). Resume never asks. Suspend and Stop and suspend
  ask once for skips, activity or uncertainty. Unless skipped, warnings about working agents, live shells or open tabs
  on Stop targets go in the same question or trigger one on their own.
- R-MVW5B: The bulk question lists one row per target with status, name, full host and what the action will do,
  including Delete's conditional managed-checkout consequence and loss of the old session and output on Replace. Bulk
  Delete, Stop and Restart/Replace keep sidebar order and pin warnings above the scrolling list (whole-frame fallback
  per R-GN61V). Warn of permanent environment loss (Delete). Count separately the sessions that may still be running,
  those whose open tabs will close and, for Restart/Replace, those whose unsent draft or recoverable message will be
  lost (R-WP6AH). Warnings update or clear on reword. Environment lifecycle questions group by host, distinguishing what
  stops, what freezes and what is skipped.
- R-FMMJV: Environment rows in bulk Delete say which Delete they get and its consequences; a whole-resource Delete runs
  once per resource (details). For either Delete, the fixed warning names the affected kinds of environment, says
  checkouts skip Trash and explains when all files go with the sandbox or container. A reconnect requires a fresh answer
  to a question about just the selected sessions.
- R-X4PSX: Bulk Stop never suspends. It excludes session-owned billed environments and unresolved hosts at draw, press,
  confirmation and each dispatch. Skipped rows stay marked and explain why even with confirmations off. Rows name the
  agent and tabs ended and any container left running. Each target shown with no tabs carries a separate no-tabs
  precondition.
- R-G7ACS: Confirm only the identities and effects shown (accepted same-text failed-run re-arming gap in detail).
  Changes reword in place and never dispatch. A question can lose targets but never gain them, and closes when none
  remain. After a confirmed bulk question or a finished activity check, a window notice reports the sessions skipped
  because the list no longer showed them or could not be read (exceptions in detail).
- R-WDCMN: Cancel, Close and Escape dismiss the bulk question without clearing marks; after confirmation, focus returns
  to the marked count.
- R-849X5: Pending launches and actions on other sessions do not lock the bulk buttons; each action still refuses its
  own busy targets.

**Configuration import**

- R-D49ES: Configuration import always asks (Skip session confirmations never skips it), summarizes the inspected bundle
  (with SSH tunnel access or clearing) and any version mismatch or discarded Settings drafts, warns that it replaces
  active configuration, including folder trust, what agents on imported SSH hosts may do without asking and the commands
  run in new checkouts, warns that remote group memberships, pins and their order, mutes, read marks and recent remote
  folders are lost even for returning hosts, and authorizes only that exact bundle SHA-256 digest.

## Rules

### R-MSEN9: Consent covers only what the prompt said

This covers every destructive confirmation: Stop, Delete, Restart, Restart with, Replace and Replace with, a terminal
tab's Close, permanent deletion in the archived-checkout trash, whose answer applies only to the hosts and checkouts it
was asked about, and configuration import (which authorizes only the exact inspected bundle digest, R-D49ES). A tab
Close applies only to the tab its question named, or with the question skipped, to the tab on screen at the click
(R-453WA, R-M0DN7). It includes a prompt that rewords itself while it is open because the session changed underneath it:
the answer applies to the wording on screen at the click, never to a state the user was not shown. An accepted gap is
where the same directly integrated agent fails again with the same words on screen: one frame after the change, the
answer covers the newer failed run, for as long as the question or launcher stays open. This applies to open bulk Stop,
Delete, and Stop and suspend questions (R-G7ACS), and to an open Replace with launcher before submission (R-2PHC8). When
Skip session confirmations skips a prompt, the click authorizes only the state the screen showed, under the same guards
(R-9BG71). The exceptions are work on a Stop target when session confirmations are skipped (R-9BG71), temporary prompt
attachments removed with their session (R-A24HN), a terminal tab opened too late to be counted where others were shown
(R-7KJS4), leftover background jobs after the main program exited (R-A4QZ1), processes that ignored hangup after the
session read as ended (`CONTRACT/process-cleanup.md`, R-M5PQW), and verified unreachable leftover agent runs (earlier or
half-started runs, or a run whose runtime was lost, not held by the displayed session) stopped by Delete or Replace
(R-9BG71).

Agreeing to stop the old run never authorizes Codex (Farhelm) to resume an active or unknown goal. That requires the
separate, launch-specific answer in R-D5TWK.

A promise to keep checkout files covers the checkout. The session's prompt attachments are temporary copies (R-80P3Q),
so Delete and Replace need no separate warning or recovery offer for them. Undelivered recordings keep their separate
protection (R-3J7J9).

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_confirmation_acts_only_on_what_it_showed,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_batch_acts_only_on_the_marks_shown,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_delete_keeps_the_shown_guard_after_an_agent_restarts,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_refuses_a_tab_shown_on_its_own_until_it_is_on_screen,
review

### R-9BG71: The supervisor refuses more than was shown

On a Codex (Farhelm) resume the supervisor checks the thread, goal state and launch as well (R-D5TWK). Apply this check
even to an ended session, a bulk request or a Restart that needs no permission to stop work.

The supervisor refuses a Stop, Delete, Restart or Replace from the app, including their variants, if the session's agent
has changed since the click. This includes each Stop in Stop and suspend. For an agent's request see R-5PPQY.

For an agent Stop card, a displayed zero guards against open tabs, but the displayed status never binds approval to an
ended agent or a particular failed run (R-1K60C).

The request carries the precondition matching what was shown, and the supervisor refuses, at the moment it acts, when
the session has more alive than that:

- a Delete or Replace whose prompt said nothing was alive (or that asked nothing, because the session showed nothing
  alive) is refused if the agent or any terminal tab is running;
- a Delete or Replace whose prompt warned only about open terminal tabs is refused if the agent is running again;
- a Stop whose click showed no tabs is refused if any tab is open or the supervisor cannot tell whether one is
  (R-JGQCF);
- a Stop whose click showed an ended agent is refused, before stopping anything, if the agent is alive again or cannot
  be confirmed ended;
- a Restart without consent to stop a working agent is refused if the agent is working. A desktop Stop, including Stop
  and suspend, without that consent is also refused if the agent is working. Skip session confirmations permits stopping
  a working agent subject to the other guards.

Both actions count confirmed background work while Waiting as work (R-ZHVGQ). Check each Stop target separately,
including in a batch. With the switch off, a question about tabs or another session does not authorize stopping an agent
that started working after the click. Refuse before stopping anything in that session, without automatically asking
again (R-SBZ3E).

Restart still stops an idle agent, one only waiting for input or one whose status stays unknown without asking about
work. If Restart finds a directly integrated agent working after losing track of it, it refuses without consent
(R-2AHS7). For Restart, skipping a question only authorizes stopping work if the session showed work at the click.

A Delete or Replace that showed no open terminal tabs must refuse before teardown if any tab is open or the supervisor
cannot verify that none are open, even if the agent was shown as running. This includes Replace with and applies to
individual and bulk actions and when confirmations are skipped.

A warning that explicitly covers all tabs still covers them, including one whose terminal cannot be read (stopped
answering, or answered with a tag this build cannot read, R-JTD92): Delete or Replace (whether for an ended agent or a
matched failed run) ends the tab without asking again whenever the supervisor holds a verified process identity for it —
either the process it adopted before losing contact, or the verified process serving the socket named in the tab's
launch record (such as after a supervisor restart). Under such a warning, Delete or Replace still refuses over a tab
whose process cannot be verified, whose launch record is damaged or unreadable, whose socket serves another terminal's
host, or that is no longer shown while its process may still run, and over any unreadable recorded agent host. An
unconditional Delete follows R-JTD92. When the request may stop the agent, the session's own main terminal not answering
doesn't refuse it, as long as the supervisor still knows which process it connected to there. That process is ended, and
any other now serving the terminal is left alone (R-NNGTQ, R-FYA95).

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
refused socket directories, unreadable recorded hosts (except the session's own main terminal when the request may stop
the agent, and a tab the warning covered whose process is verified as above), and open terminal tabs the warning did not
cover still refuse before teardown.

On a single session's Delete in the app, except an environment session's (R-KZ5JW), the user can give broader consent
after a refusal. If Farhelm cannot verify what still runs, the user can confirm an unconditional Delete after a warning.
That includes a failed run the supervisor cannot identify. If Farhelm cannot read a saved launch record, the user can
confirm a force-delete after a warning that an untracked shell or host process may keep running. It skips only records
it cannot read or decode and still ends what the scopes, the marker sweep and every readable or held host identify.
Foreign session tags, refused socket directories, unreadable agent-host tags, hosts whose process is unknown, a broken
scope manager and surviving processes still refuse both.

A tab Close carries no such liveness precondition: its question says that closing kills the terminal's shell and every
process it started, so the answer covers whatever runs in that tab at the click. What it must match is the tab
(R-MSEN9).

Why: these races are reachable in ordinary use because the command line and agents act on sessions while a GUI is open.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_working_chat_requires_consent_before_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::unconfirmed_stop_rechecks_direct_background_work,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::unconfirmed_stop_rechecks_terminal_work,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::an_agent_only_confirmation_refuses_a_new_tab,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_failed_run_guard_spares_a_replacement_even_when_it_fails_the_same_way,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::marked_delete_sends_the_drawn_no_tabs_guard,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_guards_against_new_tabs_when_the_warning_names_only_the_agent,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_tabs_only_confirmation_refuses_a_running_agent_but_closes_tabs,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_guards_roots_and_ends_a_host_agent,
test:crates/farhelm/tests/e2e/host_terminals.rs::a_delete_showing_no_tabs_ends_a_hung_host_after_a_failed_reconnect,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_confirmed_delete_of_an_ended_session_ends_its_hung_tab,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_frozen_tab_at_restart_is_listed_and_deleted_only_when_covered,
test:crates/farhelm/tests/e2e/host_tabs.rs::close_and_confirmed_delete_end_a_tab_with_an_unreadable_tag,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_with_a_damaged_record_names_it_and_explains_how_to_delete,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::force_requires_unconditional_consent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_tab_and_a_frozen_tab_beside_damage_get_the_right_confirmation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_ends_verified_frozen_tabs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_refuses_unverified_hosts_before_sealing,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_whose_host_went_away_treats_a_hung_tab_as_an_ended_agents,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::stop_tab_consent_is_checked_for_host_tabs_and_for_an_ended_agent,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::ended_agent_stop_consent_refuses_a_restarted_host_agent,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restarting_a_working_session_without_consent_is_refused_and_kills_nothing,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::changed_session_consent_needs_a_new_frame,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_guard_sent_before_its_agent_ended_still_matches_that_run,
test:crates/gui/farhelm-gui/src/session_list/delete.rs::an_ended_direct_agents_error_row_takes_the_ended_agent_consents,
review

### R-T55JR: A destructive prompt says what it would stop

A tab Close's question names the terminal's shell and every process it started as a whole, not each program running in
the tab (R-9BG71). Explain the shared tmux server risk in existing help (R-XEDC6), without another question.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/stop.rs::the_consequence_names_the_agent_only_while_it_lives_and_counts_the_tabs,
review

### R-SBZ3E: What a refusal does

A Replace that is refused before it creates anything leaves only the old session (R-2PHC8). One that is refused when it
removes the old session has already created the new one, and reports both sessions. Restart settles stray earlier
launches before its final consent check (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-BB0YW),
so a late refusal leaves only what that settle did to earlier launches and leaves the current agent and tabs untouched.
The next desktop attempt applies the ordinary confirmation rules to the current state, including the limits on Skip
session confirmations (R-CR7XB). For an agent Stop, the zero-tab check applies to that request alone. Either Always
allow permission, once saved, survives a refusal. A new Stop covered by it can close tabs without asking (R-050NV,
R-M77NW, R-1K60C).

When a single session's Delete, other than an environment session's (R-KZ5JW), is refused because Farhelm cannot verify
what still runs or cannot read a launch record, the app asks once whether to delete it anyway (R-4QCZA), from the row or
header where Delete was pressed, unless the user has moved on. Bulk Delete and Replace never ask this.

When Restart finds a directly integrated agent working after losing track of it, the refusal reconnects the agent
without stopping it. If the session cannot move to the agent's launch it stays unknown. Restart checks again on the next
attempt (R-2AHS7).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_working_chat_requires_consent_before_restart,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_refused_row_delete_warns_once_and_sends_only_the_confirmed_override,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_header_and_shortcut_never_skip_a_delete_warning,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restarting_a_working_session_without_consent_is_refused_and_kills_nothing,
test:crates/farhelm-helm/src/sessions_tests.rs::replace_refuses_a_changed_failed_run_before_creating,
test:crates/farhelm-helm/src/sessions_tests.rs::a_delete_failure_after_a_successful_create_explains_cleanup_and_leaves_both_rows,
review

### R-7KJS4: Tabs opened too late to be counted

This holds whether the prompt named open tabs alone or together with stopping the agent.

Accepted gap: a tab opened after such a prompt was shown is closed without its own consent. Why: the user cannot type
into a tab while the question holds the keyboard.

The same gap is accepted after the answer, or after the click when nothing was asked. In a bulk Stop, Delete or Replace,
a session with an open tab can wait for its turn, and another tab that opens there meanwhile is closed too, although the
user may already be typing into it. Why: the user agreed to end this session and close its terminals, and one more
doesn't change that. A session that showed no tab at the click isn't covered (R-9BG71).

The same gap is accepted when the session list shows another open tab but hasn't yet shown a newly opened one. Stop,
Delete or Replace closes the new tab too, even though the question didn't count it. This also applies when Skip session
confirmations skips the Stop question (R-CR7XB). The app selects the opening tab immediately, but nothing typed there
reaches the shell before the tab is listed and ready, or while one of Farhelm's own questions is on screen. If the user
starts a Stop, Delete or Replace of this session in this window after pressing New terminal, nothing still waiting there
reaches it at all (R-8E0C9 says what counts as starting). One that an agent asked for isn't covered: it can run without
a card, and the window isn't told when it starts. If opening fails, the error keeps keyboard focus until the user
dismisses it or moves away. A late failure never takes focus back.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests/ending.rs::ending_the_session_discards_early_typing,
review

### R-A4QZ1: Leftover background jobs

This is the exception to R-MSEN9: when the main program has exited, consent for Stop, Delete or Replace also covers
those jobs, even if no question was asked. The help for these controls says that they can stop background jobs even
after the agent or shell exits. Farhelm does not track such jobs or ask an extra question about them. The operation
reaps the ones it can identify within the containment limits of the process-cleanup part.

enforced_by: test:crates/farhelm/tests/e2e/host_terminals.rs::stop_reaps_a_child_that_outlived_its_killed_host,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_from_hook_setup_waits_for_the_applied_template,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_restart_reaps_a_daemon_left_by_a_self_exited_agent,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::an_ended_sessions_delete_warns_about_background_jobs_before_the_click,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::stop_and_delete_cards_describe_the_target_program, review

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
the marked bar's question before any replacement and its exclusion of sessions whose agent may still be running
(R-HEN3Y), subject to the exceptions below. Each skipped action runs on the first click through the ordinary action
path, with consent from the state shown by that render. On Stop the switch also permits ending work that started after
the click (R-9BG71).

Exceptions: an environment session's Delete (R-KZ5JW); any session Delete (single or bulk) while a target has an open
terminal tab (R-PAD9D, the sessions-delete part); any session Delete (single or bulk) while a target's last known status
is no longer reliable (R-A2A3P) because the supervisor refused its agent's host for good (R-N0Z5E), cannot read a later
launch's host or the launch folder, found another agent's later launch or a conflict at the recorded launch (cases in
R-6EKEX), or found a later launch of the session's own directly integrated agent awaiting its first state (R-N0Z5E); a
Replace, single or bulk, of a session whose last status is unreliable for any of those reasons, or that would close an
open terminal tab or strand a retained draft or recovery text (R-WP6AH), including after the agent ended; the Mac's
`Cmd+W` right after a shown terminal tab went and revealed the main tab (R-X3S14); the close-tab shortcut (`Cmd+W` on
macOS, `Ctrl+Shift+W` on Linux) as the very next input after a shown shell tab disappeared on its own and revealed
another shell tab (R-453WA); the override warnings after a refused Delete (R-SBZ3E) and the questions of R-HXPNJ. Closes
after a close through this window's shortcut or close button, and clicks on a tab's close button, stay unasked. Count
unsent text and recovery text as defined in R-WP6AH. Attachments alone do not count (R-80P3Q). For single and bulk Stop
and suspend the switch skips only the Stop questions about a working agent, a live shell or open tabs (R-94YRK).

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_header_and_shortcut_never_skip_a_delete_warning,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::with_confirmations_skipped_replace_still_asks_about_an_unsent_draft,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_draft_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::skip_session_confirmations_runs_bulk_stop_and_delete_unasked,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::after_a_shell_exits_the_close_chord_asks_once_about_the_revealed_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::ignored_close_chords_keep_the_question_for_the_revealed_tab,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::with_confirmations_skipped_one_session_with_tabs_makes_a_bulk_delete_ask_about_all,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::skipped_confirmations_stop_and_replace_on_the_click_with_their_rows_guards,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::with_confirmations_skipped_replace_still_asks_about_open_tabs,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_lost_status_makes_replace_ask_but_not_restart,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_provisional_unknown_keeps_replace_unasked_with_confirmations_skipped,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_header_asks_before_replacing_a_session_whose_status_is_lost,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::the_card_asks_before_replacing_a_session_whose_status_is_lost,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_confirmations_delete_on_the_click_with_the_rows_guard,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_confirmations_still_ask_before_deleting_a_session_whose_status_is_lost,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::with_confirmations_skipped_one_lost_status_makes_a_bulk_delete_ask_about_all,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_on_a_restart_does_not_make_the_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_tab_beside_a_possibly_running_agent_makes_replace_ask,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_lost_status_keeps_the_header_delete_and_its_shortcut_asking_with_questions_skipped,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::skipped_confirmations_replace_from_the_card_at_once,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::with_confirmations_skipped_the_card_still_asks_about_an_open_tab,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_skipped_restart_question_goes_ahead_with_consent_for_the_working_agent,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::the_delete_shortcut_with_questions_skipped_deletes_the_open_session_at_once,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::skipped_questions_close_at_once_side_by_side_and_a_refusal_shows_on_its_tab,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::with_confirmations_skipped_each_request_carries_the_drawn_rows_consent,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::with_confirmations_skipped_a_press_that_would_close_tabs_still_asks,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::with_confirmations_skipped_a_restarted_sessions_tabs_do_not_ask,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::with_confirmations_skipped_cmd_w_asks_after_the_shown_tab_exits,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::after_the_shown_tab_exits_the_headers_delete_still_follows_the_switch,
review

### R-KZ5JW: Environment Delete always asks

Beyond R-T5Y4Q (a sandbox session's Delete confirmations are never skipped): this holds for every environment session
and for both Delete forms, including bulk Delete: neither the Delete that asks the environment's Farhelm and may remove
the environment with its last session, nor the whole-resource Delete, is skipped.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::the_header_and_the_shortcut_always_ask_an_environment_delete,
review

### R-HXPNJ: What the switch never skips

Always ask about an active or unknown goal before resuming Codex (Farhelm), including from the interrupted card
(R-D5TWK).

Keep YOLO, host, trash and configuration-import questions and the Restart with and Replace with launchers. The Hosts
switches govern setup and removal separately. Even when skipping tab questions, Suspend and Stop and suspend keep
host-wide activity checks (R-N0VYH) and mixed-selection warnings (R-BTHWQ).

enforced_by: review

### R-0CP42: Where the switch lives

Beyond R-CR7XB (what the switch skips): the switch is in Settings' Sessions section, off by default. Its help names
Stop, Delete, Replace, Restart and tab Close. It explains that skipping Stop questions about working agents, live shells
and tabs includes Stop and suspend but leaves the activity and mixed-selection warnings in place. It also lists the
other exclusions, including goal (R-D5TWK), YOLO, host, trash and configuration-import questions, deleting or replacing
a session with open terminal tabs or whose last known status is no longer reliable (R-PAD9D, R-CR7XB), replacing a
session with a retained draft or recovery text (R-WP6AH) even after exit, deleting a sandbox or container session
(R-KZ5JW), deleting a stuck session after Farhelm warns about it (R-SBZ3E), and the Mac's `Cmd+W` right after a shown
terminal tab went and revealed the main tab (R-X3S14). On macOS and Linux the help distinguishes pressing the close-tab
shortcut right after a shell exits on its own and reveals another shell tab from closing several tabs in a row through
Farhelm, which stays unasked (R-453WA).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::skip_session_confirmations_help_names_both_delete_warnings,
test:crates/gui/farhelm-gui/src/settings/tests.rs::skip_help_separates_stopping_work_from_suspending_it,
test:crates/gui/farhelm-gui/src/settings/tests.rs::each_switch_saves_its_own_preference_field_under_the_preferences_key,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_skip_confirmations_help_names_configuration_import,
review

### R-1PRZX: Confirmations come back only once saved

Turning the session-confirmation opt-out off restores confirmations as soon as the helm saves the choice, not before. A
refused save leaves confirmations skipped, says so beside the switch, and the switch goes back to the stored choice.
Closing Settings waits for that save, so a refusal keeps Settings open with that error. The error stays until that
switch's next save starts, or until a configuration import that may have replaced the choice (R-5YFKT).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_switch_save_keeps_a_waiting_close_open_on_its_page,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::a_successful_import_takes_earlier_choice_failures_away,
review

### R-BTHWQ: When bulk actions ask

With **Skip session confirmations** off, bulk Stop and Delete ask once if any target normally asks and Restart/Replace
asks once before any replacement. For Delete, interrupted targets count with or without Resume. Name them in the
question and explain the loss of any opportunity to resume them in Farhelm (R-PAD9D). Even with Skip on, any environment
Delete (R-KZ5JW) or any non-excluded bulk Delete target with an open terminal tab (R-PAD9D) forces a question. So does
Restart/Replace when it would replace a session with an open terminal tab or whose last known status is no longer
reliable, or strand a retained draft or recovery text (R-WP6AH) even after exit (R-4B1FS, R-CR7XB). A non-excluded bulk
Delete target whose last known status is no longer reliable (R-CR7XB) forces one too.

Resume immediately, explaining skips per row. For Suspend and Stop and suspend check eligible hosts in parallel
(R-0QQ0X). Ask once about skipped marks and active or uncertain hosts. With the switch off, a working agent, a live
shell or open tabs that Stop would end also warrant that question (R-94YRK). Otherwise proceed without asking. If the
user moved on, explain on the rows instead of asking or sending anything requiring consent (R-V4P1S).

enforced_by: test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::interrupted_targets_share_one_delete_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_tabless_bulk_stop_asks_once_and_keeps_the_idle_rows_guard,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::grouped_stop_asks_about_work_and_live_shells_without_tabs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_draft_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::mixed_resume_skips_without_asking,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_late_question_respects_moved_focus,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::skip_session_confirmations_runs_bulk_stop_and_delete_unasked,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::with_confirmations_skipped_one_session_with_tabs_makes_a_bulk_delete_ask_about_all,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_left_out_sessions_tabs_do_not_make_a_bulk_delete_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::with_confirmations_skipped_one_lost_status_makes_a_bulk_delete_ask_about_all,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::one_question_covers_a_press_that_would_close_tabs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_restarted_sessions_tabs_do_not_make_the_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_on_a_replace_makes_the_whole_press_ask,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_lost_status_on_a_restart_does_not_make_the_press_ask,
review

### R-MVW5B: The bulk question's rows

Bulk Delete, Stop and Restart/Replace keep each row's details in sidebar order even when the only warning concerns the
last row. Above the scrolling list, summarize the risks across the listed sessions. Count sessions that are or may still
be running separately from sessions with open terminal tabs. A session whose program ended can still lose tabs. For
Restart/Replace, count tabs only in sessions that will be replaced, since a Restart keeps its tabs. Also count sessions
whose unsent draft or recoverable message the replacement would lose (R-WP6AH). Include permanent loss for environment
Deletes (R-FMMJV). Reword the warnings with the rows (R-G7ACS), removing the band when no warning applies. In a very
short window the whole frame scrolls (R-GN61V).

Repeat single Delete's conditional managed-checkout warning. A Restart/Replace question says for each row whether it
restarts or is replaced, which open tabs a Replace closes, and whether an agent that may still be running is stopped.
Explain that each replacement starts fresh and loses the prior session and output.

For Suspend and Stop and suspend use one centered 620 px dialog. Per host list programs and tabs to stop, sessions
freezing until Resume (including known unmarked sessions on quiet hosts), activity or uncertainty and billing or memory
caveats. List skips separately with reasons and retained marks.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_delete_names_the_recipe_and_the_exact_sandbox,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_follows_the_containers_machine_name,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::bulk_restart_replace_counts_only_the_sessions_at_risk,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::bulk_replace_pins_a_late_tab_below_the_fold,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_delete_tracks_hidden_programs_and_tabs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::each_session_restarts_when_it_can_and_is_replaced_only_when_nothing_runs,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_pins_tab_loss_even_when_every_session_has_ended,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::one_question_includes_quiet_hosts_and_skips,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_delete_question_lists_each_target_and_cancel_keeps_the_marks,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::an_unconnected_environments_marked_sessions_share_one_whole_delete,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::a_bulk_restart_row_says_whether_it_stops_the_agent,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::one_question_covers_a_press_that_would_close_tabs,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::with_confirmations_skipped_each_request_carries_the_drawn_rows_consent

### R-FMMJV: Environment rows in bulk Delete

For any listed sandbox or container session, the fixed warning says that deleted checkouts skip Trash. Name only the
kinds of environment affected by each Delete. Deleting the last session in a connected sandbox or container removes it
and all its files. A whole-resource Delete removes it and all its files even if other sessions remain. Keep those cases
distinct in mixed batches and never mention snapshots for containers alone.

Rows of a sandbox or container the helm is connected to state both outcomes: the session and its checkout are deleted,
the checkout permanently and not to the trash unless another session uses it, and if it is the last session there, the
sandbox or container and all its files go too. While the helm cannot ask, name the whole-resource consequence and delete
only once per resource. If the sandbox or container reconnects while deciding, reword for per-session deletion and
require a fresh answer, even if the old answer arrives before redraw.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::reconnect_before_a_bulk_answer_replaces_the_shared_delete,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_delete_distinguishes_last_session_from_whole_resource_loss,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_connected_environments_marked_sessions_each_get_their_own_delete,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::an_unconnected_environments_marked_sessions_share_one_whole_delete

### R-X4PSX: Bulk Stop rows

Stop names the agent and terminal tabs it ends, with a separate no-tabs precondition for every target whose displayed
state showed no tabs. A container row says that the container keeps running.

Bulk Stop never suspends. Exclude billed session environments and unresolved ownership or provider from both question
and batch at draw, press, confirmation and dispatch. Keep skips marked and explain even with confirmations off. Point
billed rows to bulk **Stop and suspend**. Both surfaces follow R-RY01J for Stop visibility.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_stop_asks_about_tabs_and_freezes_each_rows_preconditions,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::marked_stop_sends_the_drawn_no_tabs_guard,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_stop_of_an_environment_session_says_what_keeps_running,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_host_change_narrows_the_bulk_stop_question

### R-G7ACS: A bulk answer authorizes only what it listed

Only authoritative disappearance removes a missing target. Filtered, partial or failed listings cannot. On Confirm drop
only hidden, unmarked or host-excluded targets (R-X4PSX, R-KS7NC), and Restart/Replace targets that would leave the
question (below). One window notice then says how many sessions an action was to cover were skipped and why: the list no
longer showed them, or it could not be read. It appears even when nothing is sent. It leaves out sessions that are gone,
that the user unmarked, or whose own row explains the skip. It also leaves out a hidden session whose host gets the
request anyway for another listed session, by a Suspend or by a Delete of its whole sandbox or container (R-FMMJV); if
that request fails, the hidden session's row says so too (R-87FAP). The same notice covers sessions the list stopped
showing during the activity check before a Suspend or Stop and suspend, but only when their host has no other session
left in the action. Otherwise only the sessions that are left report what happens to that host. When Hosts is open or
the listing failed as that check ends, the rows explain it instead (R-KS7NC). A session already hidden when the press is
handled was never part of the action and is not counted.

Recheck hosts at reword and dispatch. Never add targets, accept an old answer after a reword or dispatch on fact or
preference changes alone.

Reword in place on target changes. For environments retain fetched activity and reword on host, phase, launch refusal,
warning or skip changes. Freeze Stop guards at press and reword. Require a new answer even if the wording matches when
the tabs or failed run change, the agent ends or runs again, or another agent takes its place. Withhold a host losing a
Stop at Confirm. Close without sending when no host remains.

Accepted gap: an open bulk Stop, Delete, or Stop and suspend question follows a newer failed run of the same agent. If
it failed with the same error text, nothing visible changes, yet Confirm covers it once a reworded frame is on screen
(R-45WFZ). Why: open bulk questions reword in place the same way for every target change.

A Restart/Replace question (R-4B1FS) does not share this gap: a session whose listed failed run changes, whose agent
runs again or was replaced, or that can no longer be started leaves the question with a line on its row.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_reword_replaces_the_failed_run,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::only_a_refused_read_mark_rewords_the_suspend_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_question_narrows_and_closes_without_regaining_hosts,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_changed_target_rewords_the_question_which_never_gains_one,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::only_a_refused_read_mark_rewords_the_bulk_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_bulk_delete_question_outlives_the_tab_it_was_asked_about,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::bulk_stop_confirmation_rechecks_the_host_before_reword,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_batch_acts_only_on_the_marks_shown,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::the_question_follows_tabs_and_a_session_that_can_resume,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_session_unmarked_while_the_question_is_open_is_not_sent,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_replaced_session_whose_failed_run_changed_leaves_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_restarted_session_whose_failed_run_changed_leaves_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_session_whose_agent_runs_again_leaves_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::an_agent_back_before_its_terminal_leaves_the_question,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::an_answer_that_beats_the_reword_drops_a_changed_run,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::confirming_after_a_filter_hid_every_target_says_so,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::confirming_after_the_targets_group_collapsed_says_so,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::confirming_after_the_listing_failed_says_so,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_shared_delete_covers_a_hidden_session_and_tells_it_of_a_refusal,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_hidden_session_counts_when_the_shared_delete_cannot_go,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::each_action_that_skips_sessions_shows_its_own_notice,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::a_session_hidden_while_the_question_is_open_is_reported,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::filtering_a_stop_target_withholds_its_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_stop_target_filtered_out_during_the_check_withholds_its_host,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_host_that_loses_its_only_target_asks_nothing,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::the_only_session_leaving_during_the_check_is_reported,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_session_hidden_during_the_check_beside_a_suspended_one_is_not_counted,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_session_hidden_during_the_check_is_not_counted_after_cancel,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_hidden_session_hears_of_its_hosts_failed_suspend,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_hidden_session_counts_when_a_busy_sibling_holds_its_host_back,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::a_session_listed_as_skipped_is_not_counted_once_hidden,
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

The warning says in a fixed sentence, whatever the file holds, that the import also replaces folder trust, what agents
on imported SSH hosts may do without asking, and the commands run in new checkouts. It doesn't list which of these the
file turns on. This replacement warning (and any version-mismatch and unsaved-changes warnings) appears at the top of
the import question ahead of bundle counts and details so it stays wholly visible without scrolling at Farhelm's minimum
window size before the user confirms.

Warn that remote sessions lose their group memberships, pins and pin order, mutes and read marks even if the file lists
the same hosts (R-JM5AR). Groups left empty disappear (R-C17C9). The list of recent remote folders is cleared. The
sessions and files stay on their hosts, and local sessions keep their organization.

If the import installs outbound tunnels on ordinary SSH hosts (never one with this machine's identity, R-YQD2C), the
question counts the tunnels and hosts and explains that those hosts can reach those local services once connected.
Otherwise it warns that importing clears any outbound tunnels on this Farhelm's ordinary SSH hosts.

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
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_import_question_names_trust_permissions_and_commands,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::export_and_import_explain_what_remote_sessions_lose,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_version_mismatch_imports_only_when_the_request_accepts_it, review
