+++
kind = "area"
scope = "Status vocabulary and drawing, blocked mark, status after supervisor restart, seen stamps, mute, last-active age, row content and permission shields, agent mark colors"
+++

# Session status and the session row

What a session row in the list shows, and the status vocabulary behind it: the statuses and how they are drawn, the
blocked mark, seen and unseen, mute, the last-active age, and the permission and agent marks. The list's structure,
filters, orders and bulk actions are in the session-list part; Restart's working question is in the sessions-restart
part; each harness's own status reading is in its harness part.

## Summary

**The row**

- R-D7JN9: A row's first line shows status, locality mark, title, agent label, notification bell (if any) and last
  activity, in aligned columns.
- R-C659A: Locality marks use the host's chosen icon and color (local default red laptop, remote default foreground
  cloud); a host that cannot yet be placed gets neither.
- R-Q77HK: Compact ended rows show a distinct ended-state icon with full details in tooltip and accessible text;
  noncompact rows show a wrapping full-width status line.
- R-Y12FT: A row's second line is the host's short name (or the helm-supplied full name), `:`, then the directory; with
  neither name it shows only the directory.
- R-VPZTC: The second line is hidden by the helm-wide compact preference, which defaults off and reaches other clients
  at the next preference seed.
- R-SEM24: Abbreviated directory and command values are never the only place shown: the hover card has the directory,
  the agent mark the full invocation (for a directly integrated agent, with the model, effort and mode Farhelm requested
  at launch).
- R-AVK7G: On a solid selected row, host, agent and permission marks use the inverse foreground but keep their shapes,
  hovers and accessible meanings.
- R-HHT6W: The row menu puts **Pin to top** (worded **Pin in group** for a grouped session) or **Unpin** right after the
  read toggle, then **Move up** and **Move down** for eligible pins (unavailable direction hidden); an accepted move
  closes the menu and returns focus as R-DK175 says (the moved row's menu button if it held focus).

**The summary card and row hovers**

- R-G2PSX: The summary card opens from the title or any unmarked part of the open button, in either density and on
  keyboard focus.
- R-2XVX8: Session-row hovers sit just right of the sidebar, centred on the target with a notch and accent ring; without
  room, or where they would cover an open menu, anchored question or pop-up panel, they fall back to above or below, and
  stay hidden only while that would cover an open one too (details in detail).
- R-Q8MNT: The summary card names title, status, ended details (when an exited or failed session has any beyond its
  status word), agent, host, managed checkout, directory, start and last-activity times and the click action. It
  explains stale status, suspension or deletion and points to Hosts if deletion failed. It cuts long ended details short
  and may clip in a short window (accepted gap in detail).
- R-XJB4D: The card's agent line keeps the stored launch facts and adds "YOLO observed" on observed evidence (a
  status-line reading, or a directly integrated agent's protocol evidence, R-X3YRS); the actions-menu header shows only
  the stored launch. Keep accepted choices, possible bypass and unknown access distinct.

**Permission marks**

- R-B7Q33: Every row except a shell's has one permission mark: amber slashed shield (YOLO), green plain shield (guarded,
  approval mode, or asserted not YOLO), amber question mark (unclassified legacy command or disputed launch); shells
  show `$_` or `%_` unless the launch is disputed, when the amber question mark takes precedence. A direct agent
  requires positive current evidence for green (R-QJB3P).
- R-PE5YE: Permission-mark hover and screen-reader text name the launch mode, or say it is an unchecked launch-time
  assertion, or that the command was never classified. For disputed launches explain the disagreement instead.
- R-X68AF: A guarded hover names the mode and its meaning, shows the stored command under Launched with, and lists what
  can loosen it (list in detail); a directly integrated agent's permission hovers and details-bar command also name the
  model, effort and mode Farhelm requested at launch unless the launch is disputed. The prompt strip has a shorter
  disclosure (detail).
- R-DH80T: A custom-mode hover says the flags are the user's, unchecked by Farhelm and counted as YOLO, and shows the
  flags and the full stored command.
- R-5TBDD: The launcher's permission choice has a separate ? button with the same help, opening the docs section on
  permission modes.
- R-X3YRS: A definite no-checks reading for Claude, Grok, Muse or Cursor or an unrestricted direct root report latches a
  warning. Distinguish observation, acceptance, possible bypass and missing evidence even on a YOLO launch.
- R-P951M: Observed YOLO latches for the run. Restart, Replace and resume start a new run. A supervisor restart clears a
  terminal agent's latch until new definite evidence. Direct root evidence survives supervisor recovery and clear.
- R-SGT28: Status-line permission reading is advisory and best effort: a missed or late reading is outside the
  guarantee, and it cannot see allow rules, hooks or policy (accepted).
- R-9K96Q: The observed permission mode is display only: host YOLO guards, spawned-session permission inheritance and
  approval decisions use the stored launch alone.

**Agent marks**

- R-KZ1EX: Agent marks use distinct identity colors where their owners' terms allow (owner hue, else Farhelm's); Codex,
  Goose and Terminal stay grey.
- R-M1C7C: Agent mark colors identify the agent only, never its activity or permission mode.

**Statuses**

- R-NDD3T: A classified session's status is one of Running, Waiting, Idle, Exited, Interrupted or Error. Confirmed
  background work keeps a direct agent Running after its turn. A blocking question or approval takes priority as
  Waiting. A nonblocking form alone never does (definitions in detail).
- R-RSKP3: Exited sessions show their exit code when known; an exit during supervisor downtime shows it only if the
  terminal retains it, else an explicit unknown.
- R-ZKTPS: A user stop yields Exited with an annotation, not a stopped status: "stopped before it finished starting" or
  "stopped by user". So does a stop by Restart or Replace if the new agent definitely failed to start and Farhelm
  restored the old agent's record, unless Farhelm couldn't tell whether the old agent was running (the session reads
  unknown again, R-6T2HM). Older rows can carry an earlier wording, which still counts as a stop (detail). The main
  terminal names the stop alongside a known exit code or in place of a bare signal.
- R-20VZQ: While a stop is pending a dead terminal alone never becomes a launch error; the launch shim can still report
  a real failure until the annotated exit commits.
- R-AW509: Host unreachability is per-host connection state, not a session status.

**Status after a supervisor restart**

- R-2FVZK: After a supervisor restart a live terminal keeps its cached status until real evidence; the first new screen
  alone does not make it running. A directly integrated agent's status comes back from its agent host's checkpoint and
  journal, including the evidence of background work.
