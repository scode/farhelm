+++
kind = "area"
scope = "Main pane: automatic selection from visit history, top row and bottom bar, Restart unavailability reasons, recovery card, empty pane and loading, unreachable-host card"
+++

# The session view

The main pane beside the session list: which session it shows and how it chooses one, the top row of actions and the
bottom details bar, the cards that stand in for a terminal, and the empty pane. What Restart itself promises is in the
sessions-restart part, what Skip session confirmations skips in the destructive-consent part, the list's rows and
filters in the session-list part, and the terminal's own behavior in the terminal parts.

## Summary

**Tabs in the session view**

- R-5H8MK: For as long as the app runs, the session view remembers each session's tab choice; it shows the main terminal
  if chosen or if the remembered tab is gone or unavailable.
- R-G7VND: The main tab is labelled **Shell** when the session is known to run Bash or Zsh, and **Agent** otherwise.
- R-7HFD2: The main terminal is available while the tab list loads; the remembered tab opens when it arrives only if the
  user has not yet pressed a key or clicked.

**Cards in place of the terminal**

- R-ZW3YM: When a reachable host reports a session has no agent terminal, the pane shows its metadata and, in the main
  tab's place (R-S4T8H), a recovery card explaining the missing terminal. It offers Restart if resumable and Replace.
  For a legacy launch or a session that selected or declared Cursor or old Grok it offers Replace with in place of
  Replace.
- R-S4T8H: While the recovery card applies, the pane never attaches the agent's terminal or direct-agent surface. The
  card takes only the main tab's place. Listed shell tabs stay usable. The main tab's hover help describes the recovery
  view without promising Restart. New terminal is unavailable and its tooltip says whether the session can run again.
  With no shell tabs listed the card shows alone, without the strip.
- R-2ASCV: An Interrupted session keeps its explanation about the reboot or update.
- R-5Z5D9: Lifecycle operations on an unreachable host are refused with a clear error and never queued (environment
  Suspend/Resume and Delete excepted).
- R-S63QS: When a session's host is unreachable, the top bar and row menu disable single-session **Stop** and **Stop and
  suspend** wherever offered. They explain that the host is offline unless a more specific environment state or an
  unresolved host lookup explains why. Other lifecycle actions and plain bulk Stop keep R-5Z5D9's rules.
- R-08DR0: A session on an unreachable host shows one calm card with cause, remedy and diagnostics, and an **Open
  Hosts** button when the remedy names an action in that host's menu in Hosts that the card doesn't offer itself. The
  button reveals that host and focuses its menu button. For an ordinary unreachable host it offers a neutral **Try now**
  that shares Retry's availability, makes one immediate connection attempt and shows its progress and any failure
  (exceptions, focus and Hosts row in detail). The session's title, directory and last-known status stay available. Show
  the delivery status of each recoverable interrupted or unconfirmed message. Offer read-only Copy for the text held
  locally in those messages and in unsent drafts. When the provider confirms a sandbox or container is gone during
  ordinary connection attempts or probes, the card and even the folded Hosts row lead with deleting that host, without a
  spinner or reconnect promise. When a remote host reads Unreachable because Farhelm is stopped or missing on it, and
  its entry is one Update accepts (R-NH767), the card says so and points to **Update** in the host's menu in Hosts, also
  without a spinner or reconnect promise. When the local host reads Unreachable because no supervisor is running on the
  computer Farhelm runs on, the card says so and tells the user to quit and reopen Farhelm, also without a spinner or
  reconnect promise. Keep confirmation and the existing priority of other remedies (detail).
- R-WHJ9X: An already-open terminal keeps its last screen and tabs dimmed and inert under the unreachable card; a
  session opened while unreachable has no terminal.
- R-58N4A: When the host returns, the open session's retained terminals retry promptly and automatically, and a session
  kept in the background retries within 30 seconds or when the user returns to it; a rebooted session still shows its
  interrupted card.
- R-48MNQ: A dropped terminal or chat stream shows the same `Session unavailable — reconnecting` card without a red
  detach banner (exceptions in detail). Show the latest disconnect or refusal reason if supplied. A host's explicit
  lasting refusal shows `Session unavailable` with the cause and applicable advice, no spinner or promise of recovery.
  Where retries apply, keep the phase, automatic recovery after repair and neutral Reconnect now button. Shell tabs keep
  their manual exception (R-2VD3M). Only a failed retry gets “Last attempt failed”. The button works during scheduled
  waits. After a brief delay during an attempt it shows why it's unavailable, keeps focus and ignores presses. A
  reported terminal input failure leaves a separate, non-red warning on its session until dismissed, the session is
  removed or the UI session ends. Name the terminal when needed and ask the user to check before sending again. Dismiss
  only reports shown. Never resend uncertain input automatically.

**The empty pane**

- R-H0KM3: When the session listing proves the fleet is empty, the main pane shows **Welcome to Farhelm**.
- R-TSY1J: The welcome pane's agent marks follow the launcher's order, with a name for each supported agent; an
  experimental agent is left out.
- R-07QD0: **Start a session** opens the same launcher as New and is unavailable whenever New is. Both stay in the Tab
  order and explain the wait.
- R-RGF7Y: **Add a remote host** and **Send feedback** open their dialogs and return focus per R-DK175 when the dialog
  closes (to the link only if it held focus); **Get started guide** opens the first-session guide.
- R-D7RP7: Before the session listing is read, the main pane shows **Loading sessions…**.
- R-17JBZ: The main pane stays blank while there are sessions but none is open, or while the listing cannot prove the
  fleet is empty.

**Which session is open**

- R-9V7NV: Changes made outside the window (command line, agents, the sessions themselves) appear in it automatically;
  agent-spawned sessions are one instance.
- R-SXBM3: Opening a session attaches to it, and opening a client counts as opening a session. Within one UI session,
  the five most recently visited direct-agent conversations, including the open one, stay attached where available.
  Returning to a connected one skips replay. Terminal visits leave the five alone. Protected work may keep more attached
  (R-CZFGC).
