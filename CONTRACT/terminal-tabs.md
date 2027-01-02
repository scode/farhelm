+++
kind = "area"
scope = "Shell tabs: working directory by plain path, survival and startup services, unconfirmed close retries, tab strip layout and fades, selection after close, tab chords"
+++

# Terminal tabs

A session's terminal tabs: the agent terminal and the plain shells beside it, where a shell tab opens, what it survives
and what dies with it, closing one, the tab strip and its overflow controls, which tab is shown after a close, and the
chords that move between, open and close tabs. What every terminal does (fidelity, scrollback, viewers) is the
terminal-core part; process cleanup in general is the process-cleanup part.

## Summary

**Tabs and their shells**

- R-K1MAG: The agent terminal shows the agent's real TUI, live; a directly integrated agent's main tab shows its
  direct-agent surface instead (R-GB343).
- R-DR3QM: The session view supports additional terminal tabs: plain shells spawned in the session's working directory.
- R-J2AWW: A tab opens by the session's working-directory path with normal resolution, symlinks included; landing in a
  different directory is accepted, and a missing or unusable path fails clearly.
- R-X21J5: Beyond R-J2AWW, no directory-identity tracking or symlink-change refusal is added for opening a tab.
- R-W8CDF: Tabs survive client disconnects and supervisor restarts like the agent terminal, but not a host reboot;
  nothing recreates them automatically.
- R-PEVNX: Each shell tab keeps its name, Terminal N, across supervisor restarts and other tabs' closes. A new tab takes
  the number after the highest in use, starting again at 1 when none remain. Tabs with unreadable numbers and later
  duplicates get unique fallback names that can change. A rename withdraws the close question (R-MSEN9).
- R-1TMAS: A tab can be closed individually, which ends its shell and cleans up what it started within the limits of
  R-SQN98, including detached jobs within reach. The same cleanup applies when the shell exits. Close is the only
  per-tab operation in v1.
- R-1S92G: A tab's containment starts before its shell's startup files run, so services they are first to start belong
  to the tab and die with it, unlike the agent launch (residuals in detail).
- R-YSYHS: A session's terminal never sets `TMUX`, so a `TMUX`-guarded tmux autostart runs during the agent's launch;
  one that execs tmux keeps the agent from starting.
- R-X6VMT: A tab whose process exits on its own is reaped silently: it disappears as if closed, its scrollback is
  discarded, and no notice or exit code shows. New terminal help explains in advance that exiting the shell can end even
  detached jobs (R-1TMAS).
- R-Y7VXX: A shell that dies before the tab's open completes refuses the open loudly, with the shell's last words as the
  error.
- R-Z6GFB: If New terminal is still waiting at the 20-second host reply bound, the session shows a neutral waiting line
  with the lifetime R-FYHV7 gives it. The opening tab discards what was typed for the new shell, says so, and takes no
  more typing. It keeps the keyboard until the user dismisses it or moves away, without claiming that the open failed.
  If it isn't shown, a notice reports the discarded typing (R-8E0C9). A tab that opens late is listed without switching
  to it or taking focus. A late failure or unconfirmed outcome appears in the Notifications bell.

**Closing a tab that cannot confirm its cleanup**

- R-W9PAV: A failed close names the tab as the user sees it and says in plain language what went wrong and, when known,
  whether Farhelm keeps trying, the user should close the tab again or something else is needed. A window notice carries
  the refusal if the tab or session has left view (exceptions in detail). An unconfirmed end or cleanup keeps the tab
  (hidden once its host is confirmed ended, R-YDVED) and retries automatically, backing off to about a minute apart.
  Only the user retries a failed first cleanup while the shell still runs. At the 20-second reply bound show a neutral
  line under the strip and no window notice. The user can dismiss a refusal or waiting line under the strip. Report late
  problems in Notifications even after a reset, except when the tab, session or host was already gone.
- R-BV9CM: A tab close's retry lives only while the supervisor runs. After a supervisor restart, what remains is left to
  a new Close or Stop while the tab is still listed, and otherwise to the session's Delete (accepted).
- R-SQN98: Beyond R-MP3CE and R-YQ043, tab close follows the cleanup policy: systemd scopes on Linux; for tabs without a
  scope, and for programs that ignore SIGHUP, cheap sanity checks only.

**The tab strip**

- R-Z8SP5: A shell tab's close button sits at its left in the mark slot and shows on hover (except while disarmed after
  opening by pointer click on New terminal), focus, an open confirmation or a close in flight, without moving anything.
  A double-click on it closes at most the tab it began on. A press on it while its question hangs from it does nothing,
  and a session's tabs have at most one close question open.
