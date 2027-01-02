# Notices, announcements and ntfy alerts: internals

Rules for changing the notice store, the announcement sources and ntfy alerts. Alerts have two halves that meet at one
bounded queue: a waiting policy in each host connection's refresh loop decides an alert is due, and one sender task
holds it through its grace period, applies withdrawals, quiet hours and the rate window, and sends it
(`crates/farhelm-helm/src/ntfy.rs`).

## Summary

**Notice storage and trash observations**

- R-RX7BH: A per-host trash gate serializes forwarded trash reads and Deletes across clients without holding
  session/cache or provisioning locks during the RPC.
- R-M8NNM: Before recording trash results, the registry write fence revalidates entry, connection incarnation and
  installation identity, and the SQLite transaction checks the stored binding.
- R-GT0J0: Started blocking trash work owns both gates and its changed-only fleet invalidation through commit, even if
  the HTTP reader is cancelled.
- R-1NAAH: The host session-ceiling notice follows `hosts.cache_truncated` in the same transaction as a listing
  replacement, an evicting create or an identity reset.
- R-DTNGD: The app-wide ceiling notice counts the unfiltered session list's cache scope and live-only rows, read by one
  observer on the fleet's existing invalidations.
- R-87XKZ: Notice reads skip the retired `agent_blocked` kind, which the notices table's constraint still admits.

**Announcement sources**

- R-MQ9HK: Fresh database creation records the creation build in the schema transaction; a migration leaves it absent,
  so an older database gets no false fresh-install baseline.
- R-SM5QS: The network announcement check runs beside helm serving, at startup and then every 12 hours; development
  builds skip it, and only the desktop app's own launch enables it.
- R-PA877: `FARHELM_ANNOUNCEMENTS_PATH` selects a feed filename on the same origin under strict rules; invalid values
  fall back to announcements.json (rules in detail).
- R-YJFAH: The announcement fetcher uses a 15-second timeout, capped streaming reads (256 KiB JSON, 4 KiB signature),
  HTTPS on `get.farhelm.io` and no redirects.
- R-7ABAX: A 404 on either feed file is quiet; other transport, HTTP, size, authentication or schema errors log a
  warning and leave the queue untouched.

**The waiting policy**

- R-JT5RA: Waiting alerts come from a connection-local policy over fresh accepted listings (session ID, agent ID, title,
  raw status, injected monotonic time), never from the persistent session cache.
- R-49RWM: The host loop runs its own refresh when the earliest pending spell's 3 seconds are up instead of waiting for
  the 30-second backstop poll; a refresh that observed nothing retries 3 s later.
- R-9HCZM: Each observation reads whether waiting alerts go out now from a store-cached flag updated inside each ntfy
  save and configuration import, so the refresh path never awaits the database.
- R-5NC2X: While waiting alerts are off the policy keeps no spells or baseline; the first observation after they come
  back on is a fresh baseline.
- R-KBGC5: A save that turns waiting alerts on asks every serving host to refresh at once, so the new baseline is taken
  immediately.
- R-AQNXK: Unknown does not advance a spell, a resolved non-waiting reading ends it, and removal or another agent in the
  session discards it and withdraws its alert. Discarded walks, failed cache writes and withdrawn connections are no
  evidence.
- R-3GDJY: Equal session-id suffixes on different host entries belong to separate connection-local policies.
- R-2PWDY: The policy reads the raw status before the cache's Unknown retention (identity-less hosts included), so a
  cached Waiting cannot fabricate evidence.
- R-9S7W3: Publication and enqueue are checked under the connection's status read lock after the guarded publish, so a
  retarget during publication cannot alert for the withdrawn connection.
- R-KHFA2: Waiting-policy logs (spell starts, baselines, settles, drops, sends) name session ids only, never titles.

**The sender**

- R-KH4G4: The manager owns one bounded 32-item alert queue and one sender task (shared with AppState); refresh only
  try-sends into it.
- R-69TPN: A fixed 60-second fleet window admits five attempts (failures included), drops the rest, logs once per capped
  window and carries the dropped count to the next alert; no timer sends a summary.
- R-PX0ES: Each ntfy HTTP request has a five-second timeout, no redirects and no retries; background alert sends ignore
  response bodies, and Send test may read a non-success, non-redirect response body under a small byte cap for bounded
  masked inline display (R-KWMXF).