- R-6B2BH: Automatic selection picks the first listed session in the shared visit history (excluding one just removed),
  else the newest-created listed session, skipping sessions this window knows are being deleted (which ones in detail).
- R-FK99M: Until visit history exists, automatic choice treats a retained legacy last selection as one visit, under the
  usual listed-row and removed-session rules.
- R-M95F6: The helm keeps the 32 most recent distinct visits across resets and restarts; row clicks, quick switching,
  creation, replacement and automatic selection record visits.
- R-K4AJW: An automatic pick uses shared preferences as the helm last pushed them, without rereading, and remembers its
  result.
- R-GBEB2: Removing an unselected session leaves the pane alone; removing the last session leaves it empty.
- R-269TH: Inferring an external deletion needs a complete unfiltered reply, except for the open session: once the helm
  has answered the query naming it, a successful filtered reply that omits it and has no mark that its host's list was
  cut before reaching it means it was deleted.
- R-G9MQX: Otherwise, filtering, a capped reply, or a reply marked cut at the open session's host does not unselect an
  already-open session.
- R-ZA9CQ: Under a filter, deletion elsewhere of an open session on a host past its 500-session cap is not noticed
  through the list (accepted).
- R-H7K1G: A Replace started in the app selects its replacement if its source is still selected when it finishes;
  closing a terminal tab is not a session removal.
- R-09JCZ: Launching the app attaches its chosen session exactly as clicking it would, including when the new window
  takes the seat.
- R-ECG0P: The sidebar visibly marks the selected session's row whenever it is listed.
- R-KFDYW: A filter excluding the selected session leaves no row marked; the bottom bar names it and the main pane stays
  put (filtering is not deselecting).

**The attached terminal**

- R-0BN45: The attached client owns input and live terminal dimensions. The PTY resizes to it and keeps the last size
  when detached. An ended program's retained full-screen frame keeps its original dimensions across resizes, text size
  changes and reattachments. A smaller view scrolls to every part of it (R-7BF1B). Restart loses the frame (R-YHMHC). A
  directly integrated agent's surface has no PTY. Its shell tabs follow this rule.
- R-RSRBF: Reconnecting replays the terminal so the session looks as if the client had stayed attached, apart from
  redraws caused by dimension changes; a directly integrated agent's surface instead replays its bounded transcript
  (R-VVYHG).
- R-KXZG3: A host-side PTY terminal retains and replays its screen and a size-bounded history with room for at least
  10,000 ordinary 200-column lines. Larger lines can leave room for fewer. Ordinary resizing and text size changes
  preserve history even in hidden tabs. Keep at most 1,000,000 extra cells for resizes. Indicate when output or that cap
  displaces older content. Shell tabs keep the same guarantee. Direct-agent transcripts retain their own bound
  (R-VVYHG).

**The top row**

- R-81NFE: The top row has terminal tabs and the tunnel pill on the left and text size, Stop, Restart ▾, Replace ▾,
  Clone and Delete on the right, followed by the terminal and the details bar.
- R-3TSBX: Restart and Replace are split buttons: the main part does the ordinary action with its confirmation; the
  caret menu offers it and Restart with… or Replace with… (one more Restart entry in detail).
- R-57121: Top-row buttons are 26 pixels high; from a 650px pane every control and the tunnel pill stay fully visible
  and keyboard reachable, and only the tab strip shrinks and scrolls.
- R-C4V0D: Panes narrower than 650px may clip the top row, which never wraps.
- R-46TP5: Restart and its menu's matching entries are greyed out when the session cannot resume its conversation, with
  tooltips and accessible descriptions giving the specific reason (an independently available Restart with stays
  available: R-CTR2H). For agents without conversation reporting, point to an available Restart with… before Replace.
- R-1DHJ0: When missing capture blocks resume after a known tracking skip, Restart and Restart with… name the agent and
  the launch's cause even after reopening, without timing or a feedback invitation. A missing resume command takes
  precedence (R-46TP5). For other reporting terminal agents give normal timing while running or the ended-session
  reason, and invite feedback, subject to the persistent setup and old Grok exceptions in R-S249S and the Grok
  saved-records case below. Where Restart with… is offered without a captured conversation (R-0B625), a terminal agent's
  explanation also points to it before Replace (detail). Claude (Farhelm) suggests a new session to preserve the old
  history. Other direct agents point to Restart with… and include the listed unsaved ID when none was saved, even across
  pending or failed starts. Incompatible old Grok sessions point to Replace with where available. Give no timing for
  direct agents or incompatible old Grok sessions. Keep the feedback invitation for both as detailed below.
- R-C34JG: When missing capture blocks resume after a known tracking skip (R-1DHJ0), the supervisor gives the same cause
  as Restart, including to agents, without timing or feedback. General agent instructions keep the normal timing.
  Otherwise supervisor refusals and agent instructions match the UI's timing or old-Grok 2.x compatibility explanation
  without the feedback invitation, and refusals also its reason for an ended Grok Build 2.x session. Refusals also give
  a terminal agent's pointer to Restart with… (R-1DHJ0), except for a custom agent (detail). For a direct agent,
  refusals name the kept conversation (R-A6JEC) or a recordable unsaved one last seen before its agent host went (even
  across pending or failed starts) or read from a host of the same agent's earlier or unconfirmed launch, beside any
  saved one (R-BQ832, detail). Claude (Farhelm) omits both IDs and suggests a new session when retrying cannot help.
- R-CTR2H: An unavailable plain Restart does not hide an independently available Restart with; the menu stays available
  to inspect reasons.
- R-GG433: Replace has its own anchored danger confirmation with neutral cancellation.
- R-PWN9D: Delete is styled as the danger action and asks first in the same anchored way, even for an ended session,
  with the row prompt's consequence text (unless confirmations are skipped, within R-CR7XB's limits).