- R-YQNFR: The main terminal's tab has no mark or close button and stays at the strip's left end however far the shell
  tabs scroll, except in R-E6XQE's narrow strip.
- R-VH1YW: New terminal sits after the rightmost tab while the tabs fit and stays at the strip's right end while shell
  tabs scroll, except in R-E6XQE's narrow strip.
- R-E6XQE: A strip too narrow for the main tab, New terminal and a control's width of shell tabs scrolls the main tab
  and New terminal with the shell tabs.
- R-VTMCW: However a tab becomes shown, the strip scrolls it into view once; later manual scrolling is kept unless a
  width change alters which tabs stay put (the close chord also reveals the shown tab's close button, R-453WA).
- R-K22R4: While shell tabs overflow, the strip fades scrolled-out edges and shows back and forward buttons and an
  all-tabs button counting the shell tabs.
- R-HGHZ2: The all-tabs list shows every tab (main first, the shown one ticked); a row shows its tab, and a shell row's
  close closes the list, then the tab, asking as usual.
- R-HGPC9: A tight strip drops the scroll buttons first, then the all-tabs button, leaving only the fades; the narrow
  strip shows only the fades.
- R-8WE9J: The overflow controls show only while the tabs overflow and go as soon as the tabs fit without them.

**After a close**

- R-F9MX6: Closing the active shell tab, including when its shell exits or another client closes it, shows the nearest
  surviving tab to its left (else the main terminal), except that a new tab that goes while typing waits for it leaves
  the opening tab selected (detail); closing a background tab leaves the active one, except that closing a new tab also
  ends the opening tab that stands for it (detail).
- R-GWJA3: The fallback terminal takes focus only if the closed terminal held it; an open question or dialog keeps its
  focus.

**Tab chords**

- R-KGT1P: `Cmd+Shift+[`/`]` (macOS) and `Ctrl+Shift+[`/`]` (Linux) choose the previous and next terminal tab, wrapping
  and skipping tabs whose close was confirmed and shell tabs without an attached terminal.
- R-T9ZRX: The tab chords use the physical US bracket positions with no extra modifiers, repeat while held, work
  anywhere in the main window, and focus and reveal the chosen tab.
- R-DKAHM: The tab chords do nothing with only the main terminal, no usable terminal, a card covering every tab (the
  recovery card beside shell tabs does not, R-S4T8H), a dialog or menu holding the keyboard, or marked IME text in the
  focused terminal, opening tab, prompt editor or form field.
- R-R870F: The tab chords are consumed before they can reach a terminal program or text field.
- R-C1C20: `Cmd+T` (macOS) / `Ctrl+Shift+T` (Linux) opens a new shell tab as New terminal does, from anywhere in the
  main window. New terminal's tooltip names the chord, or says why no tab can be opened while the recovery card
  (R-S4T8H), a pending request, a question drawn in place or an environment change refuses one.
- R-453WA: `Cmd+W` (macOS) / `Ctrl+Shift+W` (Linux) closes the shown shell tab as its close button does, asking under
  that button (scrolled into view if needed) unless session confirmations are skipped. Even then it asks once if it is
  the very next input after a shown shell tab disappeared on its own and revealed this one (R-CR7XB). A shortcut ignored
  before the new tab appears preserves the question.
- R-XEHXG: Beyond R-X3S14, with the main terminal shown `Ctrl+Shift+W` does nothing, and with a shell tab's close in
  flight `Cmd+W` does nothing.
- R-M0DN7: The new-tab and close chords act once per press, never reach a terminal program, and do nothing in listed
  states, the close chord also when the tab it would close is not yet on screen or is gone (list and the Mac's `Cmd+W`
  exception in detail).

## Rules

### R-K1MAG: The agent terminal is live

Voice dictation targets only this main tab. A plain shell tab refuses it (R-6VHWT).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_grid_client_attaches_a_host_agent_and_types_into_it,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_direct_agents_main_surface_is_its_transcript_and_its_tabs_stay_terminals,
review

### R-DR3QM: Shell tabs

Tabs are for poking at the workspace next to the agent. A tab added to a session gives a usable shell in the agent's
working directory.

enforced_by: test:crates/farhelm/tests/e2e/terminal_tabs.rs::a_tab_runs_a_shell_in_the_sessions_working_directory,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_opens_a_tab_and_shows_it

### R-J2AWW: A tab opens by path

This is deliberately a simple path contract: normal filesystem resolution applies, including any changed symlink
targets. Farhelm need not preserve or compare the original directory's inode or resolved destination when opening a tab.
Following the path to a different directory is an accepted outcome, not a correctness or security finding requiring
additional identity machinery. This concerns terminal tabs; the agent-restart identity check is separate.

enforced_by: test:crates/farhelm/tests/e2e/terminal_tabs.rs::a_tab_runs_a_shell_in_the_sessions_working_directory,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::opening_a_tab_after_the_working_directory_vanished_names_it,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::a_tab_refuses_a_directory_it_cannot_enter, review

### R-X21J5: No identity machinery for a tab's directory

For opening a terminal tab, the session's working directory is a path, not a tracked inode or a preserved symlink
destination.

enforced_by: review

### R-W8CDF: What tabs survive

Tabs are not durable metadata: after a host reboot they are gone and the user re-adds them.

If the host's launch folder cannot be read when the supervisor starts, a session's earlier tabs keep running but are not
listed until it can be read again. They then come back without another supervisor restart (R-06A3M).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_moves_only_the_unknown_terminal,
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::a_supervisor_restart_leaves_a_tabs_shell_and_scrollback_untouched,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_restarted_supervisor_keeps_a_host_tab_attachable_with_its_screen,
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::a_stalled_tab_takes_the_stall_detach_alone_and_reattaches, review

### R-PEVNX: Shell tab numbers

Numbers in use include those of hidden tabs whose cleanup is still being retried. A tab opened by an older build has no
stored number. After a supervisor restart, a tab's number is unknown until the supervisor can read it. A tab without a
readable number takes its place in the list as its number, counting from 1 and skipping numbers other tabs show. Its
name can therefore change.

A tab opened while another's number is unknown can get the same number. The older tab then keeps it and the newer one
shows another number until the older one goes (accepted). A number is free again once its tab is gone, so a new tab can
take it while an earlier notice still names it (accepted).

enforced_by: test:crates/farhelm-proto/src/lib.rs::tab_numbers_reserve_stored_numbers_before_filling_gaps,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_learns_a_tab_placeholders_tag_and_keeps_known_metadata_on_failure,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_restarted_supervisor_keeps_a_host_tab_attachable_with_its_screen,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_question_goes_when_its_tab_is_renamed, review

### R-1TMAS: Closing a tab

Close ends a frozen shell tab directly when Farhelm can verify which terminal host process belongs to it, even if the
supervisor restarted and has to identify the process from the tab's launch record. Close refuses if it cannot verify the
process or confirm the cleanup (R-A2RY0, R-W9PAV).

Detaching a job does not necessarily put it beyond the tab's cleanup. The limits in R-SQN98 apply whether the user
closes the tab or its shell exits on its own.

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::closing_a_frozen_tab_spares_the_agent_and_its_sibling,
test:crates/farhelm/tests/e2e/host_tabs.rs::close_and_confirmed_delete_end_a_tab_with_an_unreadable_tag,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_with_a_damaged_record_names_it_and_explains_how_to_delete,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::closing_a_tab_kills_its_shell_and_daemonized_child_and_nothing_else,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::closing_a_tab_kills_an_environment_scrubbed_double_fork_through_its_scope,
test:crates/farhelm/tests/e2e/host_tabs.rs::close_stop_and_delete_kill_a_hangup_immune_unmarked_job_of_a_tab, review

### R-1S92G: Startup services belong to the tab

A tab's processes include whatever its shell's startup files start. A shared service (an `ssh-agent`, an editor daemon,
a detached personal tmux server) that a tab's startup files are the first to start belongs to that tab and dies when the
tab is closed, reaped, or ended by Stop or Delete. The tab's session and tab markers are in its terminal's environment
before its login shell starts, and its scope wraps that shell.

This is deliberately unlike the agent launch, which leaves detached services started by shell initialization before the
agent outside its cleanup guarantee (R-CWRRM), though cleanup may still reach one that stays in the agent's process
tree. The agent's launch has normally already run the same startup files, so a tab usually finds such a service running
and only reuses it; a shared service dies with a tab only when the tab's startup files are the first to start it.

Residuals: tab-started processes have the same residuals as the agent's processes: in a scope, R-YQ043 and R-WYGMZ; for
an unscoped tab, R-VWAAM and R-EWWP0, so a detached tab-started process whose environment is unreadable escapes the
sweep.

Why: the tab shell is itself what closing the tab promises to kill, and a tab has nothing that could run after its
shell's initialization to apply containment later.

enforced_by:
test:crates/farhelm/tests/e2e/host_tabs.rs::close_stop_and_delete_kill_a_hangup_immune_unmarked_job_of_a_tab,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_open_failed_before_adoption_sweeps_its_shells_jobs,
test:crates/farhelm-supervisor/src/launch.rs::a_tab_scope_prefix_wraps_the_shell_itself, review

### R-YSYHS: No `TMUX`, so tmux autostarts run

A session's terminal is not tmux and does not pretend to be: no `TMUX` is set at any point (R-SQK2W). So a tmux
autostart guarded by `TMUX` being unset runs during the agent's launch as it would in any terminal outside tmux. One
that execs tmux replaces the launch, so the agent does not start and the session's terminal shows the user's tmux
instead.

Accepted gap: keeping a login shell's startup files from exec'ing tmux is the user's to arrange; Farhelm does not
prevent it.

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::the_login_shell_starts_in_farhelms_terminal_with_no_tmux,
test:crates/farhelm/tests/e2e/host_processes.rs::a_supervisor_runs_no_tmux_even_when_handed_one, review

### R-X6VMT: A tab whose shell exits is reaped silently

This is deliberately not the agent terminal's contract: an exited agent stays viewable with its scrollback (R-7BF1B).

Why: a tab's shell exiting is the user being done with the tab.

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::an_exited_host_tab_is_reaped_on_its_hosts_exit,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_whose_host_is_killed_is_reaped,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reaped_tab_goes_silently_and_its_predecessor_takes_focus,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_names_its_shortcut, review

### R-Y7VXX: A shell that dies at open

enforced_by:
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_shell_dead_at_open_is_refused_with_its_last_words_and_leaves_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_sends_once_and_a_refusal_says_why

### R-Z6GFB: A slow New terminal

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_that_opens_late_leaves_focus_and_selection_alone,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_open_after_disconnect_lists_the_tab_and_advances_its_number,
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::late_delete_and_replace_notices_say_how_they_ended_and_name_the_session

### R-W9PAV: An unconfirmed tab close retries

This covers a close that cannot confirm that the tab's terminal host ended, that what outlived the host's hangup was
reaped, or, for a tab whose shell had exited, that its processes were reaped. The close reports what it could not
confirm, never that a sweep succeeded when it did not.

When a tab cannot be read, the advice depends on why. If contact may return, wait a moment and close the tab again while
Farhelm keeps trying to reconnect. If the tag, protocol or saved screen needs a newer Farhelm, use that version. If the
saved record cannot be read, name it, say Farhelm cannot tell which host belongs to the tab and give the recovery advice
in R-M9NRD. Otherwise, for a host that doesn't answer or whose tag can't be read, if its process is known, say deleting
the session may end the tab even if the agent has ended. Warn that Delete also ends a running agent or the main shell of
a Bash or Zsh session. If none of that would help, say at most that closing cannot end the terminal.

When the host is disconnected (R-85V5V), loses its connection or does not answer in time, the helm gives that reason and
makes no promise about retrying. At the reply bound it says Farhelm is still waiting for the close. An older host's own
words may still include the internal tab ID (accepted).

Within the 20-second host reply bound, if the tab leaves the strip, the user leaves the session or the window resets
before the refusal arrives or shortly after, the report is a window notice that stays until dismissed and names the
session when its title is known. A refusal within the bound that a reset kept from reaching the window is covered by the
connection-lost notice alone (R-2N7QS). A close refused because the tab was already gone, or because Farhelm no longer
knows its session or host, gets no window notice. The strip shows that refusal only while it still lists the tab.

A close still waiting at the bound shows a neutral line under the strip and no window notice. The line goes when the tab
does, when the close's late notice arrives, on the tab's next close, when dismissed or on a window reset. Dismissing a
refusal drops its pending window notice. Dismissing a waiting line leaves the close and its late report in the bell
unchanged. A failure or unconfirmed outcome past the bound appears in the Notifications bell even if the window reset
first (R-W9SPS). A close refused past the bound because the tab, session or host was already gone adds nothing there.

For unconfirmed cleanup Farhelm keeps the tab and tries again on its own after a second or two, then less and less
often, at most about a minute apart. While the tab still shows, closing it by hand tries again too; a tab whose host the
close confirmed ended is hidden at once (R-YDVED), and only the automatic retry, Stop (R-R9KTJ) or Delete finish it.
This is R-A2RY0 applied to tab close.

A user's close (the close button or chord, confirmed or with the question skipped) whose first step, stopping what the
still-running shell started, fails is the exception. The failure shows under the tab strip, in that window notice, or in
the Notifications bell once past the bound, and the tab stays. Only the user retries by closing it again. If the shell
later exits, the ordinary cleanup of an exited tab (R-X6VMT) closes it.

Why: an automatic retry would end a shell that is still running without a click, perhaps after the user went back to
typing in it.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::dismissing_a_tab_wait_keeps_its_late_report,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::dismissed_close_leaves_only_the_other_tabs_notice,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_dismiss_press_rejects_a_replacement_refusal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_dismiss_waits_for_a_live_strip_and_yields_focus,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_failed_tab_end_is_retried_by_the_reap_after_its_backoff,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_live_tabs_failed_first_close_is_not_taken_over_by_the_reap,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_close_whose_end_and_last_sweep_fail_reports_both,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_close_whose_last_sweep_fails_keeps_the_tab_for_the_reap,
test:crates/farhelm/tests/e2e/host_tabs.rs::an_exited_tabs_failed_first_sweep_backs_off,
test:crates/farhelm-supervisor/src/service/core/host_tabs.rs::a_failed_ends_retry_backs_off_to_a_minute,
test:crates/farhelm-supervisor/src/service/core/host_tabs.rs::a_refused_close_advises_only_a_delete_that_would_end_the_tab,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_signal_ended_tab_whose_last_sweep_fails_is_hidden_and_does_not_hold_stop,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_close_leaves_one_notice_in_either_order,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refusal_names_the_tab_as_drawn_before_the_rename,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_refused_because_the_tab_was_gone_posts_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refusal_is_forgotten_once_its_tab_goes_for_another_reason,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_close_follows_the_user_to_another_session_once,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_close_is_reported_when_its_session_loses_its_terminals,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_close_of_a_session_held_out_of_view_is_a_notice,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_closes_notice_outlives_a_reset,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::timed_out_closes_and_a_session_action_settle_independently,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_close_cut_off_by_reset_reports_only_in_the_bell,
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/farhelm-helm/src/sessions_tests.rs::timely_session_problems_stay_in_the_reply,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_close_of_an_absent_tab_adds_no_notice,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::late_delete_and_replace_notices_say_how_they_ended_and_name_the_session,
review

### R-BV9CM: The retry does not outlive the supervisor

Farhelm deliberately adds no durable record that would carry a tab close's retry across a supervisor restart.

Why: beyond systemd scopes, cleanup applies cheap sanity checks only and adds no significant complexity (R-MP3CE).

enforced_by: review

### R-SQN98: Tab close follows the cleanup policy

On Linux, Farhelm relies on systemd scopes to end a session's and a tab's processes; without a scope (macOS, and tabs an
earlier release opened without one), and for programs that ignore SIGHUP when their terminal host is killed, Farhelm
applies cheap sanity checks only and adds no significant complexity.

enforced_by:
test:crates/farhelm/tests/e2e/terminal_tabs.rs::closing_a_tab_kills_an_environment_scrubbed_double_fork_through_its_scope,
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::deleting_a_session_detaches_every_channel_and_reaps_scrubbed_tab_daemons,
test:crates/farhelm-supervisor/src/service/core.rs::tab_reap_follows_the_tabs_own_scope_marker, review

### R-Z8SP5: A shell tab's close button

The slot otherwise shows a terminal mark, so no close button sits beside New terminal. Nothing in the strip moves when
the button shows. Tab reaches it right after its tab even while it is not shown. When a pointer click on New terminal
opens a shell tab, that tab's close button stays hidden and ignores pointer hover and clicks until the pointer leaves
that tab once; keyboard focus, Tab order, and the close chord still work immediately. If that open is refused with a 500
or 504, the shell may still have opened, so until the view closes a newly listed tab that no reply has named starts the
same way; a keyboard open's own reply arms its tab. When a tab closes, the next one's close button can move under the
pointer. With session confirmations skipped, the second and later clicks of a double-click therefore close nothing.
Separate clicks close tab after tab. With confirmations on, the question has its own guard (R-45WFZ).

A second press on the button while its question hangs from it leaves the question open, with the keyboard still in it.
It does not close the question as a menu's own button would, since a double-click would then seem to do nothing. The
same tab's close button in the all-tabs list (R-HGHZ2) likewise leaves a question asked from that list open. Another
tab's close button, in the strip or the list, replaces the open question with its own.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_agent_terminals_tab_has_no_close_control,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tabs_close_shows_while_the_pointer_is_over_its_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::keyboard_focus_on_a_tab_or_its_close_shows_the_close,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::an_open_close_question_keeps_its_close_shown,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_closing_tabs_close_stays_shown_until_the_helm_answers,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::showing_a_close_moves_nothing_in_the_strip,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_second_press_at_new_terminals_old_spot_cannot_close_the_new_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_second_press_at_new_terminals_old_spot_cannot_skip_consent,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_opened_away_from_the_pointer_arms_on_first_hover,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::opening_with_enter_keeps_the_new_tabs_hover_close_live,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::another_open_does_not_arm_a_tab_still_waiting_for_its_row,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::leaving_a_new_tab_directly_arms_its_close,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_late_tab_after_a_timeout_keeps_its_close_disarmed,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_late_tab_after_a_lost_host_reply_keeps_its_close_disarmed,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_keyboard_reply_after_a_timeout_arms_only_its_own_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::covering_a_new_tab_with_a_dialog_does_not_arm_its_close,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_new_tabs_disarmed_close_still_takes_tab_and_enter,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_works_before_the_pointer_leaves_a_new_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_double_click_on_a_close_button_closes_one_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_second_press_on_a_tabs_close_leaves_its_one_question_open,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_all_tabs_list_leaves_one_close_question_open,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_reaches_each_tab_then_its_close_then_new_terminal, review

### R-YQNFR: The main tab stays at the left

So the main terminal is always one press away.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_agent_terminals_tab_has_no_close_control,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_main_tab_stays_pinned_while_the_shell_tabs_scroll,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::many_tabs_keep_new_terminal_in_view_at_the_strips_end,
review

### R-VH1YW: New terminal follows the last tab until the tabs overflow

While tabs fit, New terminal follows the last tab so it stays beside the tabs rather than stranded across empty strip
space; once shell tabs overflow, only the shell tabs scroll between the main tab and New terminal, keeping New terminal
in view at the strip's right end. To prevent a second pointer press at the same spot from closing the tab just opened, a
tab opened by clicking New terminal starts with its hover-close button disarmed until the pointer leaves that tab
(R-Z8SP5).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::overflow_controls_show_only_while_the_shell_tabs_overflow,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::widening_the_strip_returns_new_terminal_to_the_last_tab,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_wide_pane_keeps_the_ordinary_actions_beside_a_pill,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::many_tabs_keep_new_terminal_in_view_at_the_strips_end

### R-E6XQE: The narrow strip

An example is a 650px pane beside a tunnel pill. The main tab goes before the first shell tab and New terminal after the
last, scrolling with them, so that every tab stays reachable.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_strip_pins_its_ends_only_with_room_for_a_control_of_shell_tabs,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_narrowed_strip_keeps_its_tabs_reachable_at_650_pixels,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_tab_restored_beside_a_pill_at_650_pixels_is_scrolled_into_view

### R-VTMCW: Revealing the shown tab

A tab becomes the shown one by a press, a shortcut, New terminal, the fallback after a close, the remembered tab
restored, or a choice in the all-tabs list. When the strip's width changes which of its tabs stay put (a tunnel pill
appearing beside it, say), it scrolls the shown tab into view again.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_shortcut_reveals_the_chosen_button,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_new_terminal_opens_is_scrolled_into_view,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_fallback_is_scrolled_into_view_and_the_wheel_is_not_pulled_back,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_restored_tab_is_scrolled_into_view,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_tab_restored_beside_a_pill_at_650_pixels_is_scrolled_into_view,
review