- R-KWMXF: ntfy failure reasons carry a sanitized transport cause (URLs stripped) or an HTTP status, never including the
  topic, token or title. Send test gives advice for redirects, 401, 403, 404 and 429. Except for redirects and HTML, it
  shows a bounded, masked excerpt of the JSON error string or reply text (masking, whitespace and escaping order in
  detail). Background alert logs omit response bodies.
- R-S7GHN: Dropping the final sender handle aborts the sender task, which holds no handle back to itself or the manager.
- R-DR9YC: Test-built helms default to offline alerts and inject a loopback client only for alert tests.

**Grace period and withdrawals**

- R-PZ5XH: The grace period lives in the sender task, outside the queue: a shared `Attention` holds held alerts (one per
  session and kind, with its agent) and timed withdrawal records (list in detail).
- R-KXXRN: A connection's end withdraws only waiting alerts; a blocked alert survives a disconnect, and the reconnected
  refresh withdraws it only if it finds its session over or with another agent from a later launch.
- R-QMEWR: A connection that drops and returns while a waiting alert is in its grace period, or due and waiting its turn
  (R-Q0EM9), loses that alert for a session still waiting (accepted gap; window: settling time plus grace period plus
  any such wait).
- R-441ZS: Each queued alert carries its start: the spell's first Waiting reading, or the agent's report read before the
  blocked mark is written.
- R-30P76: On taking an alert the sender re-reads settings, drops it if withdrawn at or after its start, sends at once
  under zero grace, else holds it until now + grace. A repeat keeps the earlier due time. An alert for another agent
  counts as new.
- R-Q0EM9: The sender takes held alerts one at a time, the earliest due first. At an alert's turn (its due time, or once
  the send before it finishes) it re-reads settings (a switch turned off drops it), then applies the rate window and
  host name as for any send.
- R-898F6: Withdrawals take only the `Attention` lock, never the queue, and are remembered with their time so they also
  reach alerts still queued. Comparing with the start and the agent keeps spell and mark withdrawals off later spells
  and another agent's alert.

**Quiet hours at send time**

- R-E3BQ4: Quiet hours are decided last, at send time after any grace period; Off drops the alert before the rate
  window, so it takes no slot and adds nothing to "and N more".
- R-3NGC4: The quiet-hours local hour comes from `tzset` and `localtime_r` on the helm's machine, with `tzset` before
  each read; it is the helm machine's zone, not the viewer's.
- R-YRHMG: Alerts read the hour through one clock: the C library's in every build except the crate's own unit tests,
  where a test sets it.

**Blocked reports**

- R-AW5H3: Refuse a report if the session has another agent from a known later launch. Clean and char-bound the reason
  (refusing empty/overlong, R-ZZ53A), mark only the asking session blocked for the reporting agent without an approval
  (bumping fleet-events revision only on state change), and try-send a blocked alert when master, blocked, and topic are
  all set (detail).

## Rules

### R-RX7BH: The per-host trash gate

enforced_by:
test:crates/farhelm-helm/src/notices.rs::trash_handlers_wait_for_their_host_gate_without_blocking_other_hosts, review

### R-M8NNM: Trash results are fenced on the binding

The fence is the existing brief registry write fence.

enforced_by: test:crates/farhelm-helm/src/notices.rs::binding_checks_refuse_old_entries_and_host_removal_cascades,
test:crates/farhelm-helm/src/notices.rs::stale_incarnation_is_ignored_before_shared_observation

### R-GT0J0: Started trash work runs to commit

Successful nonempty cleanup receipts also invalidate the fleet, without resolving notices.

enforced_by:
test:crates/farhelm-helm/src/notices.rs::cancelled_observation_keeps_request_and_registry_guards_until_database_completion,
test:crates/farhelm-helm/src/notices.rs::forwarded_lists_and_delete_receipts_drive_changed_only_notices_and_errors

### R-1NAAH: The host ceiling notice

Beyond R-C3EGT (a renewed ceiling condition keeps its row and read mark): the host's notice is updated in the same
transaction that sets `hosts.cache_truncated`, whether that is a listing replacement, a create that evicts a row, or an
identity reset.

enforced_by:
test:crates/farhelm-helm/src/notices.rs::host_and_fleet_session_ceiling_notices_follow_independent_conditions,
test:crates/farhelm-helm/src/notices.rs::ceiling_migration_preserves_trash_and_backfills_a_cut_cache, review

### R-DTNGD: The app-wide ceiling notice

Beyond R-K6E7G (one app-wide notice past 500 sessions): the observer starts with the initial registry and reads the
count on the fleet's existing invalidations, deletes and host removal included.