- R-RDWSH: Restart's stop confirmation is anchored under its button. The Codex (Farhelm) goal warning is a separate
  dialog (R-D5TWK). Escape cancels these top-row questions and returns focus to the terminal (an explicit exception to
  R-DK175; Cancel follows R-DK175).
- R-3VXG8: Skip session confirmations applies to the top row's Stop, Delete, Replace and Restart questions, the
  interrupted card's Replace and tab Close, with the screen's consent and existing guards (limits in R-CR7XB). Replace
  still asks for open terminal tabs, an unreliable last status or loss of an unsent draft or recovery text (R-WP6AH).
  Resuming an active or unknown goal still asks (R-HXPNJ).
- R-TB8SP: Split menus follow the shared keyboard rules: hover focuses without scrolling, arrows and Home/End move, only
  the focused enabled choice is highlighted (more in detail).

**The bottom bar**

- R-F7DP1: The bottom bar is about one tab-strip row high and shows status, session name, host, age, the branch mark
  when present, directory, command line, and (on macOS) the compact microphone picker button, in that order.
- R-TTZPZ: The bar's host icon follows the session list's rules and shows the full display name; a missing host name
  omits the host; the home directory shows as `~`.
- R-HD5JQ: Keyboard order is top row, terminal, then bottom bar; the terminal loses no height in the steady state.
- R-V7ZBZ: Clicking the top row's text size buttons or the bottom bar's directory and command fields leaves keyboard
  focus where it was on every platform. Tab still reaches them, and a control reached by Tab keeps focus (R-QTNR6).
- R-PKGSY: Conditional notices sit between top row and terminal; a stale session's status appears only in its stale
  notice, not again in the bottom bar.
- R-2RQ74: Directory and command line are muted click-to-copy buttons that ellipsize before name or host when short of
  room; a click confirms locally for about 1.5 seconds.
- R-C2K7Y: A hidden-characters copy warning opens upward from the bottom bar and stays within the window.
- R-0JFPE: Bottom-bar clipboard writes use the system clipboard and fail silently.

## Rules

### R-5H8MK: Each session's tab choice is remembered

The view remembers the selection in each session, including the choice made after a tab closes. It shows the main
terminal if the user chose it, or if the remembered tab is gone or unavailable to attach.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::reopening_a_session_focuses_the_remembered_tab_until_agent_is_chosen,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_missing_tab_falls_back_to_agent_without_erasing_the_choice,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_the_second_tab_remembers_its_predecessor_after_remount,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shell_exiting_before_the_new_tab_is_listed_remembers_the_fallback,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::another_new_terminal_after_a_discard_gives_up_the_first_shell

### R-G7VND: Shell or Agent

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shell_sessions_main_tab_names_the_shell, review

### R-7HFD2: The main terminal while the tab list loads

Beyond R-Z88Y9 (the fallback to the main terminal when a remembered shell tab cannot attach): the main terminal is
available while the tab list loads, and the remembered tab opens when the list arrives only if the user has yet to press
a key or click.

enforced_by: review

### R-ZW3YM: The recovery card

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::missing_terminal_opens_on_recovery_until_the_host_reports_one,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::a_legacy_sessions_card_offers_replace_with_in_place_of_replace,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::old_grok_recovery_explains_both_restart_refusals,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::cursor_recovery_requires_replace_with,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shell_tab_works_beside_the_recovery_card

### R-S4T8H: What the recovery card replaces

The main tab's help is the same in the strip and the all-tabs list for an agent, an experimental agent (without naming
it, R-48XTJ) and a plain shell. Its label stays (R-G7VND). The session can run again when Restart or Restart with… is
available.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_main_tab_describes_the_recovery_card_in_both_lists,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_help_checks_both_ways_to_restart,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::missing_terminal_opens_on_recovery_until_the_host_reports_one,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::a_tab_listed_beside_a_lone_card_brings_the_strip,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::a_card_beside_a_tab_mounts_no_agent_terminal_as_its_host_drops_away,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shell_tab_works_beside_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::new_terminal_is_refused_beside_the_recovery_card,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_shown_shell_tab_stays_as_the_agents_terminal_goes_and_comes_back,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_direct_agents_surface_gives_way_to_the_card_beside_its_tabs,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_the_last_tab_leaves_the_recovery_card_alone

### R-2ASCV: Interrupted sessions keep their explanation

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::an_interrupted_session_opens_on_its_card_with_no_terminal,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_host_back_with_the_session_interrupted_hands_focus_to_the_interrupted_card

### R-5Z5D9: Nothing queues for an unreachable host

Lifecycle operations against an unreachable host are refused with a clear error; nothing queues for later delivery in
v1.

Exception: environment Suspend/Resume and Delete use their provider paths, specified in the
environments-sandbox-sessions and environments-containers parts.

enforced_by: review

### R-S63QS: Stop controls on an unreachable host

Both controls need the supervisor to stop the session. If the environment is suspended, stopped, being deleted or
changing state, explain that instead. If Farhelm cannot establish host ownership or provider, explain the missing
information (R-M9ES0).

Environment Suspend, Resume and Delete still use their provider paths. For other lifecycle actions and eligible plain
bulk Stop targets (R-RY01J), the helm refuses the operation against an unreachable host (R-5Z5D9).

enforced_by: test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::offline_stop_parity, review

### R-08DR0: The unreachable-host card

A session on an unreachable host shows one calm accent card naming the cause, with the applicable remedy and smaller
diagnostics beneath it. When the remedy names an action in that host's menu in **Hosts** that the card doesn't offer
itself, **Open Hosts** opens Hosts at that host with its menu button focused. A remedy that names no such action, or a
host missing from the list, gets no **Open Hosts** button.

Its metadata (title, directory, last-known status) remains available, with the last-known status and age in exactly one
band. Use the text still held for that session on this desktop. Distinguish an unsent draft and known non-delivery from
uncertain delivery. Copy only the text. Never resend, fetch files or infer delivery from the outage. Leave out history
alone and partial answers.