### R-K22R4: Overflow controls

The controls sit between the shell tabs and New terminal. The back and forward buttons scroll the shell tabs by most of
their visible width and are each disabled at its end; a press that brings one to its end while it has keyboard focus
moves focus to the other. The all-tabs button's name and tooltip give the number of shell tabs.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::overflow_controls_show_only_while_the_shell_tabs_overflow,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_scroll_buttons_step_the_tabs_and_stop_at_each_end,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_scroll_button_reaching_its_end_hands_focus_to_the_other,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::an_edge_fade_leaves_out_only_the_control_focus_is_on, review

### R-HGHZ2: The all-tabs list

A shell row's close asks under the all-tabs button, or in the middle of the window if that button is gone, unless
session confirmations are skipped.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_all_tabs_list_lists_every_tab_and_shows_the_one_chosen,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_from_the_all_tabs_list_asks_under_the_all_tabs_button,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_from_the_all_tabs_list_skips_the_question_when_confirmations_are_skipped,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_question_without_its_anchor_opens_in_the_middle_of_the_window

### R-HGPC9: Width tiers of the overflow controls

A strip too tight for all three (back, forward, all-tabs) drops the scroll buttons and keeps the all-tabs button; one
too tight for that beside a control's width of shell tabs shows only the fades, as does the narrow strip of R-E6XQE.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tight_strip_drops_the_scroll_buttons_before_the_all_tabs_button,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::overflow_controls_settle_beside_a_pill_at_every_width,
review