enforced_by:
test:crates/farhelm-helm/src/notices.rs::host_and_fleet_session_ceiling_notices_follow_independent_conditions, review

### R-87XKZ: The retired blocked-agent kind

The step that introduced blocked marks deleted the `agent_blocked` notices without rebuilding the `notices` table, so
its constraint still admits the kind and a database whose version was rewound past that step can still hold one.

enforced_by: test:crates/farhelm-helm/src/notices.rs::a_leftover_blocked_agent_notice_is_skipped_by_reads

### R-MQ9HK: The creation build

The durable announcement queue and the creation build came in one schema step (helm schema 69); helms older than it
refuse the database.

enforced_by: test:crates/farhelm-helm/src/store.rs::announcement_creation_build_is_recorded_only_on_fresh_creation,
test:crates/farhelm-helm/src/store.rs::announcement_schema_upgrade_keeps_a_legacy_baseline_unknown,
test:crates/farhelm-helm/src/store.rs::open_refuses_an_unrecognized_schema_version

### R-SM5QS: When the network check runs

Beyond R-5T6FG (released helms check at startup and every 12 hours): the check is `network_announcements`; the desktop
launch asks for it through `HelmArgs::check_announcements`, so a helm a test starts never checks.

Why: so a test suite run on a release-versioned build does not reach the release origin.

enforced_by: review

### R-PA877: The feed filename

The desktop entry passes the raw `FARHELM_ANNOUNCEMENTS_PATH` value into `HelmArgs`. A filename may contain ASCII
letters, digits, dots, dashes and underscores, starts with a letter or digit, is at most 128 bytes and has no `..`.
Invalid values use the normal announcements.json on the same origin.

enforced_by: test:crates/farhelm-helm/src/network_announcements.rs::only_one_safe_filename_can_replace_the_default

### R-YJFAH: Fetcher bounds

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::transport_distinguishes_absence_redirects_and_oversized_bodies,
review

### R-7ABAX: Feed failures leave the queue alone

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::transport_distinguishes_absence_redirects_and_oversized_bodies,
test:crates/farhelm-helm/src/network_announcements.rs::unauthenticated_and_unsupported_feeds_are_refused

### R-JT5RA: A connection-local waiting policy

The helm observes fresh accepted session listings inside each host connection's refresh loop. The policy takes a small
projection of session ID, agent ID, title and raw status.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::manager_observations_settle_without_flicker_or_unknown_alerts,
test:crates/farhelm-helm/src/ntfy_tests.rs::baseline_and_new_waiting_session

### R-49RWM: The loop refreshes at the settling deadline

That refresh's observation is what sends the alert. A deadline a refresh has already passed does not wake the loop again
at once; if that refresh observed nothing (it failed or was discarded), the overdue deadline is retried three seconds
later, as a failed refresh with a hint waiting is.

Why: a session that stays waiting sends no further change hint, and the backstop poll is 30 s apart.

enforced_by:
test:crates/farhelm-helm/src/ntfy_tests.rs::a_waiting_session_is_alerted_at_its_deadline_without_another_refresh,
test:crates/farhelm-helm/src/ntfy_tests.rs::next_deadline_is_the_earliest_pending_spell_settling_time,
test:crates/farhelm-helm/src/ntfy_tests.rs::an_overdue_spell_does_not_hide_a_later_deadline, review

### R-9HCZM: The waiting flag is cached

Waiting alerts go out now when the master switch and the waiting switch are on and a topic is set. The helm store seeds
the flag when it opens and updates it inside each ntfy save's and configuration import's database call.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::the_waiting_cache_follows_saves_and_reopens,
test:crates/farhelm-proto/src/ntfy.rs::waiting_alerts_need_the_master_switch_the_waiting_switch_and_a_topic

### R-5NC2X: Off keeps no evidence

Beyond R-VVY0N (no evidence while off; turning on takes a quiet baseline): while the flag is off the policy drops every
spell and un-baselines, so nothing is consumed while alerts are off and no deadline wakes a host.

enforced_by:
test:crates/farhelm-helm/src/ntfy_tests.rs::alerts_off_keep_no_evidence_and_turning_them_on_is_a_fresh_baseline

### R-KBGC5: Turning alerts on refreshes every host

Why: a session that starts waiting after the switch must not be taken into the baseline and miss its alert.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::turning_waiting_alerts_on_refreshes_every_host_at_once

### R-AQNXK: What counts as evidence