**Try now** is the host menu's Retry (R-AGKEP). Both give the same reason when unavailable and handle refusals the same
way (R-KJ5VF, R-X9EF2, R-1AZV3). While the attempt runs, the host stays unreachable. Its row in **Hosts** shows the
attempt, and the button explains the wait, keeps focus and ignores presses. If the attempt fails, the card says so until
the user tries again, the host leaves Unreachable or the report clears (R-AGKEP). Leave the button out when no
supervisor runs on the helm's own machine (R-PJQMQ), when the provider has confirmed the sandbox or container gone, and
while SSH sign-in is needed.

As soon as the provider confirms the sandbox or container is gone on the ordinary connection ladder, name what's missing
and lead with how to delete that host in **Hosts**. Show this on the session card and on the Hosts row even when folded.
This applies during Connecting too. Show no spinner, make no promise of reconnection and never say the session still
runs. Delete still asks for confirmation.

Clear that advice when the evidence changes. An outage, uncertain account access or a pending create cannot establish
absence. Keep the ordinary retries and, in those uncertain cases, the ordinary retry wording and any applicable setup or
access remedy. Identity, ownership, sign-in, setup work and lifecycle states keep their existing precedence.

When SSH reached the host and its exit status shows that Farhelm is stopped or missing there (R-V5KSH), say that Farhelm
isn't running on that host and to choose **Update** from its menu in **Hosts**. Show no spinner and don't promise that
waiting will bring it back. Probing goes on, so a Farhelm started another way still reconnects by itself (R-HJNNB). Give
this advice only for an entry Update accepts (R-NH767). It stays while an Update or another request for that host is
under way. Confirmed absence (R-ER9V6) and identity, ownership, sign-in and lifecycle states come first. It starts once
the active attempts end and the host reads Unreachable. While Connecting, keep the ordinary wording.

When no supervisor is running on the computer Farhelm runs on (R-8E43S), say to quit and reopen Farhelm, with the plain
evidence line from R-PJQMQ. Show no spinner and don't promise that waiting will bring it back. Probing goes on, so a
supervisor started another way still connects by itself (R-HJNNB). This starts once the active attempts end and the host
reads Unreachable. While Connecting, keep the ordinary wording.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::open_hosts_follows_the_remedy,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::open_hosts_waits_for_the_shown_host_and_reveals_its_menu,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_changed_identitys_card_opens_host_settings,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_waiting_ssh_question_takes_the_host_settings_buttons_place,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::try_now_leaves_local_and_sign_in_remedies_alone,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_stopped_remote_supervisor_keeps_update_advice_during_update,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::try_now_shares_retry_availability,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::try_now_uses_the_host_refusal_dialog,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::offline_copy_follows_the_session_without_an_editor,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::offline_first_message_tracks_delivery_evidence,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_card_follows_missing_evidence_within_a_connection_phase,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_missing_machine_points_to_confirmed_deletion_with_details_closed,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_cards_words_name_the_cause_the_remedy_and_the_evidence,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_card_words_the_remaining_host_states,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_band_keeps_the_last_known_status_and_age_of_a_stale_session_only,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_card_speaks_of_a_running_session_only_after_a_live_status,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_refused_host_without_advice_is_said_to_be_unconnected,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_standalone_sandbox_being_deleted_says_so,
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::unavailable_environment_names_the_recipe_and_troubleshoots_the_exact_host,
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::a_cached_session_card_sends_a_failed_deletion_to_hosts

### R-WHJ9X: The terminal under the unreachable card

A terminal already open keeps its last screen and tab strip dimmed and inert beneath the card, clearly not live. A
session opened while unreachable has no terminal or tab strip.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_session_whose_host_drops_away_keeps_its_terminal_inert_under_the_card,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_session_opened_unreachable_shows_the_card_and_mounts_no_terminal,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_wheel_turn_over_the_card_leaves_the_terminal_beneath_it_alone

### R-58N4A: When the host returns

A session kept in the background (R-CZFGC) isn't told that its host is back. Its stream retries at its next attempt, at
most 30 seconds later (R-FCWQN). Returning to the session ends that wait.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::returning_to_a_parked_session_reconnects_it_at_once,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::returning_to_a_live_parked_session_reconnects_nothing,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_host_that_answers_again_reattaches_the_open_terminal_at_once,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::a_host_back_with_the_session_interrupted_hands_focus_to_the_interrupted_card

### R-48MNQ: A dropped window-helm stream

A dropped terminal or chat stream between the window and the helm uses the same card with
`Session unavailable — reconnecting` and a neutral `Reconnect now` button. Recoverable drops show no red detach banner.
While disconnected, show the reason the host or helm supplied for a disconnect or refusal. Only a failed retry gets
“Last attempt failed”. The next attempt's result replaces or clears the reason and any lasting indication together.

When the host explicitly reports that waiting cannot help (R-JARWN), show `Session unavailable` without a spinner. Lead
with the cause and give only applicable advice, including when to update Farhelm on that host or delete the session. An
unsafe folder needs intervention even while Farhelm keeps checking it. Describe actual retries without promising
success, including when an older host supplies only a reason. Where automatic retries apply, keep the retry or probe
phase visible, `Reconnect now` and automatic recovery after repair. A shell tab refused as unavailable under R-2VD3M
still waits for manual Reconnect.

A reported terminal input failure leaves a separate, non-red warning on the session even if the card never appeared. Say
what failed or might be missing and ask the user to check before sending again. Name the affected terminal when there
are several. Keep the warning through retries, reconnects, tab and session switches and view eviction. Dismiss only the
reports shown. A later failure stays visible. Removing the session or ending the UI session clears its warnings. A
dropped stream alone gives no evidence that input failed. Never resend uncertain input automatically.