### R-8WE9J: Overflow controls come and go with overflow

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::overflow_controls_show_only_while_the_shell_tabs_overflow,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::overflow_controls_settle_beside_a_pill_at_every_width,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_strip_widening_into_room_for_the_controls_shows_them_unprompted

### R-F9MX6: Which tab a close shows

This holds whether the user closed the active tab, its shell exited, or another client closed it. The nearest tab is in
opening order.

If a new tab goes while typing is waiting for it, and the user didn't close it, the opening tab, if shown, stays and
says the typing was discarded (R-8E0C9). If the user closes the new tab in this window, the opening tab ends as soon as
the close starts, also when it already says the typing was discarded. The nearest tab to the left is then shown as after
any close of the active tab.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_the_second_tab_remembers_its_predecessor_after_remount,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_a_tab_asks_first_then_sends_one_delete,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reaped_tab_goes_silently_and_its_predecessor_takes_focus,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::concurrent_closes_skip_an_acknowledged_predecessor,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_a_waiting_or_discarded_tab_cancels_its_input

### R-GWJA3: Focus after a close

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reaped_tab_goes_silently_and_its_predecessor_takes_focus,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reaped_tab_leaves_focus_on_an_open_header_question,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reaped_tab_leaves_focus_in_an_open_rename_field

