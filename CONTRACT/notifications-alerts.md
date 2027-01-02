+++
kind = "area"
scope = "Sounds and ntfy alerts: waiting and blocked alerts, settling and grace period, withdrawal evidence, quiet hours, content sanitizing and rate limits, ntfy settings form"
+++

# Sounds and ntfy alerts

This part is how Farhelm gets the user's attention: the sounds the app plays and the ntfy alerts the helm sends to reach
a user away from the screen, with their settings under **Notifications**. What a session's status means, including the
blocked mark an agent sets, is in the session-status-row part; which agents' screens Farhelm can read at all is in the
agent-integration part; the notice bell is in the notifications-notices part.

## Summary

**Sounds**

- R-5SAXR: Farhelm can play distinct sounds for waiting, new approval requests, turn finished and SSH sign-in. All
  default on except turn finished. Finishing a Restart's startup is silent, even after a directly integrated agent's
  startup question (gaps in detail).
- R-EPBN2: **Sounds** has four switches saving separate helm preferences, each row with its own play button.
- R-XJ4F9: The sound switches are helm preferences shared by every client, not per-device settings.
- R-E7RV8: Only Claude Code, Claude (Farhelm), Codex, Codex (Farhelm), Muse and Antigravity (Farhelm) report Waiting
  generally (Muse layout limits in R-WY0MX). Antigravity (TUI) reports it for workspace trust only and may show Idle
  while awaiting an answer (accepted). Only blocking forms count as Waiting.
- R-KTGQA: The open session stays quiet while its window is active.
- R-J5VZS: Initial session and approval state is silent, each host's first session list included (accepted gaps in
  detail); status sounds follow the sidebar's host selector and filters, and changing that view silently records
  statuses.
- R-2KP80: New approval requests sound regardless of the sidebar's host selector and filters.
- R-H5SGN: An SSH question chimes as soon as the app sees it, even at startup or with the user in another app,
  regardless of the selected session and its mute setting.
- R-Q0QA2: At most one cue plays for changes seen together, by priority: SSH sign-in, approval, waiting, then turn
  finished.

**Waiting alerts**

- R-5M4P1: With ntfy enabled and configured and the waiting switch on, the helm sends one alert per waiting spell, once
  the session has waited 3 seconds, then subject to the grace period (R-8XZ82; accepted gap in detail).
- R-XZV0T: A host's first successful observation after helm start or reconnect is a quiet baseline; sessions first seen
  waiting later do count.
- R-VVY0N: While waiting alerts are off the helm keeps no evidence; turning them on takes a quiet baseline, so
  already-waiting sessions alert only on their next wait.
- R-EQPCR: Unknown readings add no waiting evidence and send nothing.
- R-5TEBF: Waiting-alert detection is heuristic for agents read from their screens, with the same per-agent limits as
  the waiting sound (accepted); a directly integrated agent's protocol makes it exact.
- R-3CS6X: No ntfy alerts for Farhelm approval cards, finished turns or session-tracking notifications.

**Blocked alerts**

- R-0880Z: With Agent is blocked on too, each accepted blocked report (R-GXX3A) sends "<title> on <host> is blocked:
  <reason>" through the waiting alert's queue and rate cap; the reason is the agent's own text as R-7CNC8 bounds it,
  unfiltered, so it may name paths, commands or anything else the agent chose to say.
- R-P9EN0: Beyond R-KFV1D, an accepted blocked report (R-GXX3A) marks the session blocked whatever the ntfy switches
  say.
- R-8QPR7: The blocked reason appears only in the ntfy alert; in the app the agent explains itself in its own terminal.

**Grace period and withdrawal**

- R-8XZ82: Every alert waits a grace period (default 10 s, Off sends at once, at most 10 min) and is not sent if the
  user attends to that session meanwhile (a directly integrated agent's surface included; evidence and accepted gaps in
  detail).
- R-Q43TG: Attention counts from when the helm first observes the session waiting (the 3-second settling time included)
  or receives a blocked report before recording the mark; earlier attention does not, except that typing into a new
  shell tab before it is ready counts when it is sent (detail).