While an attempt is under way, `Reconnect now` is shown unavailable and says why, keeps keyboard focus and ignores
presses. A brief delay first keeps quick attempts from flickering. It is available again during scheduled waits. This
holds for terminals and directly integrated agents alike. R-FCWQN and R-48NJ4 give the scheduled waits and how long an
attempt may take.

Exceptions: the recovery card (R-ZW3YM) takes over in the main tab's place when a reachable host reports no agent
terminal; stall decisions keep their explicit banners; and a window displaced from the seat says so in place of
everything else (the helm-connection part's one GUI at a time).

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_refused_delete_shows_the_notices_it_held,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::input_warning_survives_fast_success_and_view_eviction,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::input_warning_dismissal_covers_only_the_report_seen,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_reconnect_card_distinguishes_first_refusal_and_live_cut,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_reconnect_card_distinguishes_first_refusal_and_live_cut,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::detached_and_refused_offer_reconnect,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_reconnect_card_gives_the_last_refusals_reason,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_reconnect_card_gives_the_last_refusals_reason,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::lasting_refusal_keeps_retries_without_a_spinner,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::lasting_refusal_keeps_retries_without_a_spinner,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::reconnect_now_tracks_attempts_and_waits,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::reconnect_now_tracks_attempts_and_waits,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_page_keys_scroll_a_cut_card_from_reconnect_now,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::reconnect_now_stays_scrollable_during_a_fault_restart, review

### R-H0KM3: Welcome to Farhelm

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::an_empty_fleet_says_so_in_the_list_and_the_pane,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::only_a_complete_available_empty_listing_is_an_empty_fleet

### R-TSY1J: The welcome pane's agent marks

The launcher still offers an experimental agent (R-X7A0R); the Welcome pane does not introduce it as one of the agents
Farhelm works with.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::welcome_marks_name_the_built_in_agents_in_launcher_order

### R-07QD0: Start a session

**Start a session** opens the same launcher as New in the session list. During a pending launch or host change, both
controls stay focusable and give the wait reason in their accessible name and hover help.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::with_no_sessions_enter_opens_the_launcher_from_welcome,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::busy_start_stays_home_over_an_empty_fleet,
test:crates/gui/farhelm-gui/src/session_list/order/tests.rs::busy_new_explains_a_host_change

### R-RGF7Y: The welcome pane's links

When **Add a remote host** or **Send feedback** closes, focus returns to where it was before the dialog opened
(R-DK175)—to that link only if it held focus then.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::welcome_links_open_their_destinations_and_keep_the_users_place

### R-D7RP7: Loading sessions

enforced_by: review

### R-17JBZ: When the pane stays blank

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::only_a_complete_available_empty_listing_is_an_empty_fleet, review

### R-9V7NV: Changes made elsewhere appear on their own

Changes made outside the window by the command line, an agent or the sessions themselves (creates, renames, stops,
deletes, status transitions) appear in it automatically. Agent-spawned sessions are one instance of this general rule,
not a special case.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_removal_pushed_from_elsewhere_selects_the_next_session_whose_terminal_takes_focus,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::rows_follow_the_pushed_order_and_the_selection_follows_its_session,
review

### R-SXBM3: Opening a session attaches it

Count a visit as soon as the selected session has a direct-agent surface. This includes startup, a late row that
establishes the kind, a return to a shell tab and a retained surface waiting behind the unavailable card. Move the full
session ID (R-B37QE) to the front once per visit. Background output, routine refreshes, work settling and reconnects
never move it. This order starts empty, independent of the helm's shared visit history (R-M95F6). Nothing opens ahead of
a visit.

Visiting a sixth distinct conversation displaces the least recently visited one. Release its attachment unless it still
has protected work (R-CZFGC). This never stops the agent. Drop the retained conversation and its place on proven
removal, retirement, recovery or a known change to a terminal. An older protected conversation doesn't take a vacant
place without another visit. A reset, displacement or window close forgets the order and drops all the attachments.

Returning to a connected conversation shows the current transcript without a new connection or catch-up step. If the
first attach is still under way, it continues. A real disconnect still shows its status and follows the ordinary retry
rules, including ending a retry wait on return (R-58N4A). Without a retained view the session opens normally.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::selecting_a_session_attaches_it_and_only_it,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_recent_agent_shows_the_hidden_reply_without_replay,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::five_visits_count_the_open_agent_and_ignore_background_traffic,
review

### R-6B2BH: Automatic selection

Beyond R-0D2WF (the list preferences every client shares, which also carry the visit history): a freshly loaded client
and a client whose open session disappears use the same choice. It is the first currently listed session in the helm's
shared visit history, excluding the session just removed, else the newest-created listed session. While the history is
empty, the retained last selection counts as one visit under those same rules (R-FK99M). A filter or the listing's cap
narrows the candidates; exited sessions and sessions on disconnected hosts still count. A session does not count while
the sandbox or container it runs on (its environment, or a standalone Tensorlake sandbox) is being deleted or that
deletion waits for Retry, nor after a Delete from this window timed out, since that Delete may still finish; a later
Delete that gets any answer other than a timeout makes it count again, and so does a window reset (R-J76YW), which
forgets the timeout. If no other session is left, none is opened. This limits only the automatic choice: an open session
stays open, and the user can open any listed one.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_automatic_choice_prefers_history_then_the_last_selection_then_the_newest,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::after_a_delete_the_visit_history_beats_a_newer_session_and_an_ended_one_counts,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_timed_out_delete_keeps_its_session_from_opening_by_itself,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_refused_delete_after_a_timed_out_one_makes_the_session_count_again,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_click_opens_a_session_whose_delete_timed_out,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_reset_forgets_a_timed_out_delete,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::a_launch_beside_a_session_being_deleted_opens_nothing_by_itself,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::automatic_selection_skips_the_sessions_of_an_environment_being_deleted,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_timed_out_environment_delete_keeps_its_session_from_opening_by_itself

### R-FK99M: A legacy last selection counts as one visit

This applies to installations migrated from before visit history. Its normal selection save then records the visit.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_automatic_choice_prefers_history_then_the_last_selection_then_the_newest

### R-M95F6: The visit history

enforced_by: test:crates/farhelm-helm/src/store.rs::selection_visits_prepend_deduplicate_cap_and_persist,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_click_opens_a_session_remembers_it_and_marks_it_seen_once,
review

### R-K4AJW: Automatic picks use the pushed preferences

The helm pushes preferences together with the session changes that prompt a pick.

enforced_by: review

### R-GBEB2: Removals and the open session

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_delete_of_another_session_leaves_the_open_terminal_alone,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::removing_the_last_session_sends_focus_to_welcome

### R-269TH: Noticing that the open session was deleted elsewhere

Removal detection needs a complete, unfiltered fleet reply to infer an external deletion or host removal, with one
exception for the open session. The client's list query names it, and once the helm has answered that query it keeps the
open session in every reply while the session exists and its host's list reaches it, and marks the reply when that
host's list was cut before reaching it. So a successful, filtered reply without the open session and without that mark
means it was deleted elsewhere, and the client moves on as for any removal.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_open_session_rides_outside_a_filter_that_leaves_it_out,
test:crates/farhelm-helm/src/ui_channel_tests.rs::an_open_session_its_capped_host_cut_away_is_marked_cut_and_the_list_is_not,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::an_upload_survives_an_unanswered_query_but_not_a_proven_removal,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_late_replace_interrupts_the_filtered_sources_upload,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_late_delete_interrupts_the_filtered_sources_upload,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_selection_moves_only_once_a_complete_listing_shows_it_gone

### R-G9MQX: What does not unselect the open session

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_filter_that_hides_the_open_session_keeps_its_stream_and_reselects_its_row,
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_open_session_rides_outside_the_listing_cap

### R-ZA9CQ: A deletion past the cap goes unnoticed under a filter

Accepted gap: under a filter, a deletion elsewhere of an open session on a host past its 500-session cap is not noticed
through the list.

enforced_by: review

### R-H7K1G: Replace and tab closes

When an agent replaces the open session, it counts as deleted elsewhere (R-269TH), so the app opens a session by the
ordinary automatic choice (R-6B2BH). That is normally one visited before. It is the replacement only when that choice
lands on it, for example when no other session is listed.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::a_replace_from_the_card_holds_until_its_reply_and_opens_the_replacement,
review

### R-09JCZ: Launching the app is a deliberate act

Launching the app is itself the deliberate act the attach semantics key off. Opening the app therefore attaches its
chosen session exactly as clicking that session there would, including when the new window takes the seat from one that
held it (the helm-connection part's one GUI at a time).

enforced_by: review

### R-ECG0P: The selected row is marked

The mark makes the session the main pane is interacting with readable at a glance, rather than only from the bottom
bar's session name.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::the_open_sessions_list_item_says_it_is_selected,
review

### R-KFDYW: Filtering is not deselecting

The bottom bar's session name remains the identifier in that state, and the main pane deliberately stays put.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_filter_that_hides_the_open_session_keeps_its_stream_and_reselects_its_row

### R-0BN45: The attached client owns input and size

When the terminal still shows the ended program's full-screen display, the client sizes only its viewport. A program
that returned to the ordinary screen before it exited leaves a terminal that resizes as usual.

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::attach_replay_uses_the_requested_geometry,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::reattaching_keeps_the_final_alternate_screen_and_primary_history,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_resize_from_a_client_that_lost_a_takeover_never_reaches_the_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::typing_from_a_client_that_lost_a_takeover_never_reaches_the_terminal,
review

### R-RSRBF: Reconnecting replays the terminal

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::reattach_replays_content_scrolled_off_screen

### R-KXZG3: The scrollback floor

Count a line across its soft wraps. Blank lines count too. Padding before a wide character that wraps to the next row
does not. If shrinking the screen pushes more into history than fits, keep up to 1,000,000 surplus cells until output
scrolls again. That holds a full screen at the largest supported size. If repeated resizes push more into history, for
example when a program redraws between width changes, drop the oldest rows until the surplus fits. Show the same notice
as when new output displaces older content.

enforced_by: test:crates/farhelm-terminal-emulator/tests/history.rs::reflow_keeps_the_ordinary_line_floor,
test:crates/farhelm-supervisor/src/grid_output/tests.rs::clearing_a_blank_screen_keeps_resize_history,
test:crates/farhelm-terminal-emulator/tests/history.rs::a_full_maximum_screen_fits_above_a_full_history,
test:crates/farhelm-terminal-emulator/tests/snapshot.rs::redraws_hit_the_live_limit_before_a_full_checkpoint,
test:crates/farhelm-terminal-emulator/tests/history.rs::hidden_primary_keeps_blank_lines_until_output_scrolls,
test:crates/farhelm-terminal-emulator/tests/history.rs::a_single_long_line_retains_a_bounded_suffix, review

### R-81NFE: The top row

The typical session view has one top row: terminal tabs and the desktop tunnel pill on the left; on the right text size
(zoom out, size in points, zoom in), Stop, Restart ▾, Replace ▾, Clone and Delete. The terminal follows, with a slim
details bar below it.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_row_draws_stop_restart_replace_clone_and_delete_in_the_old_order,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::clone_and_the_split_carets_sit_in_the_old_order_with_the_old_words

### R-3TSBX: Split buttons

The main part performs the ordinary action, including its existing confirmation; the caret opens a menu offering that
action and Restart with… or Replace with…. When Restart with… is greyed because a custom agent no longer supports
resumption, the Restart menu has an entry under it that opens that agent's page in Settings.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_menus_plain_choice_asks_the_main_parts_question,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_with_choices_and_clone_open_the_launcher_and_return_focus_on_cancel,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::only_lost_resumption_adds_a_setting_to_restarts_menu,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_setting_in_restarts_menu_is_its_last_entry_and_opens_the_checkbox

### R-57121: The top row at 650 pixels

The ordinary buttons are 26 pixels high, and the row uses condensed controls when it runs short of width. Text size,
Stop, both parts of each split button, Clone, Delete and the tunnel pill remain fully visible and keyboard reachable
from a 650px main pane; only the tab strip takes the remaining width, and its tabs scroll horizontally when needed.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::every_action_is_whole_and_reachable_in_a_650_pixel_pane,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_narrowed_strip_keeps_its_tabs_reachable_at_650_pixels,
review

### R-C4V0D: Narrower panes may clip

enforced_by: review

### R-46TP5: Why Restart is unavailable

R-3XDE5 says when Restart is unavailable. Its tooltips and accessible descriptions explain the specific reason, such as
an agent type without conversation reporting, a command launch that declared no agent type or did not opt into Resume,
or a conversation not captured yet. Where Restart with… is still offered for an agent without conversation reporting
(R-0B625), the explanation points to it before Replace.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::restart_says_why_it_is_unavailable_and_sends_nothing

### R-1DHJ0: Restart's reason for a reporting agent

Claude (Farhelm) cannot resume a manually entered ID. When it has no confirmed conversation, suggest starting a new
session to keep the old history. Omit the ID and the Restart with… advice below.

For Codex (Farhelm), qualify the Restart with… advice below. Only an ID Farhelm saved for that agent on this host in
this folder can work (R-93YG7). Distinguish an unsaved ID from one the user can enter to resume.

When compatibility prevents restarting an old Grok session, explain instead that Farhelm cannot verify that Grok Build
2.x can reopen this conversation with its saved command and permissions. Point to Replace with where available and
invite feedback.

When missing capture blocks resume after a known tracking skip, explain conflicting Claude `--settings`, an unavailable
Pi or OMP reporter, or host policy disabling tracking for that agent. Give the reason also when Restart with… requires a
named conversation. Omit timing and feedback for these skips. A usable saved conversation takes precedence. A command
lacking a resume command says that instead.

Otherwise, subject to R-S249S's setup explanation, for a terminal agent that reports conversations a running session's
explanation says, naming the agent, when Restart normally becomes available for it (Codex, for instance, once the first
prompt is submitted), and an ended session's explanation says its conversation was never captured. An ended Grok Build
2.x session's says instead that Farhelm couldn't find a saved conversation to resume, because Grok can have reported the
conversation while only the check of its saved records failed. These ordinary timing and ended-session explanations
invite the user to send feedback if that is not what happened.

Where Restart with… is offered for a terminal agent without a captured conversation (R-0B625), the explanation says,
before Replace, that Restart with… in the Restart menu can reopen the conversation, using the agent's own name for its
selector (R-QD59H). This also applies after a tracking skip or a setup reason. A Command, legacy, shell or old Grok
launch gets no pointer, and neither does a custom agent whose registration is known to be deleted or to lack resumption.
While that registration is unread the pointer stays, as Restart with… does. The pointer changes neither the timing nor
whether feedback is invited.

A directly integrated agent's explanation names the agent, says Farhelm has no conversation it can resume for the
session, and says that Restart with… in the Restart menu can restart the session on a conversation named by ID, with a
launch whose agent can continue it, before saying Replace starts the session over. When no conversation was saved,
include the recordable ID last seen before the agent host went beside the Restart with… pointer whenever the supervisor
lists it. This includes an earlier run's ID when a later opening is pending or failed (R-09ZDC, R-BPTZ2). Otherwise the
explanation is the same whether the session runs or ended. It invites feedback if the user expected Restart. It claims
no timing and no capture, because the same offer stands for a run that has not reported yet, for one whose agent can
continue no conversation, where the timing never comes true, and for a session that kept an earlier run's capture, where
"never captured" is false (`crates/farhelm-supervisor/src/direct_agent`, R-A6JEC).

Why: Without evidence of a skip, Farhelm cannot tell a late report from one that will never come.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_names_why_it_is_not_offered,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::claude_restart_does_not_follow_a_changed_session,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::required_conversation_help_follows_the_current_launch,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_skipped_command_explains_both_restart_choices,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::restart_help_names_the_unsaved_conversation_as_host_text,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::the_recovery_card_names_the_unsaved_conversation,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::an_ended_grok_build_session_is_not_called_never_captured,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::restart_says_why_it_is_unavailable_and_sends_nothing,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::old_grok_restart_refusal_does_not_promise_a_callback_will_help,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_direct_agents_unavailable_restart_points_to_restart_with,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::a_direct_agents_recovery_card_points_to_restart_with_before_replace,
test:crates/gui/farhelm-gui/src/session_list/restart.rs::a_direct_agents_restart_reason_points_to_restart_with_before_replace,
review

### R-C34JG: The same timing everywhere

When 2.x compatibility prevents restarting old Grok, the supervisor and agent instructions explain the same restriction
as the UI, without a timing claim or feedback invitation.

When missing capture blocks resume after a known tracking skip (R-1DHJ0), the supervisor gives the same cause as
Restart, including to agents, without timing or feedback. General agent instructions keep the normal timing.

Otherwise, a conversation-reporting agent other than a directly integrated one uses the same timing as the UI
explanation of R-1DHJ0. For an ended Grok Build 2.x session, the supervisor's refusal gives the same reason as the UI.

Where the UI points a terminal agent to Restart with… (R-1DHJ0), the supervisor's refusal does too, before Replace,
saying that it is in the app. A custom agent's refusal leaves the pointer out, because only the helm knows whether its
registration still supports resumption. General agent instructions do not change.

A directly integrated agent's refusal states no timing. Claude (Farhelm) accepts no ID from the user. Its refusal omits
both IDs and suggests a new session when retrying cannot help. The following ID guidance applies only to agents that
accept a named conversation. When the session kept a conversation its current run cannot continue, the refusal names
that conversation (`crates/farhelm-supervisor/src/direct_agent`, R-A6JEC). When an unnamed Restart refuses over the last
conversation seen before an agent host went, it names that conversation beside the saved one, if any, for Restart with….
This includes a previous run's conversation when a later opening is pending or failed (R-BPTZ2 has the exception for a
clear). With a saved conversation, it does the same for a different, unsaved one read from the host of an earlier or
unconfirmed launch of the same agent. The refusal omits any unsaved ID Farhelm cannot record. With a saved conversation,
it says that the other cannot be recorded and names the saved one
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832). The agent instructions keep the agent's timing:
they say what normally happens, before any session exists.