Beyond R-EQPCR (Unknown readings add no evidence and send nothing).

The first listing of another agent starts over even if it reads Unknown. Withdraw the old agent's held alert. A wait of
the new agent is a new spell (R-5M4P1).

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::unknown_exit_and_removal,
test:crates/farhelm-helm/src/ntfy_tests.rs::manager_observations_settle_without_flicker_or_unknown_alerts, review

### R-3GDJY: Policies are per entry

enforced_by: review

### R-2PWDY: Raw status, not the display cache

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::manager_observations_settle_without_flicker_or_unknown_alerts,
review

### R-9S7W3: Publication is checked under the status lock

enforced_by: review

### R-KHFA2: Policy logs carry no titles

enforced_by: review

### R-KH4G4: One bounded queue

Beyond R-ARH86 (the fleet-wide cap; excess and full-queue alerts are dropped): the queue and the sender are the same
ones AppState uses.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::stalled_sender_queue_bound_and_timeout

### R-69TPN: The fleet rate window

Beyond R-ARH86 (five background sends per minute, no later summary): the window is fixed, counts failed sends, and logs
once per capped window.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::fleet_rate_boundary_and_count

### R-PX0ES: One bounded request per alert

Only Send test reads a refusal body, never a redirect's, up to 6 KiB under the same request timeout. A server can echo
the alert, including a session title or the agent's reason for being blocked, so background sends ignore the body
(R-C4SMG).

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::stalled_sender_queue_bound_and_timeout,
test:crates/farhelm-helm/src/ntfy_tests.rs::redirects_and_html_skip_the_body_entirely,
test:crates/farhelm-helm/src/ntfy_tests.rs::refusal_and_redirect_do_not_leak_or_retry

### R-KWMXF: Secret-free failures

Strip the request URL before formatting the transport cause. Mask the token, topic and any alert title before
truncation. Send test gives advice for redirects, 401 and 403, 404 and 429, always with the status code. Its excerpt is
the `error` string of an ntfy JSON reply, otherwise the reply's text. Consider only the first 512 characters of that
source, mask them, cut the masked text to 512 characters again (counted before escaping, since a mask can be longer than
what it hides), and then turn each run of ASCII whitespace into one space. The order matters: the byte cap leaves room
to recognize even a 4096-byte token starting at the last of those characters, and collapsing first could bring the start
of a cut-off token into view. Escape unsafe characters in background alert reasons before logging. Send test reasons,
transport causes included, go to the app unescaped because its host text escapes them (R-07RYQ), and a second pass would
escape the escapes.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::refusal_and_redirect_do_not_leak_or_retry,
test:crates/farhelm-helm/src/ntfy_tests.rs::connection_failure_is_secret_safe,
test:crates/farhelm-helm/src/ntfy_tests.rs::overlapping_secrets_are_masked_before_truncation,
test:crates/farhelm-helm/src/ntfy_tests.rs::redirects_and_html_skip_the_body_entirely,
test:crates/farhelm-helm/src/ntfy_tests.rs::json_and_plain_refusals_mask_before_collapsing_whitespace,
test:crates/farhelm-helm/src/ntfy_tests.rs::whitespace_never_pulls_a_partial_token_into_view,
test:crates/farhelm-helm/src/ntfy_tests.rs::only_the_background_log_escapes_the_masked_cause,
test:crates/gui/farhelm-gui/src/settings/tests.rs::send_test_escapes_http_and_transport_refusals_once,
test:crates/farhelm-helm/src/ntfy_tests.rs::interrupted_refusal_discards_the_partial_echo, review

### R-S7GHN: The sender's lifetime

enforced_by: review

### R-DR9YC: Offline alerts in tests

enforced_by: review

### R-PZ5XH: Where the grace period lives

Beyond R-XE5TW (the grace period follows the settling time; the rate cap applies at send time): `Attention` sits behind
a mutex the sender task shares with every `Alerts` handle. Its withdrawal records, each with a time, are:

- the user's last input or interaction per session and last switch per session and agent (`note_attention`), since the
  switch tells the helm which agent the user saw, even if the session already has another one.
- a session's spell ending or mark clearing, per session, kind and agent (`cancel_waiting` from the policy's ended
  spells after each observation, `cancel_blocked` from `attention::cleared_marks`);