### R-KGT1P: Previous and next tab

They wrap between the main tab, also while the recovery card stands there (R-S4T8H), and the last attached shell tab.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_shortcuts_wrap_skip_a_confirmed_close_and_focus_the_destination,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tabs_past_the_bound_are_listed_but_not_attached,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shell_tab_works_beside_the_recovery_card,
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_row_answers_its_own_chord_on_both_platforms

### R-T9ZRX: How the tab chords are matched and act

They bring the chosen tab's button into view.

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_row_answers_its_own_chord_on_both_platforms,
test:crates/gui/farhelm-gui/src/actions_tests.rs::a_held_number_key_acts_once_and_held_terminal_chords_repeat,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_shortcut_reveals_the_chosen_button,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_shortcuts_wrap_skip_a_confirmed_close_and_focus_the_destination,
review

### R-DKAHM: When the tab chords do nothing

The IME case is marked text in the focused terminal or opening tab (R-8E0C9), or in a focused text field of a direct
agent's surface: its prompt editor or the text field of its open form (R-YC4WY).

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::shortcuts_ignore_a_composing_form,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_shortcuts_do_nothing_with_only_the_main_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shell_tab_works_beside_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::an_inert_set_makes_every_terminal_and_the_strip_inert,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_shortcuts_leave_dialog_focus_and_terminal_composition_alone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::leaving_or_hiding_a_composing_direct_agent_editor_commits_the_text_and_blocks_no_shortcut,
test:crates/gui/farhelm-gui/src/terminal/set/tests/keys.rs::marked_text_follows_the_opening_tab_into_its_terminal,
review