- R-JGNN8: An alert is withdrawn when what it reports ends first: wait ends or host disconnects (waiting), mark clears
  (blocked), host removed (both); a blocked alert survives a disconnect.
- R-46MDH: Only R-8XZ82's evidence about that one session counts as attention; window focus, having it open, and
  activity elsewhere in the app withdraw nothing.
- R-XE5TW: The grace period follows the 3-second settling time (a default waiting alert goes out about 13 s after the
  wait began); the rate cap applies at send time.

**What is sent, and limits**

- R-645Y8: An alert carries the sanitized session title and host display name (each capped at 200 characters) and adds
  no screen contents, prompts, command lines or other paths of its own; a waiting alert reads "<title> on <host> is
  waiting for you"; a blocked alert also carries the agent-written reason, which Farhelm does not filter (R-0880Z).
- R-B9485: Alerts use ntfy title Farhelm at the saved priority; during quiet hours (helm-local time at send) they use
  the quiet priority, or are not sent if that is Off.
- R-ARH86: At most five background sends per minute across all hosts; excess and full-queue alerts are dropped, with no
  later summary alert.
- R-C4SMG: Failed sends are logged without topic, token or title, dropped, and never retried.
- R-V779V: Sending alerts does not hold up host refreshes or terminal interaction.
- R-12B3A: Send test bypasses the background limits and waits for one send under the short timeout.
- R-P1H0N: Anyone who knows an ntfy.sh topic can read it; the user is told to keep the topic private (known gap).
- R-VKFFW: The desktop app's helm stops when its window closes, so alerts need that window open, though it may be in the
  background (known gap).

**The ntfy settings form**

- R-WDN9G: **ntfy alerts** has an off-by-default **Enable ntfy alerts**, an on-by-default waiting switch and an
  off-by-default **Agent is blocked** switch.
- R-GY219: The Session waiting sound and the ntfy waiting switch say which agents they cover, worded from what Farhelm
  can read on each built-in agent's screen or learn from a directly integrated agent's protocol. Each also says what
  happens when any agent reports that it is blocked.
- R-0FQV5: Beyond R-8XZ82, **Grace period** offers Off, 5 s, 10 s, 30 s, 1 min and 2 min (default 10 s), plus any value
  up to 10 minutes saved some other way.
- R-8BSR6: Blocked agents and ntfy alerts are one form with one Save: server URL (default `https://ntfy.sh`), topic,
  optional token, priority (default Default).
- R-ZWP0Q: **Quiet hours** is off by default: whole-hour start and end in the helm machine's local time (default 22:00
  to 07:00, half-open, may wrap past midnight), priority default Low; Save refuses a start equal to the end.
- R-FN3SH: ntfy settings are explicitly saved shared helm configuration; the token is never returned except in an
  explicit opt-in configuration export, and a server change clears it unless replaced, as the form warns before saving.
- R-YAFDH: **Send test** uses the saved configuration even while disabled, reports inline, says that success means only
  that the ntfy server accepted the test, and goes at the priority alerts would have now, naming that priority on
  success. The ntfy alerts card tells users to install the app and subscribe to the topic. A success reminds them to
  check the subscription (quiet-hours details in detail).
- R-QW9BV: A line beside Send test says when the form has unsaved changes, the saved master switch is off or both saved
  alert switches are off. Only if none applies does it warn that saved blocked alerts are on while **Ask agents to
  notify when blocked** is off.
- R-MT065: Under **Server URL**, warn if the last non-empty path segment equals the non-empty topic after trimming both
  fields. The match never blocks Save.
- R-75NAZ: An ntfy refusal keeps its reason on the form. A close still waiting for that save shows the form (R-NR1D5).
  If the closing Save sent or joined it, keep Settings open and show the form if the user waited, otherwise report the
  failure in place even during search (R-MBG7X). A reopened Settings rereads the ntfy settings from the helm.

## Rules

### R-5SAXR: The four sounds