- R-A2A3P: A session with no cached status stays unclassified during the post-restart gap (known gap). One whose last
  known status is no longer reliable (the supervisor refused its agent's host for good, cannot read a later host or the
  launch folder, found another agent's later launch or a conflict at the recorded launch (cases in R-6EKEX), or found a
  later launch of the session's own directly integrated agent awaiting its first state) also shows none, and its Delete
  and Replace in the app always ask (blocked, Error and restart cases in detail).
- R-CYAAA: Unclassified status alone triggers no stop question on Restart, even though the terminal may be live. A
  recovered chat found working then needs consent (R-2AHS7). A Codex (Farhelm) goal can still require confirmation.

**Drawing a status**

- R-973R7: Live states are a colored dot beside the title (running pulses); the status word is always present as text
  and never replaced by color.
- R-FPF2W: Outside compact mode ended states show their full wording; compact mode uses stopped, exited, interrupted and
  error icons with the details in text and tooltips.
- R-EFWC2: Ended-state icons do not have the live dot's mark-read action.
- R-XV0HA: A last-known status never pulses: a session on an unreachable host shows a grey, still dot whatever its
  status says.
- R-4WW0S: Looping indicators move in discrete steps, at most ten a second (R-YHQG8), never continuously, and all stand
  still while the window is unfocused or hidden.
- R-HNZ2V: The dot has four colours: running green (pulsing), waiting red, idle grey when seen, idle blue when unseen.
- R-KXH52: On a solid selected row status marks keep distinct shapes instead of colours: running circle, waiting
  triangle, unseen idle diamond, seen idle ring.

**The blocked mark**

- R-KFV1D: An agent that is blocked can report it with `farhelm agent notify`, and the helm then marks its session
  blocked.
- R-ZXCRA: A blocked session reads as waiting everywhere the app shows a status, exactly like a detected question,
  including the list's sort (surfaces in detail).
- R-B8AVG: A blocked session gets no banner and no extra hover text; the agent's own terminal says what it needs.
- R-3N5WK: The blocked mark leaves the supervisor-reported status unchanged, so Restart, prompt delivery and other
  status rules are unaffected.
- R-KAMR0: The blocked mark clears when the user switches to the session (accepted gap in detail) or sends user input to
  its terminal (forwarded clicks and drags only while mouse reporting is on; a directly integrated agent's prompt,
  retraction, answer, stop, conversation clear or manual compaction included), or when the session stops, restarts,
  ends, is replaced, deleted or unlisted (details in detail). A mark belongs to the agent that set it. A listing of
  another agent clears it only if the launch is known to be later. A late report from the old agent sets none (R-GXX3A).
- R-F8MVJ: Blocked marks survive helm restarts, including which agent set each mark and its launch number. A host keeps
  at most as many marks as its session listing can show.
- R-ECBZT: A supervisor-detected waiting status is separate from the blocked mark and clears only when the supervisor
  sees the question go.

**Seen and unseen**

- R-S6QD9: Seen state is one helm-stored seen record per session (activity stamp plus the helm time it was marked; no
  new mark time while its host is unreachable, R-ZYMSN), shared by every client. No client keeps its own copy beyond the
  temporary display of an automatic read mark in flight (R-G6GBH).
- R-ZYMSN: A session is unseen when no seen record exists or its latest activity is newer than both its recorded
  activity stamp and the helm time it was marked seen (clock-skew and unreachable-host gaps in detail). Otherwise it is
  seen. This window also treats activity covered by the open session's pending automatic mark as seen (R-G6GBH).
- R-G6GBH: Opening a session records its activity as seen (one marked unread that a reconnect or an app start shows
  again aside, R-91S3P), activity advancing while it stays open re-records it, and leaving an open seen running session
  refreshes its seen mark, regardless of window focus. From dispatch of an opening or activity-advance mark, every
  status surface in this window shows that activity as seen until the helm replies to the latest mark or the UI session
  resets (R-51HMW). Refusal restores the helm's state.
- R-PB3GC: Opening and activity-advance marking apply to every session, stale or ended included, and the on-leave
  refresh only to a seen, unmuted running one; the helm refuses to mark retired containerized sessions seen.
- R-X848T: A live row's actions menu offers a Mark read / Mark unread toggle, also reachable by clicking the status dot,
  that sets or clears the seen record directly (exceptions in detail).
- R-91S3P: A manual Mark unread on the open session sticks, also across a reconnect or a restart of the app, until the
  user leaves and returns or new output arrives.
- R-M47XV: A failed automatic mark seen (on opening, activity advance, or leaving a running session) is logged, not
  surfaced.
- R-7BYDX: A failed manual Mark unread / Mark read toggle or notification-list clear surfaces like any other failed
  operation.

**Mute**

- R-311YB: The row menu offers Mute beside the pin action on an eligible unmuted session; retired containerized sessions
  still offer only Delete.
- R-35QYS: The Mute submenu (row and marked-rows menus) offers For 1 hour, Until tomorrow morning (next 06:00,
  device-local) and Until I unmute.
- R-3E8M7: The muting device computes a timed deadline at the click; the helm ends the mute then even with no client,
  and shares mutes with every client.
- R-AVVY5: Restart keeps a mute; Replace and Replace with carry it, deadline included; Delete removes it.
- R-EYMQM: Muted sessions read as seen on every surface.
- R-TD12M: A muted session waiting on a connected host keeps its red dot plus a small bell after its title; other live
  muted rows show a slashed bell in the dot's slot.
- R-XNHTC: A muted ended session keeps its usual wording or icon, with the mute stated in its tooltip and accessible
  text.
- R-QBJXP: Mute bells are drawn only in the session list (compact too) and follow the selected row's inversion; the open
  session's header and details bar show no bell.
- R-C6WDY: A muted mark's tooltip and accessible text give the real status and say Muted, Muted until HH:MM, or Muted
  until tomorrow 06:00 (viewer-local).
- R-7CB8V: A muted row's menu offers Unmute instead of Mute and hides Mark read and Mark unread; clicking the bell also
  unmutes, as its tooltip says, except on a retired session or while the session's actions are held (detail).
- R-QCJP5: When a mute ends, including by expiry, the helm marks the session seen through its current activity; only
  later activity makes it unseen (clock-skew and unreachable-host gaps: R-ZYMSN).
- R-A6A1B: Mute suppresses the turn-finished sound only; waiting and approval sounds and the waiting ntfy alert follow
  their ordinary rules.

**The last-active age**

- R-ECEWD: Beside the status, a session shows a short relative last-active age (`2m`, `3h`), with the full timestamp
  available on the row.
- R-4WQD3: Last active is the last time the agent was seen working or the moment it started waiting. An idle agent's own
  redraws and a restarted session's startup do not count. A question during startup still counts under the usual
  sampling rules (R-MENA7). See the accepted gaps after Restart and after a directly integrated agent's supervisor was
  away in the detail.
- R-8V78A: The same last-active time decides unseen, so an idle redraw does not make a seen session unseen.
- R-Y8AEH: The age is not list position: the recently-active order groups by status first, so a row can sit above one
  with a newer age.
- R-N0SK6: The age depends on two machines' clocks, so it is never the only place the underlying time is recorded.
- R-3RDST: The age is independent of status: an unclassified session shows no status but still shows its age.
- R-7X9TB: A session from a helm that sends no activity stamp shows its age from its creation time; one with neither
  stamp shows no age, never one counted from 1970.

## Rules

### R-D7JN9: The row's first line

A row's first line shows, in order: its status (drawn as R-973R7 and R-FPF2W say), its locality mark, title, agent
label, a notification bell when the session has notifications, and its last activity time. Status and locality marks
occupy aligned columns. Times share a right-aligned column before the row menu.

enforced_by: review

### R-C659A: Locality marks

A local row carries its host's chosen icon and color, defaulting to the red laptop. A remote row carries its host's
chosen icon and color, defaulting to the cloud in the ordinary foreground color. A session whose host cannot yet be
placed either way marks neither, rather than guessing.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::a_rows_locality_is_local_remote_or_unplaced,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::the_host_mark_draws_the_hosts_chosen_shape_and_color,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::an_unplaced_row_draws_no_host_mark_and_keeps_its_slot

### R-Q77HK: Ended rows in each density

Compact ended rows replace the live dot with a distinct ended-state icon, preserving the complete status details in
accessible text and a tooltip. Noncompact rows show the complete ended status on a separate full-width line that wraps
instead of truncating.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::each_ended_status_draws_its_own_mark_named_and_helped_by_its_full_wording,
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::compact_hides_the_last_line_and_the_ended_line_and_shortens_the_row,
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::a_long_title_directory_and_error_stay_inside_the_row_at_the_narrowest_sidebar

### R-Y12FT: The row's second line

The short name is used when that host is in the current registry read; otherwise the full host name supplied by the
helm. With neither a registry match nor a supplied host name the line shows only the directory, rather than inventing a
local identity or a dangling separator. Other surfaces (host management, details, dialogs, tooltips and agent output)
keep the display name, not the short name.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::the_last_line_names_the_host_and_directory_without_a_dangling_separator,
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::the_last_lines_parts_are_none_when_empty, review

### R-VPZTC: The compact preference

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::compact_hides_the_last_line_and_the_ended_line_and_shortens_the_row,
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::a_pushed_change_of_the_preference_redraws_the_rows

### R-SEM24: Abbreviations are never the only record

The working directory and launch command are abbreviated only where shown: the directory appears in full in the row's
hover summary card and the full invocation on its agent mark. For a directly integrated agent the full invocation
includes the model, effort and mode Farhelm requested at launch (R-X68AF).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_running_sessions_card_names_its_agent_host_folder_and_times,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::direct_agent_hovers_name_the_launch_requests, review

### R-AVK7G: Marks on a selected row

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::the_compact_marks_use_their_inks_and_the_inverse_on_the_selected_row,
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::the_selected_and_stale_rows_use_their_own_inks

### R-HHT6W: Pin and move in the row menu

Directly after the Mark read toggle, in the menu's first metadata group, **Pin to top** (**Pin in group** for a grouped
session) / **Unpin** toggles the shared pin. Directly after Unpin, **Move up** and **Move down** rearrange eligible pins
relative to the displayed neighbor; an unavailable direction is hidden, and unpinned rows offer neither action.
Accepting a move closes the menu and returns focus as R-DK175 says (keeping keyboard focus on the moved row's menu
button if it held focus before the menu opened). Pins themselves are in the session-list part.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::pin_and_unpin_name_the_group_in_the_row_menu,
test:crates/gui/farhelm-gui/src/session_list/pins.rs::pin_items_name_their_area_and_send_their_own_requests,
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::pin_and_unpin_regroup_the_list_with_the_glyph_and_the_separator,
test:crates/gui/farhelm-gui/src/session_list/pins_tests.rs::moves_name_the_displayed_neighbor_take_effect_under_the_hold_and_keep_focus

