# Session status: internals

Rules for changing how the supervisor samples, dates and records what a session reads as: the ticker's sampling pass,
the activity throttle and its fleet-wide flush, the work-start write, and the store behind session notifications
(`crates/farhelm-supervisor/src/service/notifications.rs`, the `session_notifications` table).

## Summary

**Sampling**

- R-RBBZQ: Status classification reads sample counts, never `last_activity_at`.
- R-523YG: Unrecognized screens fall back to generic reading (a resize's redraw aside, R-R1Z4Y); after consecutive
  misses, log likely rule drift once per run without screen content.
- R-NF1HM: Sampling also runs the launch harness's permission-footer reader independently of activity kind.

**Activity throttle**

- R-N51NF: The activity quantum bounds the durable writes and fleet-wide UI wakes that a session's ongoing work causes.
  The immediate publishes that R-RRR6Z names are outside that bound.
- R-3YG7J: Hold every newer activity observation. Publish it at once in the cases R-RRR6Z names, and otherwise once it
  is a quantum newer, in one flush for all sessions with one hint.

**Work-start writes**

- R-WDXRG: Save a held session's work-start observation without allocating a key; drop it if the run is replaced.
- R-PDC2B: Write work-start outside the activity throttle once lifecycle claim allows; retry failed writes on the same
  key, replacing on a later burst.
- R-Q07QQ: Work-start writes hold the lifecycle claim, fence on published id/generation, and hold no activity mutex.
- R-CW83E: Schema 17 adds the work-start column, backfilling from positive `last_activity_at` else `created_at` in
  bounded integer arithmetic.

**Session notifications**

- R-X3CFR: Store session notifications in `session_notifications` (per-session sequence, kind, generation, time, text,
  nullable IDs to copy, nullable `resolved_at`).
- R-JPCEW: `(session, generation, kind)` is unique: resolution keeps the row, recurrence reopens it, unresolved
  duplicates are ignored (Podman exception: R-XWYAY).
- R-4WRGJ: Record silent-hook notices only for resume-capable launches expected to report by first prompt (never after
  OMP mismatch; Grok ID suppresses even while pending; old-Grok timing in detail). Use R-TPNTJ's custom command advice,
  including `--settings` for Claude.
- R-Q5QBJ: Spawn records hook-not-added subject to R-QCJ51 unless `FARHELM_AGENT_HOOKS` disabled hooks or the kind adds
  none.
- R-KK4K6: Record OMP reporter notices when the launch record omits the reporter, names an older one, or the installed
  file differs. A missing or unreadable file alone records nothing.
- R-JZAHN: Resolve statements match the exact captured conversation and generation on the session row.
- R-2Q321: Unresolved non-resolving and earlier-launch warnings stay as history; helm clearing deletes nothing in
  supervisor (exceptions before any client sees them are Restart's dropped-conversation notification and all
  notifications of an undone in-place Replace, in detail).
- R-RZNNN: `podman_stop_failed` records that Podman could not confirm a container stopped, on Stop, Restart, tab close,
  or a failed Delete that keeps the session outside environment destruction (never resolving on capture). A successful
  Delete returns it in its reply instead (detail).

## Rules

### R-RBBZQ: Counts, not the clock

The persisted activity time and the status must not be conflated in this direction either: classification reads sample
counts and never `last_activity_at`.

Why: a session's real sampling period grows with the fleet, so a wall-clock window would read a working agent as idle
because the host was busy (R-XBHY2).

enforced_by:
test:crates/farhelm-supervisor/src/service/status.rs::a_session_that_changes_at_every_sample_stays_running_at_any_cadence,
review

### R-523YG: Drift is logged once

Beyond R-9PXZ6 (an unrecognized screen falls back to the generic reader): a screen with none of the reader's anchors
falls back for that sample only. One taken for a resize's redraw keeps the previous reading instead (R-XBHY2) and starts
the count below over. After a few such samples in a row, so that a half-drawn startup frame does not count, the
supervisor logs it once per run, without screen content, as likely rule drift.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::fallback_is_logged_once_after_a_streak_of_unrecognized_samples,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::unrecognized_claude_and_codex_screens_fall_back_to_change_counting

### R-NF1HM: The permission-footer reader

Beyond R-SGT28 (the status line's permission reading, advisory and best effort): the same sampling pass that takes
status samples calls the exhaustive launch-harness reader in
`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`. It is selected by the launch harness, independently of the
activity kind that chooses the status reader.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::permission_evidence_reaches_replies_and_resets_with_the_run,
review

### R-N51NF: Why activity is throttled

Two costs scale differently. A durable `UPDATE` per session per crossing would, without the quantum (R-RRR6Z), be a
write per busy session every two seconds. A fleet-wide UI wake is coalesced: the helm detects a changed session by
comparing whole serialized `SessionInfo`s, but bumps the invalidation feed at most once per host refresh that found
anything different, however many sessions moved. So the wake is bounded per refresh, and the quantum bounds the writes
of a session that keeps working. Without it a single busy agent would re-render every connected client on every drain.
An immediate publish (R-RRR6Z) is outside that bound. It usually goes with a change that causes a refresh anyway, and
adds one write.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::held_activity_is_published_by_the_flush_once_per_quantum, review

### R-3YG7J: Holding steady drift for one flush

Every observation newer than both the published and the held time is held in `held_activity_at`, even within
`ACTIVITY_STAMP_QUANTUM`. It is published at once when the same sample already hints for its session (a status change, a
work start, a permission, trust or restart-settling change), which costs no extra refresh and includes the sample that
sees a working session go idle. It is also published when the ticker notices that a session ended (an exit or a Stop),
which no later sample would see. Input that ends a restarted terminal's settling hints between samples, often before any
output, so the first sample that dates activity after it publishes as well. Everything else, the steady drift of a
session that keeps working, waits for the flush. Once per quantum the flush publishes, with one hint, the held times
that are at least a quantum newer than the published ones, and leaves smaller advances held for a later change or flush.
Its costs for sessions still working are R-88N50 and R-XK4BD.

For a directly integrated agent the ticker's direct agents pass takes the place of a screen sample. A pass that sees a
change in status (into work, a question or idle), finds the restart-settling flag cleared since the previous pass, or
reads the agent as idle, waiting, failed or exited publishes what the session holds. This covers a turn that started and
ended between two passes, a further question while it already read waiting, and a failure while the agent process stays
alive. The runtime can report an exit and the last work together, so that pass must publish the new observation even if
the ticker already checked for ended sessions. The runtime's status watch sends the change's own hint earlier, so each
of these can cost one refresh more.

Why: a per-session quantum alone does not keep the wake rare at scale: with hundreds of working sessions, crossings
spread across the sampler's rotation and changed nearly every refresh, about one a second at 500 sessions
(`lore/2026-11-26-desktop-idle-cpu.md`).

enforced_by: test:crates/farhelm-supervisor/src/service/ticker.rs::a_direct_error_publishes_held_activity_before_exit,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_direct_exit_publishes_the_last_observation_in_the_same_pass,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_prompt_on_a_real_terminal_classifies_waiting_through_the_sampler,
test:crates/farhelm-supervisor/src/service/ticker.rs::quick_turns_and_further_questions_publish_without_a_status_change,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_queued_turn_after_restart_publishes_while_still_running,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_during_restart_publishes_the_first_output_after_a_quiet_sample,
test:crates/farhelm-supervisor/src/service/ticker.rs::activity_to_hold_keeps_the_newest_observation,
test:crates/farhelm-supervisor/src/service/ticker.rs::held_activity_is_published_by_the_flush_once_per_quantum,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_session_going_idle_publishes_what_it_held_while_it_worked,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_session_that_exits_publishes_what_it_held_while_it_worked,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_live_direct_agent_s_held_activity_waits_for_the_flush_and_its_exit_publishes_it,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_direct_agent_going_idle_publishes_what_it_held_while_it_worked

### R-WDXRG: A held session's work start waits

When the session is held by a lifecycle operation, the ticker saves the observation for a later visit without allocating
a key, so it can keep sampling other sessions, and drops that observation if the run is replaced.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::busy_lifecycle_claim_defers_the_work_start_instead_of_waiting,
test:crates/farhelm-supervisor/src/service/ticker.rs::stale_generation_work_observations_are_discarded_before_allocation

### R-PDC2B: When a work start is written

A start writes as soon as it can take the lifecycle claim, outside the last-activity minute throttle. A failed write
keeps the exact key and retries it on later visits. A later proven burst replaces an older pending key.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::work_start_retry_reuses_the_key_and_a_new_burst_supersedes_it,
test:crates/farhelm-supervisor/src/service/ticker.rs::busy_lifecycle_claim_defers_the_work_start_instead_of_waiting

### R-Q07QQ: The work-start write is fenced

The write holds the session lifecycle claim, checks that the sampled entry is still the published generation, and
updates SQLite only where id and generation both match. No activity mutex is held across that write.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::stale_generation_work_observations_are_discarded_before_allocation,
review

### R-CW83E: The schema-17 backfill

Schema 17 adds the authoritative supervisor column `last_work_started_at` and backfills schema-16 rows from a positive
`last_activity_at`, otherwise `created_at`, with bounded integer arithmetic so SQLite cannot promote an overflow to
REAL. It stays live for any upgrade from schema 16.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_16_rows_seed_bounded_integer_work_start_keys

### R-X3CFR: The notification table

The supervisor records session notifications because it holds the specifics their wording depends on (which agent, which
reporter, why a hook was not added), in a `session_notifications` table of its own database. Each row has a per-session
sequence number, higher than any the session's other rows hold when it is recorded or reopened (a withdrawn row's number
can be used again, R-2Q321), a kind naming the problem, the launch generation it belongs to, the time it was recorded,
its user-facing text, the IDs that text names for Copy (null when none and on rows last written before schema 46), and a
nullable `resolved_at`. The in-memory copy each session's replies read is the session-scoped notifications cell in
`crates/farhelm-supervisor/src/service/core.rs`, which keeps kind and generation so a capture pass with nothing
resolvable for the current launch skips the store.

Why: the supervisor holds the specifics the wording depends on.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::session_notifications_cap_once_per_launch_and_follow_the_session,
test:crates/farhelm-supervisor/src/store.rs::notification_ids_follow_the_warning_across_refresh_and_reopen

### R-JPCEW: One row per launch and kind

Beyond R-7SHMM (one notification per problem per launch; a resolved problem that returns reopens):
`(session, generation, kind)` is unique. Resolution retains that row; recurrence reopens it with a new sequence, time
and text and clears `resolved_at`. An unresolved duplicate stays ignored. This survives a supervisor restart with no
separate latch.

Exception: a Podman cleanup failure that reports different containers updates its launch's warning with a new sequence
(R-XWYAY).

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::notification_resolution_guards_recurrence_without_trimming_history,
test:crates/farhelm-supervisor/src/store.rs::session_notifications_cap_once_per_launch_and_follow_the_session

### R-4WRGJ: The silent-hook kind

The capture pass logs the 65-second diagnostic under R-JWRWJ. It records a silent-hook notification only for launches
with a resume command (R-QCJFR) whose agent's report is due by its first prompt
(`RestartReadiness::due_by_first_prompt`). It skips a launch already told its OMP reporter does not match. The text
(R-TPNTJ) uses `AgentKind::display_name` and `RestartReadiness::clause(ToTheUser)` to name the agent and its usual
timing, except for old Grok. That launch still names old Grok and the first prompt. A missing report prevents Resume
even if the saved command also prevents it. Grok Build 2.x distinguishes the ID from the saved records (R-S249S). The
warning suggests checking `{farhelm_args}` for custom commands that take hook arguments. For Claude it also suggests
checking that the command does not pass its own `--settings`. In other cases the warning suggests sending feedback from
the help menu.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_notifies_once_unless_the_store_holds_an_identity,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_does_not_notify_for_an_agent_that_reports_after_its_reply,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_is_not_recorded_over_a_stored_identity_or_a_reporter_mismatch,
test:crates/farhelm-supervisor/src/service/notifications.rs::silent_hook_advice_follows_each_eligible_agents_restart_timing

### R-Q5QBJ: The hook-not-added kind

The spawn that could not add the hook records the notification (R-MN1BR), subject to R-QCJ51. The user's own choice to
turn hooks off with `FARHELM_AGENT_HOOKS` never notifies, nor does an agent kind that adds no hook at all.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::hook_skips_notify_except_for_the_users_own_opt_out

### R-KK4K6: The OMP reporter kind

Beyond R-KX083, record this kind for an OMP launch with no recorded reporter, one whose recorded reporter is older than
this build's, or one whose installed reporter file has different contents. Without a record, the notice says that
Farhelm cannot verify the reporter and names no version. For a launch recorded with this build's reporter, a missing or
unreadable reporter file records nothing.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_for_a_launch_without_provenance_fails_closed,
test:crates/farhelm-supervisor/src/service/core.rs::omp_recorded_older_reporter_warns_once_per_launch,
test:crates/farhelm-supervisor/src/service/core.rs::omp_reports_from_a_launch_found_after_a_restore_are_refused_and_notify,
test:crates/farhelm-supervisor/src/service/notifications.rs::unverified_omp_reporter_advice_depends_on_the_saved_conversation,
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_with_an_unverifiable_asset_file_fails_closed, review

### R-JZAHN: The resolve is fenced by the exact conversation

The resolve statement compares the exact captured conversation and generation on the session row, so an earlier Resume
observation cannot erase a later withdrawal.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::notification_resolution_guards_recurrence_without_trimming_history

### R-2Q321: The supervisor keeps notification history

Beyond R-MT19N (what clearing a notification means to the user): an unresolved non-resolving kind or an earlier launch's
warning remains history, and clearing in the helm deletes nothing in the supervisor's store; the 10-row cap ages records
out there.

Exception: Restart stores the dropped-conversation notification (R-NEB0H) before it launches anything, so that a
supervisor stopped during the relaunch has already saved it. When a definitive failure puts the conversation back,
Restart deletes that row again. The session is off the map from before the notification is stored until the failure is
known, so no client is shown it.

An in-place Replace stores the notification about the old conversation with its launch. Undo deletes every notification
of that launch. Loading a session's notifications changes nothing if one belongs to a launch later than the one
published before the read. Otherwise a client could see a withdrawn notification or miss one the undo put back.

enforced_by:
test:crates/farhelm-supervisor/src/service/notifications.rs::a_reload_paused_across_undo_keeps_all_ten_earlier_notifications,
test:crates/farhelm-supervisor/src/service/notifications.rs::a_reload_paused_across_rename_still_shows_the_warning,
test:crates/farhelm-supervisor/src/store.rs::notification_resolution_guards_recurrence_without_trimming_history,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_fresh_start_that_fails_before_spawning_keeps_the_old_capture,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_client_that_disconnects_still_gets_the_dropped_conversations_notice,
review

### R-RZNNN: `podman_stop_failed`

Beyond R-SH76K (resuming the conversation leaves the Podman warning in place): `podman_stop_failed`
(`NotificationKind::PodmanStopFailed`) records that Podman could not confirm a container stopped (a removal that failed
after a confirmed stop is only logged, R-S3YVB) on Stop, Restart, tab close, or a failed Delete that keeps the session
outside environment destruction. It applies to the launch current at the reap and never resolves on conversation
capture. A successful Delete carries the warning in its reply instead, because the row and its notifications go away
together. A failed Delete also carries it in its failure message. The helm discards the reply's warning when it destroys
the environment.

enforced_by: test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_without_failing_stop_or_tab_close,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_delete_keeps_the_container_warning,
test:crates/farhelm-supervisor/src/service/teardown.rs::failed_delete_preserves_the_podman_warning,
test:crates/farhelm-supervisor/src/service/teardown.rs::failed_live_cleanup_keeps_the_podman_warning,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_on_restart_and_in_the_delete_reply,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_on_a_direct_agents_restart, review