The sounds play when a session starts waiting, when a new agent approval request arrives, when an agent goes from
running to idle (turn finished), and as an SSH sign-in chime. A restarted terminal session going idle before keyboard
input, a completed non-empty paste, new work or a question plays nothing. A restarted directly integrated agent goes
idle silently if startup finishes without a turn. This also holds if it asks a question and resumes startup after the
answer. The usual waiting sound still applies to the question (R-54KKX). Settings has the sound controls under
**Notifications**. SSH sign-in, waiting and approval default on. Turn finished defaults off.

A restart can still play the sound once if the app never saw it starting up (a running session restarted and went idle
between refreshes, or its host runs an older Farhelm), if the host's Farhelm service restarted during a terminal
session's startup, or if a terminal agent paused long enough during startup to read idle and then drew more. New work
that shows only as a changing screen (R-H041Z) can't be told from startup, so a restarted session's first stretch of it
can end without the sound. These gaps are accepted.

enforced_by: test:crates/gui/farhelm-gui/src/sounds/rules.rs::turn_finished_is_off_by_default,
test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::restart_startup_is_silent_but_work_and_waiting_still_ring,
test:crates/gui/farhelm-gui/src/sounds/rules.rs::the_preference_row_reads_unset_fields_as_the_defaults, review

### R-EPBN2: The Sounds switches

Under **Notifications**, each of the four switches saves its own helm preference (R-XJ4F9). Each row has its own play
button for hearing that sound once.

enforced_by: review

### R-XJ4F9: Sound switches are shared helm preferences

They are shared by every client of the helm rather than kept per device, like the other shared preferences in Settings.

enforced_by: test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::the_switches_follow_the_pushed_preference_row

### R-E7RV8: Which agents can trigger the waiting sound

Terminal Claude, terminal Codex and Muse report Waiting for recognized questions and approvals (R-9PXZ6, R-WY0MX).
Antigravity (Farhelm), Claude (Farhelm) and Codex (Farhelm) report Waiting while a permission question or a blocking
form waits for the user (R-CGZ9J, R-ADNGT). This includes a linked Codex subagent's permission question even while work
continues. A nonblocking form never triggers a waiting alert, even when opened (R-YC4WY).

Accepted gap: Antigravity (TUI) reports Waiting only for workspace trust (R-FN3KM). It can show Idle while waiting for
an answer to an in-conversation question, so that wait plays no waiting sound.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::waiting_alert_support_matches_the_captured_waiting_screens,
test:crates/gui/farhelm-gui/src/settings/ntfy.rs::the_waiting_switch_names_the_agents_whose_waits_are_read, review

### R-KTGQA: The open session stays quiet

While its window is active, the open session plays neither status sounds nor a sound for its own new approval requests;
the SSH sign-in chime is independent of it (R-H5SGN).

enforced_by:
test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::the_open_session_is_quiet_while_its_window_is_active,
test:crates/gui/farhelm-gui/src/sounds/rules.rs::the_quiet_session_stays_quiet

### R-J5VZS: Silent start and the sidebar's view

The session and approval state already there at startup plays no sound (an SSH question can still chime at startup,
R-H5SGN). A reset of the window (R-PT9X1) counts as a startup. A host's first successful session list after that belongs
to the same state, however long the host takes to connect: until the app has seen it, no status of that host's sessions
plays a sound. This includes a host added or an environment created while the app runs, so a session already waiting in
its first list plays no sound. A change that a later reconnect of the host brings still sounds. Changing the sidebar's
view records the statuses it reveals without sounding them.

Accepted gaps, each of which can play one sound for old news. The app can learn that a host's first list succeeded just
before it receives the statuses in it, when the list arrives while the helm is reading its collections or a session is
created there meanwhile. And a supervisor that has only just started can answer with a list before it knows its
sessions' live statuses (R-2FVZK): the first list then still shows the last known ones, and the live ones follow as a
change.

Accepted gap the other way: news can be silent too. Until that first list, a session usually shows the last status the
app knew, but a blocked report (R-ZXCRA) sent before it turns the session to Waiting without a sound. On a connected
host whose list keeps being reported as failed, that lasts until a list succeeds.