### R-R870F: The tab chords are consumed

enforced_by:
test:crates/gui/farhelm-gui/src/actions_tests.rs::every_physical_shortcut_runs_from_a_focused_terminal_and_never_reaches_it,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_shortcuts_do_nothing_with_only_the_main_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::tab_shortcuts_leave_dialog_focus_and_terminal_composition_alone,
review

### R-C1C20: The new-tab chord

It works with the terminal focused too. New terminal's tooltip gives the reason instead of naming the chord while the
recovery card applies (R-S4T8H), and while a request on the session, a lifecycle question drawn in place or a change to
its environment refuses a new tab (R-DEXZZ). A question hanging from the session's row or header also refuses one, but a
press elsewhere closes it, and the tooltip doesn't change.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_is_refused_beside_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_is_refused_while_a_lifecycle_question_is_open,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_is_refused_while_a_lifecycle_request_is_pending,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_explains_an_inline_replace_question,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_explains_a_suspending_environment,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_new_terminal_tab_chord_opens_a_tab_from_a_focused_terminal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_names_its_shortcut, review

### R-453WA: The close chord

The tab's close button is scrolled into view if needed before the question opens under it. The question, or a skipped
one, authorizes closing only the tab on screen (R-MSEN9, R-M0DN7).

A shell tab disappears on its own when it goes other than by a close from this window's shortcut or close button. Its
shell can exit, Stop can end it or another window can close it. The very next close shortcut might have been meant for
the tab that went. Any other key press or click ends this guard. A press ignored because the revealed tab was not on
screen yet (R-M0DN7) does not.