Why: the same offer can stand for a run that has not reported yet and for one whose agent can continue no conversation,
where the timing never comes true.

enforced_by: test:crates/farhelm-proto/src/lib.rs::every_reporting_kind_says_when_restart_becomes_available,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::restart_explains_the_launch_policy_after_the_host_policy_changes,
test:crates/farhelm-proto/src/lib.rs::a_direct_agents_restart_refusal_names_no_timing,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restarts_carried_transcript_matches_what_it_resumes,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_named_restarts_keep_the_last_observed_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_leaves_both_conversations_for_restart_with,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_names_an_unsaved_conversation_only_when_recordable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_clear_read_from_an_earlier_launch_refuses_an_unnamed_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_old_host_in_another_conversation_refuses_only_an_unnamed_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_continues_none_refusal_names_the_kept_conversation,
review

### R-CTR2H: Restart with stays reachable

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::an_unavailable_choice_stays_in_its_menu_with_its_reason,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_direct_agents_unavailable_restart_points_to_restart_with

### R-GG433: Replace's confirmation

enforced_by: review

### R-PWN9D: Delete in the top row

Delete asks first even for a session that has ended. Skip session confirmations can skip the question (R-3VXG8), within
the limits of R-CR7XB.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_headers_delete_asks_even_with_nothing_alive_and_its_progress_replaces_the_actions