enforced_by: test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::the_start_and_a_reset_record_what_is_there_silently,
test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::a_view_change_records_the_new_views_statuses_silently,
test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::a_hosts_first_list_is_recorded_silently_and_a_reconnect_is_not,
test:crates/gui/farhelm-gui/src/sounds/owner/tests.rs::after_a_reset_an_absent_hosts_next_list_is_a_first_one_again,
test:crates/gui/farhelm-gui/src/sounds/rules.rs::a_session_of_a_host_not_listed_yet_is_recorded_silently

### R-2KP80: Approval sounds ignore the sidebar's filters

Why: approval cards are always shown.

enforced_by: test:crates/gui/farhelm-gui/src/sounds/rules.rs::approvals_ring_for_sessions_outside_the_view

### R-H5SGN: The SSH sign-in chime

This is the exception to R-J5VZS's silent start.

enforced_by:
test:crates/gui/farhelm-gui/src/sounds/rules.rs::ssh_questions_ring_once_and_disabled_questions_are_consumed, review

### R-Q0QA2: One cue at a time

The choice is among the sounds that are enabled and eligible to play.

enforced_by: test:crates/gui/farhelm-gui/src/sounds/rules.rs::priority_skips_quiet_and_disabled_events,
test:crates/gui/farhelm-gui/src/sounds/rules.rs::many_events_play_once_and_are_all_consumed

### R-5M4P1: One alert per waiting spell

**Ntfy alerts** optionally reach the user away from the screen. Once ntfy is enabled and configured in settings, with
the waiting switch on, the helm sends one alert when a session becomes waiting and remains so for 3 seconds, once per
waiting spell. Leaving and re-entering waiting starts another spell.

Accepted gap: the 3 seconds count from when the helm sees the wait. On a host whose connection a busy terminal keeps
full, the helm can see it up to about 30 seconds late, and the alert is late by as much.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::settle_flicker_and_reentry,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_waiting_session_is_alerted_at_its_deadline_without_another_refresh,
test:crates/farhelm-proto/src/ntfy.rs::waiting_alerts_need_the_master_switch_the_waiting_switch_and_a_topic

### R-XZV0T: The quiet baseline

No alert goes out for what is already waiting at the baseline. Both the baseline and the 3-second settling count only
successful observations.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::baseline_and_new_waiting_session

### R-VVY0N: Turning waiting alerts on

The first observation after waiting alerts are saved on is a quiet baseline like R-XZV0T's. Turning ntfy alerts on is
deliberately not expected to affect agents already waiting.

enforced_by:
test:crates/farhelm-helm/src/ntfy_tests.rs::alerts_off_keep_no_evidence_and_turning_them_on_is_a_fresh_baseline

### R-EQPCR: Unknown readings

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::unknown_exit_and_removal

### R-5TEBF: Waiting detection from screens is heuristic

The limits are R-E7RV8's and the agent-integration part's (R-FN3KM). A directly integrated agent's waits come from its
protocol rather than its screen, so they are exact.

Accepted gap: an agent whose waits are never read as waiting never triggers a waiting alert.

enforced_by: review

### R-3CS6X: What never sends an ntfy alert

enforced_by: review

### R-0880Z: Blocked alerts

The **Agent is blocked** switch applies on top of ntfy being enabled and configured. The alert goes out each time an
agent reports it is blocked with `farhelm agent notify`, except that a replaced agent's late report sends nothing
(R-GXX3A). Blocked alerts are a second alert kind sharing the waiting alerts' queue, sender and rate window.

The title and host name follow the waiting alert's character rules (R-645Y8). The reason is sent as the agent wrote it,
after the cleaning and the 500-character bound of R-7CNC8, not cut to the 200 characters of the title and host name.
Farhelm does not filter its content: an agent asked for one short sentence can still name a file path, a command or an
error message, and the alert carries it. The disclosures say so (R-TJ3KT).

Why: the alert is the only place the reason appears (R-8QPR7), and it is what tells a user away from the screen why the
agent stopped.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::blocked_alerts_follow_their_switch_and_carry_the_reason