- per host and kind, a host's connection ending (the end of `serve`; waiting alerts only, `cancel_host_waiting`) or its
  entry being removed (`stop_actor` or the registry reconcile, which abort its actor before `serve` can end; both kinds,
  `cancel_host`).

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::withdrawals_cancel_their_own_alerts_held_or_queued,
test:crates/farhelm-helm/src/ntfy_tests.rs::attention_since_an_alert_began_withdraws_it,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_cleared_mark_withdraws_its_held_blocked_alert,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_refresh_that_reads_a_session_no_longer_waiting_withdraws_its_alert,
test:crates/farhelm-helm/src/ntfy_tests.rs::removing_a_host_withdraws_its_held_alerts

### R-KXXRN: A disconnect withdraws only waiting alerts

Beyond R-JGNN8 (which events withdraw an alert).

Why: only waiting evidence is connection-local (the next connection's first listing is a fresh baseline, so a session
still waiting then would never end its spell); a blocked mark is durable.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::a_disconnect_withdraws_only_its_hosts_held_waiting_alerts

### R-QMEWR: The reconnect blip window

Beyond R-XE5TW (the grace period follows the settling time): the window is the accepted cost of withdrawing waiting
alerts on disconnect (R-KXXRN). The reconnect baselines the still-waiting session as already handled, so its alert is
lost. The window is the 3-second settling time plus the grace period, and longer when the alert then waits its turn
behind another send (R-Q0EM9).

enforced_by: review

### R-441ZS: An alert's start

The blocked report is read before the mark is written, so a switch to the session prompted by the mark's own push counts
as attention after the report.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::attention_before_an_alert_began_does_not_withdraw_it, review

### R-30P76: Taking an alert

A repeat for the same session, kind and agent replaces the content and keeps the earlier due time. An alert for another
agent takes the held one's place with its own start and due time.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::an_alert_is_held_until_its_grace_period_ends,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_zero_grace_period_sends_at_once,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_repeated_alert_keeps_its_due_time_and_sends_once,
test:crates/farhelm-helm/src/ntfy_tests.rs::attention_since_an_alert_began_withdraws_it

### R-Q0EM9: Sending a held alert

An alert that falls due while another is being sent stays held until its turn, so a withdrawal or a settings change made
meanwhile still applies to it.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::the_sender_sends_a_held_alert_when_it_is_due,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_wait_that_ends_during_a_slow_send_is_not_sent,
test:crates/farhelm-helm/src/ntfy_tests.rs::switching_alerts_off_during_a_slow_send_stops_the_rest,
test:crates/farhelm-helm/src/ntfy_tests.rs::alerts_due_together_are_taken_one_at_a_time, review

### R-898F6: Withdrawals never wait on the queue

Withdrawals cannot wait behind queued alerts or be lost to a full queue. They are remembered because the alert they are
meant for may still be queued: attention during the 3-second settling time comes before the alert exists, and a session
can leave Waiting between its alert's try-send and the sender taking it.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::withdrawals_cancel_their_own_alerts_held_or_queued,
test:crates/farhelm-helm/src/ntfy_tests.rs::attention_dated_in_the_past_withdraws_only_what_began_by_then, review

### R-E3BQ4: Quiet hours are decided last

Beyond R-B9485 (quiet hours are judged at send time; Off sends nothing and does not count against the cap): the decision
is in `deliver`, so an alert held across the start of quiet hours goes out quietly. `Settings::effective_priority` gives
the `Priority` header, or `None` for Off, which drops the alert before `RateWindow::admit`.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_are_decided_when_a_held_alert_is_sent,
test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_set_to_off_drop_alerts_without_using_the_rate_cap

### R-3NGC4: The helm machine's local hour

Beyond R-ZWP0Q (quiet hours use the helm machine's local time): the hour comes from `farhelm_helm::local_time`
(`crates/farhelm-helm/src/local_time.rs`), the same two C library calls the desktop app's clock times delegate to.
Calling `tzset` before each read makes a zone change count.

enforced_by: review

### R-YRHMG: One clock for the hour

In the crate's unit tests the hour is a value the test sets (`set_local_hour_for_test`), so no test depends on the
machine's zone or clock.

enforced_by: review

### R-AW5H3: Handling a blocked report

Beyond R-GXX3A (`farhelm agent notify` marks the session blocked and sends the alert when on): the mark is a row in the
`session_blocked` table. The new agent can report before the first listing that shows it. An older cached launch or one
whose number the helm only guessed doesn't justify dropping the report.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::notify_marks_the_asking_session_blocked_and_writes_no_notice,
test:crates/farhelm-helm/src/ntfy_tests.rs::blocked_alerts_follow_their_switch_and_carry_the_reason, review