### R-G2PSX: Where the summary card opens from

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_rows_title_shows_its_summary_card_beside_the_sidebar_with_its_ring,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_compact_row_shows_the_same_card_with_its_hidden_folder,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::tab_onto_a_rows_open_control_shows_its_card_until_focus_moves_on

### R-2XVX8: Where row hovers sit

Every session-row hover, including the summary card and the notification bell's, sits just right of the sidebar,
vertically centred on its target and shifted only to fit the window. A left-edge notch points back to the target's
centre, clamped to the box's straight edge. A thin accent ring identifies a control while its help shows; status marks
get the notch alone, with no ring. When there is no room to the right, or the hover would cover an open menu, anchored
question or pop-up panel (such as the notification list) there, it uses ordinary above/below placement without a notch
or ring. It stays hidden while that would cover an open one too.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::status_marks_show_help_beside_the_sidebar_without_a_ring,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::row_controls_show_help_beside_the_sidebar_with_a_ring,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::sidebar_help_leaves_an_open_row_menu_clear, review

### R-Q8MNT: What the summary card names

The card names the title, status, agent, host, checkout when managed, directory, start and last-activity times, and what
a click does. For a session that exited or failed it adds the exit code (or that it is unknown), the stop annotation or
the failure, cut after a few lines. The row has the full wording (R-FPF2W). While the session's environment is suspended
or being deleted, or its deletion failed, the card says so, and after a failed deletion it points to Hosts (R-4S0RT).
Otherwise, if the session's status is only last-known, the card gives the cause. Meaningful marks keep their own hover
text. The session view provides these details in full, except the start time and that an exit code is unknown.

Accepted gap: the summary may clip very long values or whole rows in a short window.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::environment_summary_matches_the_sidebar,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::the_card_distinguishes_a_missing_exit_code_from_an_interruption,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_stale_cards_host_state_is_independent_of_its_status,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::the_card_distinguishes_suspension_stop_and_deletion,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_compact_card_on_focus_shows_the_failure_and_host_state,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_running_sessions_card_names_its_agent_host_folder_and_times,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_managed_checkouts_card_names_the_repository_and_the_checkouts_folder,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::an_exited_sessions_card_says_exited_and_names_its_commands_program