### R-P9EN0: The blocked mark does not depend on ntfy

Beyond R-KFV1D (a `farhelm agent notify` report marks the session blocked): the ntfy switches have no say in that mark.
A replaced agent's late report sets no mark (R-GXX3A).

enforced_by: review

### R-8QPR7: The blocked reason

The app shows no reason anywhere else.

enforced_by: review

### R-8XZ82: The grace period

Every alert, waiting or blocked, waits out the grace period before it is sent. It is not sent if the user shows
meanwhile that they are attending to that session: switching to it in an active window once the app shows it as waiting;
typing into its terminal or clicking in it when the running program has mouse reporting on; or pressing a key, clicking
or scrolling inside it while it is open in an active window and shows as waiting. For a directly integrated agent,
sending a prompt, retracting a queued prompt, answering a permission question, answering, declining or cancelling a form
question, stopping what the surface shows (a turn, a manual compaction, a permission request, or an unanswered setting
change or conversation clear) or requesting a clear or manual compaction counts as typing into its terminal, even if the
host refuses it. A key, click or scroll inside its waiting direct-agent surface also counts. A local refusal, a context
reading or a setting change alone does not.

Accepted gaps: switching to a session during the brief window after the helm observes a wait or blocked report and
before the desktop app receives the updated row sends no switch attention signal and does not withdraw the alert;
clicking in a terminal whose program has mouse reporting off counts only through the open-and-waiting pane interaction
rule above, not as forwarded terminal input.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::an_alert_is_held_until_its_grace_period_ends,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_zero_grace_period_sends_at_once,
test:crates/farhelm-helm/src/ntfy_tests.rs::the_grace_period_saves_within_its_bound,
test:crates/farhelm-helm/src/ntfy_tests.rs::attention_keeps_a_held_alert_from_being_sent,
test:crates/gui/farhelm-gui/src/session_pane/interaction_tests.rs::acting_inside_a_waiting_open_session_tells_the_helm,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::panning_a_reply_table_counts_as_attending_to_the_session,
test:crates/farhelm-helm/src/attention.rs::only_acting_on_the_agent_counts_as_direct_attention

### R-Q43TG: When attention counts

For a waiting alert, the start is the helm's first Waiting observation of that spell (matching R-5M4P1's
observation-based settling clock and R-441ZS); for a blocked alert, it is when the helm receives the agent's report
before writing the blocked mark. Accepted gap: user attention that arrives after a remote agent begins waiting but
before the helm finishes processing the first listing that observes it does not withdraw the alert if the session stays
waiting.

Accepted gap: what the user types before a new shell is ready counts when it is sent (R-8E0C9). It can withdraw an alert
that began after they typed it, even if they have since gone to another tab or app.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::attention_since_an_alert_began_withdraws_it,
test:crates/farhelm-helm/src/ntfy_tests.rs::attention_before_an_alert_began_does_not_withdraw_it

### R-JGNN8: An alert ends with what it reports

The waiting alert is withdrawn when the session stops waiting for an answer or its host disconnects; the blocked alert
when its blocked mark clears; both kinds when the host is removed.

Why: a blocked alert survives a disconnect because the blocked mark does.

Accepted gap: a session still waiting across a disconnect does not alert for that wait; only its next wait after the
reconnect alerts.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::a_disconnect_withdraws_only_its_hosts_held_waiting_alerts,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_cleared_mark_withdraws_its_held_blocked_alert,
test:crates/farhelm-helm/src/ntfy_tests.rs::removing_a_host_withdraws_its_held_alerts,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_refresh_that_reads_a_session_no_longer_waiting_withdraws_its_alert

### R-46MDH: Only attention to that session counts

Only R-8XZ82's listed evidence about the one session counts as attention.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/interaction_tests.rs::no_interaction_signal_outside_a_waiting_session_or_an_active_window,
review

### R-XE5TW: The order of settling, grace period and rate cap

The rate cap is R-ARH86's, applied when an alert is sent, after its grace period.