Closing through this window's shortcut or close button does not cause the question, even if Farhelm refused the close or
timed out a few seconds before the tab went. If the tab goes later, the question is asked (accepted). Clicking the
revealed tab's close button follows the switch.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_asks_under_the_shown_tabs_close_and_enter_closes_it,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_closes_at_once_with_questions_skipped,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::after_a_shell_exits_the_close_chord_asks_once_about_the_revealed_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::ignored_close_chords_keep_the_question_for_the_revealed_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_tabs_in_a_row_stays_unasked_when_the_push_wins,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_recently_refused_or_timed_out_close_still_counts_as_ours,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_close_still_counts_after_parking,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_close_still_counts_after_remount,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_key_ends_the_question_for_the_revealed_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_click_ends_the_question_for_the_revealed_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_new_terminal_reply_ends_the_question_for_the_revealed_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_close_refused_long_ago_does_not_suppress_the_exit_question,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_revealed_tabs_close_button_still_follows_the_switch,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_scrolls_an_off_screen_tab_into_view_before_asking,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_delete_shortcut_closes_the_shown_tab_on_a_mac_and_deletes_elsewhere,
review

### R-XEHXG: The close chord on the main terminal and mid-close

R-X3S14 has `Cmd+W` delete the session when the main terminal is shown.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::close_terminal_tab_on_the_main_terminal_does_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_delete_shortcut_closes_the_shown_tab_on_a_mac_and_deletes_elsewhere,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_press_against_a_busy_close_is_not_retried_after_a_refusal_the_user_has_not_seen