### R-XJB4D: Observed YOLO on the card, not in the menu

Reserve “YOLO observed” for actual evidence. A request, inferred switch or unverified restriction can warrant a warning
without establishing an observation.

"YOLO observed" is added when the permission shield has observed evidence (a status-line reading, or a directly
integrated agent's protocol evidence, R-X3YRS), including when the launch was already YOLO. The actions-menu header
describes only the stored launch, with no observed evidence.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::status_line_evidence_escalates_the_shield_and_keeps_the_launch_described,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_direct_agents_card_adds_yolo_observed_and_keeps_its_guarded_launch,
review

### R-B7Q33: One permission mark per row

Use the newest known launch even when a Rename for an earlier launch arrives later. When conflicting records cannot be
ordered (R-YXP5M), use the amber question mark until a fresh check or later launch resolves them. This takes precedence
over the usual launch marks, even for a possible shell. A disagreement is not an observation of YOLO.

For direct agents use the amber slashed shield unless R-QJB3P establishes current checks. The launch-only rules below
cover terminals and legacy commands.

Bash and Zsh rows instead show their own terminal-window marks, `$_` and `%_`, in the inherited grey, with a hover that
names the shell. An amber slashed shield means the session's launch is treated as YOLO by the session-creation part's
rule. A green plain shield means an agent launch in guarded or an approval mode, or a command asserted not to be YOLO. A
session created before launch kinds existed that was not an agent launch has no assertion and carries an amber question
mark.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::the_shield_follows_the_launch_and_draws_its_mark,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::shell_rows_name_the_shell_and_draw_no_permission_shield

### R-PE5YE: What the permission mark says

While the launch is disputed, both descriptions explain why the settings cannot be verified. Omit the disputed command
and permission claims.

The agent-launch modes named are guarded, custom, approve, smart approve, chat and YOLO. For a command, the text says
the mark is the assertion made when the command was launched, by the user or by an agent, and not something Farhelm
checked. For a pre-existing session it says the command was never classified. The YOLO hover describes Farhelm's
classification and shows the recorded command.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::an_agent_launch_description_gives_the_mode_its_help_and_the_stored_command,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::a_command_or_legacy_description_names_the_assertion_and_the_command

### R-X68AF: The guarded hover

While the launch is disputed, the details bar still offers the recorded command for copying. Its help explains the
disagreement instead of asserting launch choices (R-PE5YE).

For confirmed settings, only the prompt strip's Permissions menu may omit the command, launch model and effort, and full
caveat list. Separate known launch intent from evidence, warn that actual access can vary and point to the session
shield for launch details.

Every guarded hover names the agent's mode and its meaning, shows the actual stored command under **Launched with**, and
explains that allow rules, hooks, plugins, always-allow answers, sandbox settings and in-session switches can loosen it,
and that agents may change behavior between versions. A directly integrated agent's command alone need not name the
settings requested over its protocol (`agy acp` or Codex's app server). Every permission hover for such an agent and the
details bar's command field also name the model, effort and mode that Farhelm requested through the protocol at launch.
On ACP an unavailable model or effort falls back to the agent's own with a warning. Claude (Farhelm) refuses an
unsupported model or effort (R-A6JEC). A later `/model` or `/effort` choice never shows in those hovers or that field;
the live model and effort are on the session's prompt strip, above the editor or alone where there is none (R-QHC43).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::an_agent_launch_description_gives_the_mode_its_help_and_the_stored_command,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::direct_agent_hovers_name_the_launch_requests,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_command_help_names_a_direct_agents_launch_requests,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::disputed_launch_explains_the_recorded_command, review

### R-DH80T: The custom-mode hover

Both the flags and the full stored command are shown under **Launched with**.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::a_custom_description_shows_the_flags_and_the_stored_command

### R-5TBDD: The launcher's permission help

enforced_by: review

### R-X3YRS: Observed YOLO escalates the shield

For direct sessions, name the evidence in hover and accessible text separately from launch facts. A reported
unrestricted root, authorized or conflicting, latches an observed warning. An accepted unrestricted choice latches its
own warning. Pending elevation warns immediately without proving use. Preserve possible bypass on missing answers. A
child cannot establish root access. A new trustworthy reading can resolve uncertainty alone.

Hover and screen-reader text name the observed mode and say it was seen on screen, ahead of the existing description,
while keeping the launch mode and command. Command launches with a declared agent type are included; legacy sessions and
the other agents are not read. The supervisor's run-scoped latch (`screen_yolo`) is the evidence; its lifetime and wire
field are the supervisor's rules.

For legacy inference a directly integrated agent has no status line to read: its protocol reports the mode, and a switch
to an unrestricted mode during the run latches the same evidence for the rest of that run, as does a switch to one the
user asked for that was still unanswered when output was lost (R-2G0T3) or when the user stopped waiting for it
(R-HCKBW). Its hover and screen-reader text say only that the agent may have run without permission checks, since the
old flag cannot say which case applies, and keep the launch description.

In Antigravity (Farhelm) a new conversation that a `/clear` dropped before switching to it never was the root. Nothing
it reported leaves any of these warnings, since it never took a prompt (R-3CZP5).

For Codex (Farhelm), the opening reply or a root settings update reporting unrestricted access latches the warning even
though it also fails a Guarded run (R-072SE). A child's update or an inability to verify Guarded alone gives no such
evidence.

When the user requests a switch to an unrestricted mode in Antigravity (Farhelm), count a bare acknowledgment or a
successful reply listing the mode option without a current value as a possible bypass for the shield unless a later
pending change supersedes it (R-3CZP5). A replacement menu that drops the mode option gives no such evidence. This
inference never confirms Guarded.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::status_line_evidence_escalates_the_shield_and_keeps_the_launch_described,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::protocol_evidence_escalates_a_direct_agents_shield_and_keeps_its_launch_described,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::only_root_reports_establish_bypass,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::bypass_report_survives_clear,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::widening_interrupts_only_the_running_root_and_latches_the_warning,
review

### R-P951M: Observed YOLO latches for the run

Preserve the direct run's warning history through a supervisor restart, a switch back and a new conversation on the same
run. Keep conservative inferences distinct from observations.

Once observed, YOLO stays for the rest of the agent run: a recognized non-YOLO mode, an unreadable or obscured status
line, or an unrecognized mode cannot clear it. The observation never makes the shield safer than its launch choice.
Restart, Replace and resume start a new run with no observed evidence; for terminal agents a supervisor restart clears
it until new definite samples arrive. A checkpoint reporting the direct agent's current unrestricted mode is itself a
definite sample (R-30RW7). This includes the unrestricted report that ended a Guarded Codex (Farhelm) run.

Why: it errs toward safety; restoring a safer shield would risk leaving it there if a later switch back to YOLO went
unnoticed.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::permission_evidence_reaches_replies_and_resets_with_the_run,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::status_line_evidence_escalates_the_shield_and_keeps_the_launch_described

### R-SGT28: Permission reading is best effort

Accepted gaps: status-line permission observation is not a promise of detection, so a missed or late reading is outside
the guarantee; allow rules, hooks and managed policy are invisible to it.

enforced_by: review

### R-9K96Q: Observed permission mode is display only

No admission path and no permission-inheritance path reads the observed mode.

For the distinction between launch intent, the harness's current settings and the risk the shield communicates, see
R-QJB3P in `CONTRACT/launch-agent-options.md`.

enforced_by: review

### R-KZ1EX: Agent identity colors

A published owner hue is used where one exists, otherwise a Farhelm choice, with shades suited to each theme. Codex,
Goose and the ordinary Terminal mark stay grey. How marks are drawn and added is in `docs/harness-marks.md`.

enforced_by: test:crates/gui/farhelm-gui/src/harness.rs::each_mark_inks_with_its_own_identity_color, review

### R-M1C7C: Agent colors mean the agent

enforced_by: review

### R-NDD3T: The statuses

- **Running**: the agent is actively working. A directly integrated agent whose turn ended still reads Running while a
  subagent or command is known to be working, unless the session reads Waiting.
- **Waiting**: a detected blocking question or approval directed at the user. A nonblocking form alone does not count.
- **Idle**: the agent is alive and at rest, with no blocking question or confirmed background work.
- **Exited**: the process ended.
- **Interrupted**: the host rebooted while the session was last known live (or an update ended the old tmux terminal its
  agent ran in, or the supervisor's schema 42 upgrade found it still recorded live there); an explicit lost-track state
  (the durability-and-upgrades and terminal parts).
- **Error**: the agent process could not be started at all; or its create failed, Farhelm confirmed that no terminal or
  agent host of it is left, and the session was kept (R-A2RY0, R-T6ZVQ); or, for a directly integrated agent, it started
  but its protocol session could not be opened or kept (R-N0Z5E); that Error stays after the process ends.

A session nothing has classified yet shows no status (R-A2A3P).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::background_changes_refresh_a_waiting_session,
review

### R-RSKP3: Exit codes

An exit that happened while the supervisor was down shows the code only when the surviving terminal genuinely retains
it, and an explicit unknown otherwise, never a guess.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::an_exit_without_a_code_says_the_code_is_unknown_on_the_row,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_terminals_status_follows_its_runtime_and_records_the_exit_code,
review

### R-ZKTPS: A stop is an annotated exit

If the stop was recorded before launch classification and the launch never consumed its launch spec, the annotation
reads "stopped before it finished starting"; otherwise it reads "stopped by user". Rows from earlier versions, and hosts
still running one, may carry "stopped before the agent finished starting", which the app continues to recognize as a
stop.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_stop_explains_the_signal_and_keeps_the_exit_code,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::only_the_main_terminal_borrows_the_session_stop,
test:crates/farhelm-supervisor/src/store.rs::stopped_startup_annotation_is_chosen_once_across_exit_writers,
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::legacy_startup_stop_keeps_its_stopped_icon,
test:crates/farhelm/tests/e2e/boot_id_durable_outcome.rs::a_stop_annotation_is_written_where_it_happens_and_read_back_elsewhere

### R-20VZQ: A pending stop and launch errors

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::pending_stop_observation_ignores_inferred_startup_failures,
test:crates/farhelm-supervisor/src/service/core.rs::pending_stop_preserves_direct_shim_failure_in_every_classifier

### R-AW509: Unreachability is not a status

enforced_by: review

### R-2FVZK: Cached status after a supervisor restart

The live terminal keeps its last cached status while the supervisor gathers new screen evidence; the first new screen
alone does not turn an idle or waiting session into running. A witnessed exit, launch error, changed screen (a resize's
redraw aside, `crates/farhelm-supervisor/src/service/status`, R-R1Z4Y), recognized wait, or enough unchanged samples
replaces the old answer as soon as it is observed.

A directly integrated agent has no screen to sample. Its status is what its protocol said, so after a supervisor restart
the new supervisor restores it from the agent host's last checkpoint and replays the agent's output from the host's
journal. A turn in progress or confirmed background work counts as Running again when the session is reattached. A
pending permission request or blocking form still takes priority. If a gap leaves child activity unknown, the
uncertainty still counts for suspension (R-AM9XZ).

enforced_by: test:crates/farhelm-supervisor/src/service/status.rs::a_reloaded_live_terminal_waits_for_status_evidence,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm-supervisor/src/service/ticker.rs::the_first_sample_is_not_evidence_and_any_change_resets_the_streak,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_resize_s_redraw_does_not_end_the_startup_gap

### R-A2A3P: Unclassified until new evidence

Known gap: a session with no cached status shows no status after a supervisor restart until new evidence classifies it.

A session whose status is unknown because the supervisor refused its agent's host for good (R-N0Z5E) also shows no
status, unless it is blocked and reads as waiting (R-ZXCRA). As its agent may still be running, its Delete and Replace
in the app ask even with session confirmations skipped (R-CR7XB). A refused session that has failed keeps showing Error
and follows the ordinary Delete and Replace rules. After a supervisor restart, a refused session counts as merely
waiting for its status until the new supervisor refuses its host again. The same holds for a session whose later launch
has a host the supervisor cannot read (R-6EKEX): it shows no status unless it is blocked, and its Delete and Replace in
the app ask. The same holds when the supervisor finds another agent's later launch or a conflict at the recorded launch
(cases in R-6BT3F), and for a later launch of the session's own directly integrated agent until it reports its status
(R-N0Z5E).

The same holds while an unreadable launch folder leaves an ended or unanswered session unknown, until it can be read
again (R-6EKEX).

Accepted gap: if the supervisor restarts again before a chat launched after the backup reports its first status, it
loses the in-memory record that the chat owes that report. As with a refused host after restart, the session merely
awaits status until the host reports or is confirmed gone. That provisional state alone neither clears a cached backup
status nor forces Delete or Replace to ask when Skip session confirmations is on. A helm that was offline and missed the
first restart's authoritative Unknown can therefore keep showing the status it cached from the backup (R-PR742).
Restoring an older supervisor database is unsupported manipulation of Farhelm-owned state and does not warrant a SQLite
schema migration.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_moves_only_the_unknown_terminal,
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::an_unclassified_row_draws_no_status_until_a_push_classifies_it,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_confirmations_still_ask_before_deleting_a_session_whose_status_is_lost,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_lost_status_makes_replace_ask_but_not_restart,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_provisional_unknown_keeps_replace_unasked_with_confirmations_skipped,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::skipped_confirmations_do_not_ask_about_a_passing_unknown_or_an_error

### R-CYAAA: Unclassified status on Restart

The status governs the stop question (R-ZHVGQ). Check the risk of resuming a goal separately (R-D5TWK).

Restart checks the live status of a directly integrated agent it finds (R-2AHS7).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/restart.rs::only_a_working_agent_asks_and_a_skipped_question_consents_only_for_it,
review

### R-973R7: Live states are a dot and a word

How a status is drawn depends on how much it has to say. The three live states (running, waiting, idle) are a
color-coded dot beside the session's title; running pulses, waiting and idle do not. The status word is always present
as text for screen readers and anything else that reads rather than looks.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_row_that_stops_running_drops_the_pulse,
test:crates/gui/farhelm-gui/src/components/tests/status_mark.rs::a_status_mark_with_content_keeps_its_name_and_help

### R-FPF2W: Ended states in each density

Beyond R-Q77HK (the ended icon in compact rows and the wrapping line in noncompact ones): the complete wording includes
the exit code, the stop annotation and launch failure details, and compact mode's icons are distinct for stopped,
exited, interrupted and error; the details stay in accessible text and tooltips without expanding the row.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::each_ended_status_draws_its_own_mark_named_and_helped_by_its_full_wording

### R-EFWC2: Ended icons do not mark read

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::a_click_on_an_ended_mark_opens_the_session_and_marks_nothing

### R-XV0HA: Last-known statuses stand still

Why: the pulse is a claim about the present.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_mark_on_a_disconnected_host_is_grey_whatever_its_status,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_stale_running_row_holds_no_pulse

### R-4WW0S: Looping indicators step and rest

Looping indicators change in discrete steps, never continuously. The running pulse takes four a second and spinners at
most ten (R-YHQG8). All of them stand still while the Farhelm window is not focused or not visible.

Why: to save CPU and battery.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_pulse_dips_to_its_minimum_in_four_steps_and_climbs_back_in_four,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_tickers_timer_stops_while_inactive_and_under_reduced_motion,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::reduced_motion_and_an_inactive_window_stand_still_while_the_clock_counts

### R-HNZ2V: The dot's four colours

Idle is grey when its last output has been seen and blue when it has not.

Why: waiting is the one live status that is a request directed at a human, so it belongs with the attention colours
rather than beside "nothing is wrong".

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_idle_mark_inks_by_whether_its_output_was_seen,
review

### R-KXH52: Status shapes on a selected row

On a solid selected row, inverse marks keep the same shapes instead of their ordinary colors. Running still pulses,
while a last-known report remains still.

enforced_by: review

### R-KFV1D: An agent can report itself blocked

Blocked means the agent cannot finish what it was asked. The command is described with agent-spawned sessions in the
agent-cli parts.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::notify_marks_the_asking_session_blocked_and_writes_no_notice

### R-ZXCRA: Blocked reads as waiting

A blocked session reads as waiting everywhere the app shows a status, exactly as a detected question does:

- the red waiting mark, and the word Waiting for screen readers, on its row, in the quick switcher and on the open
  session;
- the Activity order's active group, so it sorts as a waiting session does;
- the Waiting filter, never Running or Idle;
- a collapsed group's mark;
- breaking through a mute;
- the waiting sound under **Sounds → Waiting** and the open-session quiet rule.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/blocked_tests.rs::a_blocked_live_or_unclassified_row_draws_the_waiting_mark,
test:crates/farhelm-helm/src/aggregate.rs::a_blocked_row_sorts_as_waiting_and_breaks_through_a_mute,
test:crates/farhelm-helm/src/aggregate.rs::the_status_filter_sees_each_rows_blocked_mark,
test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::a_session_becoming_blocked_rings_the_waiting_sound, review

### R-B8AVG: No banner for a blocked session

enforced_by: review

### R-3N5WK: Blocked is not a supervisor status

enforced_by: review

### R-KAMR0: When the blocked mark clears

The mark clears:

- when the user switches to that session themselves (a click or keyboard press on its row, or a quick switcher pick) in
  an active Farhelm window, but not when it opens automatically;
- when the user types or pastes in its terminal, or clicks or drags there while the running program has mouse reporting
  enabled (forwarding those mouse events to the program); clicks and drags while mouse reporting is off, the app's own
  focus reports, pointer motion with no button held and wheel scrolling do not count;
- when the session stops, restarts, ends, is replaced or deleted, or no longer appears in its host's complete listing.
- when a listing shows another agent from a later launch. A listing of an earlier agent, even one that ended, doesn't
  clear the new agent's mark. Neither does a change of agent on a row whose launch number the helm only guessed.

For a directly integrated agent, sending a prompt, retracting a queued prompt, answering a permission question,
answering, declining or cancelling a form question, stopping what the surface shows (a turn, a manual compaction, a
permission request, or an unanswered setting change or conversation clear) or requesting a clear or manual compaction
counts as typing into its terminal. Count the forwarded request even on refusal. A local refusal or context reading
alone doesn't count. Likewise, changing its mode or a setting such as its model does not.

Accepted gap: a switch made while the app's row has not yet received the blocked update from the helm sends no switch
signal and does not clear the mark.

Accepted gap: what the user types before a new shell is ready clears the mark when it is sent (R-8E0C9), even if the
mark appeared after they typed it and they have since gone to another tab or app.

Why: focus reports, buttonless pointer motion and wheel scrolling can reach a window the user is not using, and the
terminal input path only sees mouse events that the terminal forwards to the running program.

enforced_by: test:crates/farhelm-helm/src/attention.rs::a_switch_clears_the_mark_and_an_interaction_does_not,
test:crates/farhelm-helm/src/attention.rs::only_the_users_own_terminal_input_counts_as_attention,
test:crates/farhelm-helm/src/attention.rs::only_acting_on_the_agent_counts_as_direct_attention,
test:crates/farhelm-helm/src/attention.rs::terminal_input_clears_the_mark,
test:crates/farhelm-helm/src/terminal.rs::a_direct_agent_attachments_prompt_clears_the_blocked_mark,
test:crates/farhelm-helm/src/attention.rs::a_refresh_clears_the_marks_of_ended_and_vanished_sessions_only,
test:crates/gui/farhelm-gui/src/session_list/blocked_tests.rs::no_attention_from_an_inactive_window_or_an_automatic_choice,
review

### R-F8MVJ: Blocked marks persist, bounded per host

The bound is the listing cap. A mark saved without an agent or launch number belongs to the session's first agent and
predates any numbered launch.

enforced_by:
test:crates/farhelm-helm/src/store/session_blocked.rs::a_mark_is_set_once_read_back_cleared_once_and_survives_reopening,
test:crates/farhelm-helm/src/store/session_blocked.rs::a_host_keeps_at_most_a_listing_of_marks

### R-ECBZT: Detected waiting is separate

The blocked mark does not affect it.

enforced_by: review

### R-S6QD9: One shared seen record

The record holds the activity stamp current when the session was last marked seen together with the helm's wall-clock
time of the latest mark taken while the session's host was reachable (connected, with its latest session list fetched),
or nothing at all if no client has marked it (or after Mark unread). A session without a record that an app start or a
reconnect brings back as the open one stays unread (R-91S3P). The helm keeps it and shares it with every client the same
way as the list order and the last-selected session (the session-list part), so the same recorded state shows the same
colour after a restart or reconnect.

The helm remains authoritative. The window shows activity as read while an automatic mark for the open session is in
flight. A restart or reconnect discards that temporary state and uses the helm's record (R-G6GBH, R-51HMW).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mark_seen_route_records_and_clears_the_stamp,
test:crates/farhelm-helm/src/store.rs::the_seen_mark_time_only_moves_forward_and_alone_is_no_change,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_app_start_leaves_a_session_marked_unread_unread, review

### R-ZYMSN: Seen and unseen

Comparing latest activity against the helm's mark time keeps held supervisor activity that predates a seen mark from
turning the session unseen when published later. Accepted gap: on a remote host whose clock differs from the helm's,
cross-machine clock skew can briefly keep post-mark activity reading as seen (host clock behind) or let pre-mark
activity still read as unseen (host clock ahead): held-back activity after any mark, and any activity shortly before the
end of a mute that ended by its timer. The window also treats the activity covered by a pending automatic mark for the
open session as seen (R-G6GBH).

Accepted gap: a mark taken while the session's host is not reachable (not connected, or connected but its latest session
list not yet fetched), whether by opening it, Mark read, leaving it, or a mute ending, records no new mark time, because
the helm has not seen that host's newest activity; activity from before such a mark, held-back activity included, can
still turn the session unseen once the helm catches up.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_idle_mark_inks_by_whether_its_output_was_seen,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_seen_mark_is_due_on_a_new_session_or_activity_and_sent_only_when_eligible_and_unseen,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::activity_published_after_the_seen_mark_but_sampled_before_it_reads_seen,
test:crates/farhelm-helm/src/sessions_tests.rs::mark_read_of_a_working_session_covers_activity_held_back_before_it,
test:crates/farhelm-helm/src/session_mute.rs::a_timed_expiry_leaves_output_after_the_deadline_unseen

### R-G6GBH: When a session is marked seen automatically

A session open in a window behind other apps is recorded as seen the same way as one in a focused window. Leaving an
open session that was manually marked unread does not refresh it, and a reconnect or an app start that shows it again
does not count as opening it (R-91S3P).

As soon as the window sends an automatic mark on opening or new output, every status surface treats that activity as
read (R-51HMW). This includes the dot, open menu, details bar, stale band, collapsed group, quick switcher and bulk
questions. A refresh on leaving has no such effect. Only the latest opening or activity-advance mark's reply for that
session or a UI-session reset ends this local display. If the helm refuses, the window goes back to what the helm
reports.

Mark unread pressed meanwhile waits its turn after the automatic mark (R-17MA0). It leaves the pending mark in place so
the session turns unread once and stays unread as R-91S3P says.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_click_opens_a_session_remembers_it_and_marks_it_seen_once,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::the_open_menu_and_dot_stay_read_until_the_latest_mark_is_refused,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::a_collapsed_group_and_the_switcher_follow_an_automatic_mark,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::the_stale_band_follows_the_dot_through_a_refusal,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::opening_marks_read_immediately_and_a_reset_forgets_the_write,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::a_leave_refresh_and_an_unsent_mark_create_no_pending_read,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::only_a_refused_read_mark_rewords_the_suspend_question,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::a_frame_counts_and_offers_only_the_marks_it_shows,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::a_manual_unread_during_an_automatic_mark_turns_the_row_unread_once,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::a_carried_open_session_is_marked_seen_as_its_output_arrives,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::leaving_an_open_running_session_that_reads_seen_marks_it_once_more,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_app_start_leaves_a_session_marked_unread_unread,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_app_start_marks_a_session_picked_as_the_newest,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_app_start_marks_an_older_visit_picked_for_an_unlisted_latest_one

### R-PB3GC: Which sessions are marked seen automatically

Opening and activity-advance marking (R-G6GBH) apply to every session, a stale or ended one included; the on-leave
refresh applies only to a currently-seen, unmuted running session.

Exception: a retired containerized session (the environments-containers part), which supports Delete only. The helm
refuses to record such a session as seen, so no automatic mark records it.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::opening_an_ended_or_stale_session_marks_it_seen,
test:crates/gui/farhelm-gui/src/session_list/retired_tests.rs::a_retired_row_draws_no_bell_and_no_seen_toggle, review

### R-X848T: Mark read and Mark unread by hand

Beyond the lifecycle operations, a live row's own actions menu offers the toggle, reachable there or by clicking the
status dot itself, and it sets or clears the session's seen record directly.

Exceptions: a muted row's menu hides Mark read and Mark unread (R-7CB8V), and ended-state icons do not have the live
dot's action (R-EFWC2).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::the_menu_item_follows_the_seen_state_and_sends_the_stamp_or_null,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::the_dot_toggles_once_without_opening_its_row

### R-91S3P: A manual unread on the open session sticks

The automatic rule does not immediately re-record it as seen. A window that reconnects, or an app that starts, with that
session still open has not returned to it. Output from while the app was closed or disconnected leaves it unread only if
the first session list that has the session already shows it. Output the app learns of later, when the session's host
connects for example, counts as new output.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::a_manual_unread_of_the_open_session_sticks_until_the_user_returns_or_output_arrives,
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::a_manual_unread_during_an_automatic_mark_turns_the_row_unread_once,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_app_start_leaves_a_session_marked_unread_unread,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_session_brought_back_after_an_empty_first_list_stays_unread,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_reset_rebuilds_the_list_keeps_a_listed_selection_and_shows_a_dismissable_notice,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::only_the_session_last_open_is_brought_back_until_its_row_is_judged

### R-M47XV: Automatic seen marks are best effort

This is the same best-effort exception the list-order and last-selection preference gets.

Why: a lost automatic mark costs nothing worse than a dot that is one open-and-close cycle behind, corrected by the next
successful write.

enforced_by: review

### R-7BYDX: Manual seen toggles and list clears surface failures

The manual toggle and the notification list's clear button are not best effort: a failed one surfaces to the row, or the
list, like any other operation.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/seen_tests.rs::a_refused_toggle_shows_on_the_row_until_the_next_operation

### R-311YB: Mute in the row menu

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::the_row_menu_mutes_and_the_bell_unmutes_its_session,
test:crates/gui/farhelm-gui/src/session_list/retired_tests.rs::a_retired_rows_menu_holds_delete_alone_and_says_why

### R-35QYS: The Mute submenu

**For 1 hour** ends one hour after the click. **Until tomorrow morning** ends at the next 06:00 in the muting device's
local time, including 06:00 the same day when the user mutes before then. **Until I unmute** has no deadline.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::the_row_menu_mutes_and_the_bell_unmutes_its_session,
test:crates/gui/farhelm-gui/src/session_list/marking_tests.rs::the_marked_menu_mutes_and_unmutes_only_the_eligible_rows,
review

### R-3E8M7: Mute deadlines are kept by the helm

The helm shares mutes and their changes with every client.

enforced_by: test:crates/farhelm-helm/src/session_mute.rs::startup_expires_a_due_mute_without_a_client,
test:crates/farhelm-helm/src/sessions_tests.rs::mute_route_shares_state_and_unmute_marks_seen

### R-AVVY5: Mute across lifecycle operations

enforced_by: test:crates/farhelm-helm/src/store.rs::mute_deadlines_hold_order_and_copy_with_pins, review

### R-EYMQM: Muted means seen

A muted session never shows the unseen blue.

enforced_by: review

### R-TD12M: How a muted live row is drawn

The slashed bell takes the status dot's slot at its size, with no pulse. This includes unclassified sessions and
last-known live statuses on unreachable hosts.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/blocked_tests.rs::a_muted_blocked_row_keeps_its_red_dot_with_the_bell_after_its_title,
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::compact_mute_keeps_waiting_and_ended_status_visible

### R-XNHTC: A muted ended row

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::compact_mute_keeps_waiting_and_ended_status_visible

### R-QBJXP: Where mute bells are drawn

enforced_by: review

### R-C6WDY: The mute mark's words

"18:40" is an example of the format; a deadline is written in the viewer's local time.

enforced_by: review

### R-7CB8V: Unmuting

While another action, an open question or a change to its environment holds the session, the bell keeps the status and
the mute's words (R-C6WDY) and says why it can't unmute. On a retired session it gives only the status and the mute.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_retired_bell_only_names_the_status_and_mute,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::metadata_explains_a_pending_replace_and_its_yolo_question,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::the_row_menu_mutes_and_the_bell_unmutes_its_session

### R-QCJP5: The end of a mute marks the session seen

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mute_route_shares_state_and_unmute_marks_seen,
test:crates/farhelm-helm/src/session_mute.rs::a_timed_expiry_dates_its_mark_by_the_deadline_not_the_scan

### R-A6A1B: What mute silences

enforced_by: test:crates/gui/farhelm-gui/src/sounds/rules.rs::mute_consumes_the_turn_finished_sound_only

### R-ECEWD: The last-active age

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_tests.rs::a_rows_age_shows_its_bucket_and_its_timestamp_as_hover_help,
test:crates/gui/farhelm-gui/src/session_list/age.rs::each_relative_bucket_starts_and_ends_where_it_says

### R-4WQD3: What last active means

A question left unanswered for three hours shows three hours. What an agent redraws on its own while idle (a hint, a
summary, a usage counter) does not count, nor does the startup or conversation reload of a restarted session. For a
terminal, normal sampling resumes on keyboard input, a completed non-empty paste, a question, work Farhelm recognizes on
screen or the first idle reading. A question already on the first informative sample sets the baseline without advancing
the time (R-MENA7). For a directly integrated agent, a turn or question counts even during a Restart. If startup
continues after the user answers, it leaves the question's time in place.

After a Restart, Farhelm cannot distinguish work an agent starts on its own from startup if it reads the screen only by
counting changes (R-R1Z4Y). Until the user types or the session first reads idle, such work can leave the session read,
with its old age. If the terminal stays quiet long enough to read idle during startup, or the supervisor restarts
meanwhile, the rest of startup counts. Both gaps are accepted.

Farhelm does not know when a directly integrated agent finished work or asked something while its supervisor was not
reading it (a supervisor restart, a lost connection to its host). Finished work counts from when Farhelm read it, so the
session becomes unseen. A question keeps the time saved before, so its age can be too old, and a session already marked
seen can stay so. A turn cut short in that time, by the agent exiting or breaking its protocol, keeps the time saved
before. So does work still going on when the supervisor returns, until the agent next writes something or a prompt
splits its turn, or for good if its process ends first.

enforced_by: test:crates/farhelm-supervisor/src/service/ticker.rs::startup_redraws_do_not_date_a_restarted_terminal,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_dates_the_queued_turn_but_not_the_load,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_startup_question_and_a_launch_prompt_both_count,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::dispatch_dates_a_turn_even_when_it_splits_another,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_exit_reported_at_adoption_has_no_observation_time,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_what_the_agent_does_dates_its_activity, review

### R-8V78A: One time for age and unseen

enforced_by: review

### R-Y8AEH: Age is not position

The recently-active order groups by reported status first and compares burst starts inside each group.

enforced_by: review

### R-N0SK6: The age is never the only record

The full timestamp is also available on the row.

Why: the age is a difference between two machines' clocks and only as good as they are.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/age.rs::a_present_stamp_carries_both_the_age_and_the_record

### R-3RDST: Age without a status

enforced_by: review

### R-7X9TB: When there is no activity stamp

A session with an activity stamp shows its age from that stamp. A helm predating the last-activity field sends no stamp,
and the session's creation time stands in as the displayed age, which the wire contract's reading of an absent stamp
allows (R-5T2HF). A session with neither an activity stamp nor a creation time gets no age at all, never one counted
from 1970.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/age.rs::a_missing_stamp_or_clock_produces_no_age_at_all