enforced_by: review

### R-645Y8: What an alert says

The alert contains the session's title and the host's display name, with control and other invisible or reordering
characters (those `farhelm_proto::text::is_presentation_unsafe` names) removed and each capped at 200 Unicode
characters. The sender reads the host's display name and the saved ntfy settings when it sends the alert. A title
generated from a directory is still sent as the title. Farhelm adds no screen contents, prompts, command lines or other
paths of its own. The one other text an alert carries is a blocked alert's reason: the agent wrote it, Farhelm sends it
unfiltered, and it may contain any of those (R-0880Z).

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::titles_are_bounded_without_rewriting_their_meaning

### R-B9485: Title, priority and quiet hours

The alert's ntfy title is Farhelm and its urgency is the saved priority. Quiet hours are judged by the helm machine's
local time when the alert is sent, after its grace period; the alert then goes at the quiet-hours priority, or, with
that set to Off, is not sent and does not count against the rate cap.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_set_a_sent_alerts_priority,
test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_set_to_off_drop_alerts_without_using_the_rate_cap,
test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_are_decided_when_a_held_alert_is_sent

### R-ARH86: The rate cap

At most five background sends are attempted per minute across all hosts. The next permitted alert can mention the number
dropped by the rate cap.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::fleet_rate_boundary_and_count,
test:crates/farhelm-helm/src/ntfy_tests.rs::stalled_sender_queue_bound_and_timeout

### R-C4SMG: Failed sends

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::connection_failure_is_secret_safe,
test:crates/farhelm-helm/src/ntfy_tests.rs::refusal_and_redirect_do_not_leak_or_retry

### R-V779V: Sending never holds anything up

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::stalled_sender_queue_bound_and_timeout, review

### R-12B3A: Send test and the background limits

The limits it bypasses are the queue, the rate cap and the alert policy.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::test_send_request_shape_and_saved_secret, review

### R-P1H0N: ntfy.sh topics are readable by anyone who knows them

Known gap: alert contents are readable by anyone who knows the ntfy.sh topic.

enforced_by: review

### R-VKFFW: Alerts need the desktop app's window

Known gap: no alerts are sent while the desktop app's window is closed.

enforced_by: review

### R-WDN9G: The alert switches

Under the **Enable ntfy alerts** switch, the **Agent is waiting for an answer** switch chooses the waiting alert and is
on by default, including for settings saved before it existed; the **Agent is blocked** switch chooses the alert an
agent sends with `farhelm agent notify`.

enforced_by: test:crates/farhelm-proto/src/ntfy.rs::a_missing_waiting_switch_reads_as_on, review

### R-GY219: The waiting controls name what they cover

The wording comes from what Farhelm can read on each built-in agent's screen, or learn from a directly integrated
agent's protocol: questions and approvals for some, only the folder-trust question for others, none for the rest. Both
controls name the same agents. Any agent's report that it is blocked also rings the sound (R-ZXCRA). Its ntfy alert
follows the separate **Agent is blocked** switch (R-0880Z). Each control's help says which applies.

enforced_by: test:crates/gui/farhelm-gui/src/settings/ntfy.rs::the_waiting_switch_names_the_agents_whose_waits_are_read,
test:crates/gui/farhelm-gui/src/settings/ntfy.rs::the_filter_and_bell_explain_waits_without_ntfy,
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_waiting_sound_shows_detection_limits_and_blocked_reports

### R-0FQV5: The Grace period choices

Beyond R-8XZ82: under the alert switches, **Grace period** (Off, 5 s, 10 s, 30 s, 1 min, 2 min; default 10 s) sets how
long each alert waits for the user to attend to its session first, and a value saved some other way, up to 10 minutes,
is offered as well.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/ntfy.rs::the_grace_segments_offer_the_presets_and_any_stored_value,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_stored_grace_period_outside_the_presets_is_offered

### R-8BSR6: One form, one Save

The two cards, Blocked agents and ntfy alerts, are one form. The priority choices are Min, Low, Default, High and
Urgent.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::a_save_sends_the_whole_form_and_holds_no_token_after,
review