### R-RDWSH: Restart's confirmation and Escape

Escape returning focus to the terminal is an explicit exception to R-DK175 (R-M8STH); activating Cancel returns focus
where it was before the question opened (R-DK175).

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::escape_returns_to_the_terminal_and_cancel_to_the_button

### R-3VXG8: Skipped questions in the session view

Beyond R-CR7XB (what the switch skips, and what it still asks about): the session view's skipped questions are the top
row's Stop, Delete, Replace and Restart, the interrupted card's Replace, and tab Close, and each acts with the screen's
consent and the existing guards. Replace, from the top row or the card, still asks while the session has an open
terminal tab or an unreliable last status, or replacing it would strand an unsent draft or recovery text (R-WP6AH). Warn
about that loss in the same question.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::an_ended_draft_keeps_the_card_and_header_asking_even_with_skip,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_skipped_restart_question_goes_ahead_with_consent_for_the_working_agent,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::skipped_confirmations_replace_from_the_card_at_once,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::with_confirmations_skipped_the_card_still_asks_about_an_open_tab,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_header_asks_before_replacing_a_session_whose_status_is_lost,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::the_card_asks_before_replacing_a_session_whose_status_is_lost,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::with_confirmations_skipped_replace_still_asks_about_open_tabs

### R-TB8SP: Split menus and the keyboard