### R-M0DN7: When the new-tab and close chords do nothing

Both do nothing with no session open, while a card covers every tab (the recovery card beside shell tabs covers only the
main tab, R-S4T8H), while a dialog or menu holds the keyboard, or while the focused terminal or opening tab (R-8E0C9),
or a focused text field of a directly integrated agent's surface (its prompt editor or its open form's, R-YC4WY), has
marked text from an input method. The new-tab chord also does nothing while New terminal is refused: while a request on
the session or a change to its environment is pending, or one of its lifecycle questions is open (R-DEXZZ), or while the
recovery card applies (R-S4T8H). The close chord does nothing where the tab's close button is disabled (an inert strip
or a close already in flight), and also, with that button enabled, when the tab it would close was drawn but is not yet
on screen, or is gone, when the press is handled (R-TS3VJ, R-2TZ5M): the shown tab can change on its own (its shell
exits, another window closes it, a remembered tab is restored), and the user presses again once the new tab shows. It
also does nothing while the opening tab is shown (R-V4P1S), except while the strip shows the new shell as the selected
tab. Then it closes that shell as its close button does. Otherwise, including after a failure or a discard (R-8E0C9),
there is no selected shell to close, and the Mac's `Cmd+W` does not delete the session.

Exception: while a card covers every tab, or the recovery card is shown in the main tab's place, the Mac's `Cmd+W` still
deletes the session, as on the main terminal.

Why: the chord closes the shown shell tab, and closing one the user never saw can end its processes unasked.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_held_new_terminal_tab_chord_opens_one_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_tab_shortcuts_leave_an_inert_strip_alone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_new_terminal_tab_chord_is_refused_where_new_terminal_is,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::an_open_yolo_question_refuses_the_sessions_other_lifecycle_actions,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::a_container_suspend_past_the_bound_stays_pending_and_held,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_refuses_a_tab_shown_on_its_own_until_it_is_on_screen,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_chord_does_nothing_on_the_opening_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::close_shortcut_only_closes_a_listed_waiting_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_shortcut_waits_for_a_parked_sessions_tab_to_be_shown_again,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_close_shortcut_does_nothing_when_a_returning_session_becomes_unavailable,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_aimed_at_a_tab_that_has_gone_does_not_delete_the_session,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_cmd_w_after_its_tabs_close_lands_is_refused_until_the_main_terminal_shows,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_press_against_a_busy_close_is_not_retried_after_a_refusal_the_user_has_not_seen,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_is_refused_beside_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_asks_after_the_last_tab_beside_the_recovery_card_goes,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::cmd_w_on_the_recovery_card_beside_a_tab_is_the_sessions_delete,
review