### R-ZWP0Q: Quiet hours

Below the alert switches, the **Quiet hours** switch has a start and an end hour (00:00 to 23:00) and a **Quiet hours
priority** (Off, Min, Low, Default, High, Urgent; default Low) that alerts get during those hours (R-B9485). The range
runs from the start hour up to, not including, the end hour. Settings saved before quiet hours existed read as off. How
the helm stores them is R-CQFTW.

enforced_by: test:crates/farhelm-proto/src/ntfy.rs::quiet_hours_cover_their_half_open_range_and_wrap_past_midnight,
test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_save_within_their_rules,
test:crates/farhelm-proto/src/ntfy.rs::missing_quiet_hours_read_as_off_and_off_round_trips

### R-FN3SH: Saving the ntfy settings, and the token

The ntfy settings are explicitly saved helm configuration, shared by every client, outside the shared preferences. The
form saves only when asked and shows the outcome; save refusals appear inline. The helm keeps the token (the JSON stored
in helm.db includes it), but no settings reply carries it, only whether one is set (`token_set`); the one exception is
an explicit opt-in configuration export with credentials included, whose bundle file holds it. The form never receives
the stored token, shows whether one exists, and allows replacing or clearing it. Changing to another server clears a
saved token unless a new one is entered; while the entered server would do that, the form says so before saving and does
not offer to keep the token by leaving the field blank.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::settings_secret_lifecycle_and_persistence,
test:crates/farhelm-helm/src/ntfy_tests.rs::token_preservation_is_limited_to_the_saved_origin,
test:crates/gui/farhelm-gui/src/settings/tests.rs::another_server_says_a_saved_token_will_be_cleared_before_saving,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_save_keeps_the_form_with_the_helms_words_until_closed

### R-YAFDH: Send test

Send test reports success or failure inline. It goes at the priority alerts would have now and says which; during quiet
hours it says they chose that priority, and when they are set to Off it still sends, at the saved priority, and says
that real alerts are silenced. The helm's side is R-SS16D.

A success says that the ntfy server accepted the test, and to check that the ntfy app is subscribed to the topic if
nothing arrived. The ntfy alerts card itself says to install the ntfy app and subscribe to the topic.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::ntfy_explains_subscriptions_beside_the_topic,
test:crates/gui/farhelm-gui/src/settings/tests.rs::quiet_hours_save_with_the_form_and_send_test_says_what_they_did,
test:crates/gui/farhelm-gui/src/settings/ntfy.rs::quiet_hours_words_and_the_test_line,
test:crates/gui/farhelm-gui/src/settings/tests.rs::send_test_sends_nothing_of_the_form_and_reports_how_it_went,
test:crates/farhelm-helm/src/ntfy_tests.rs::send_test_reports_the_priority_quiet_hours_give_it

### R-QW9BV: The line beside Send test

With unsaved changes, alerts and the test still use the saved settings. The line also shows when the saved waiting and
blocked switches are both off.

The blocked-alert line shows only when none of the other cases applies. Neither switch changes the other (R-8X42V).
Turning on **Ask agents to notify when blocked** reaches sessions started or restarted after Save (R-WZ1M0, R-ZWYMS), so
the line does not say that no blocked alert can arrive.

Why: a test that arrives proves only the server and topic.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_line_beside_send_test_says_what_the_saved_settings_send

### R-MT065: The topic in the server URL

When the server URL's last non-empty path segment matches the entered topic (after trimming whitespace), the form warns
under **Server URL** that the topic belongs in **Topic**. An empty topic gives no warning. This stays a warning because
a self-hosted server can live under a path (R-7YYNM).

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::a_topic_in_the_server_url_warns_without_blocking_save

### R-75NAZ: A refused save while Settings closes

The first visit to Notifications in a reopened Settings dialog reads the saved ntfy settings from the helm.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_save_keeps_the_form_with_the_helms_words_until_closed,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_closing_save_leaves_typing_in_checkouts,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_closing_ntfy_refusal_is_visible_during_search, review