Split menus follow the app's shared keyboard rules: mouse or pen movement focuses the hovered choice without scrolling,
arrows and Home/End move between choices, and only the focused enabled choice has the highlight fill. Leaving the menu
keeps that focus. Escape or Tab closes the menu and returns focus to where it was before the menu opened (R-DK175), to
the caret only if it held focus then; cancelling Restart with returns focus the same way.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_caret_menu_walks_its_choices_and_escape_or_tab_returns_to_the_caret,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_caret_menus_pointer_and_arrows_move_one_fill_and_enter_runs_the_hovered_choice,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::the_with_choices_and_clone_open_the_launcher_and_return_focus_on_cancel

### R-F7DP1: The bottom bar

The branch mark is the managed-checkout branch mark. Only macOS shows the microphone picker (R-VZAZZ). It stays pinned
at full width as the directory and command line ellipsize (R-2RQ74) and follows them in Tab order (R-HD5JQ).

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_bar_draws_status_title_host_and_age_in_order_for_each_kind_of_status,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_copy_fields_follow_the_terminal_in_tab_order,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_copy_fields_give_way_before_the_title_and_host,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_checkout_mark_names_the_repository_and_explains_the_checkout

### R-TTZPZ: The host and directory in the bar

The host's name is prominent beside the session name. A missing host name omits the host rather than inventing one.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::no_host_name_draws_no_host_and_an_unplaced_host_no_mark,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::a_remote_host_is_named_in_full_and_only_the_local_host_reads_local,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_directory_folds_its_home_unless_the_fold_hides_a_character

### R-HD5JQ: Keyboard order and the terminal's height

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_copy_fields_follow_the_terminal_in_tab_order,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::cancelling_the_headers_question_gives_the_terminal_its_height_back,
review

### R-V7ZBZ: Keep typing through a size change or copy

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_text_size_press_leaves_focus_on_the_terminal,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::clicking_the_copy_fields_keeps_typing_in_the_terminal,
test:crates/gui/farhelm-gui/src/components/tests/copy_field.rs::clicking_a_copy_field_leaves_keyboard_focus_alone

### R-PKGSY: Conditional notices

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::a_stale_session_draws_no_badge_and_no_age

### R-2RQ74: Click-to-copy fields

The fields take the width their values need.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_copy_fields_give_way_before_the_title_and_host,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_copy_fields_show_name_help_and_copy_their_values

### R-C2K7Y: The hidden-characters warning

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::copying_hidden_characters_warns_upward_while_the_click_is_confirmed,
test:crates/gui/farhelm-gui/src/session_pane/details_tests.rs::the_warning_wraps_inside_a_narrow_window

### R-0JFPE: Bottom-bar clipboard writes

enforced_by: review
