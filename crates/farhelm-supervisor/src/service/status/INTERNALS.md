# Session status: internals

Rules for changing how the supervisor samples, dates and records what a session reads as: the ticker's sampling pass,
the activity throttle and its fleet-wide flush, the work-start write, and the store behind session notifications
(`crates/farhelm-supervisor/src/service/notifications.rs`, the `session_notifications` table).

## Summary

**Sampling**

- R-RBBZQ: Status classification reads sample counts, never the last-activity clock.
- R-523YG: An unrecognized screen falls back to the generic reader for that sample; after a few in a row the supervisor
  logs likely rule drift once per run, without screen content.
- R-NF1HM: The sampling pass also runs the launch harness's permission-footer reader, independently of the session's
  activity kind.

**Activity throttle**

- R-N51NF: The activity quantum bounds two costs: a durable write per session per crossing, and a fleet-wide UI wake.
- R-3YG7J: An activity advance publishes at once only with a sample that already hints, or when the session ends; every
  other advance is held and flushed with the rest once per quantum, with one hint.

**Work-start writes**

- R-WDXRG: A held session's work-start observation is saved for a later visit without allocating a key, and dropped if
  the run is replaced.
- R-PDC2B: A work start is written as soon as the lifecycle claim allows, outside the activity throttle; a failed write
  retries the same key, and a later burst replaces a pending key.
- R-Q07QQ: The work-start write holds the lifecycle claim, rechecks the published generation and updates only where id
  and generation match; no activity mutex is held across it.
- R-CW83E: Schema 17 adds the work-start column and backfills old rows from a positive `last_activity_at`, else
  `created_at`, in bounded integer arithmetic.

**Session notifications**

- R-X3CFR: The supervisor records session notifications in its own `session_notifications` table: per-session sequence,
  kind, launch generation, time, text and a nullable `resolved_at`.
- R-JPCEW: `(session, generation, kind)` is unique: resolution keeps the row, recurrence reopens it with a new sequence,
  time and text, and an unresolved duplicate is ignored (exception: a Podman cleanup failure reporting different
  containers, R-XWYAY).
- R-4WRGJ: The silent-hook kind is recorded by the capture pass's 65-second tripwire, only for agents due to report by
  their first prompt and never after an OMP reporter mismatch notice.
- R-Q5QBJ: The hook-not-added kind is recorded by the spawn, except when `FARHELM_AGENT_HOOKS` turned hooks off for that
  agent or the agent kind adds no hook.
- R-8CRM9: The Codex and Grok resume-withdrawn kind is recorded only after the withdrawal commits and only on a clean
  verdict, by the background refresh or Grok's check before a Restart.
- R-KK4K6: The OMP reporter kind is recorded when the recorded reporter is older than this build's or the installed file
  differs; a missing or unreadable file records nothing.
- R-CSH0B: Each agent's pin-corrected kind records a process pin corrected by a recorded ancestor's report; each
  correction records the consequence for Restart before adoption and stays unresolved.
- R-QCJ51: Silent-hook and hook-not-added notifications are refused when the launch's row holds a captured conversation,
  checked in the insert's own statement.
- R-WBQ3F: Each capture pass resolves the silent-hook and resume-withdrawn kinds only when the restart offer is Resume,
  including for reports admitted before startup publishes the entry; a pass with nothing resolvable for the current
  launch skips the store, and an eligible one resolves in one transaction.
- R-JZAHN: The resolve statement matches the exact captured conversation and generation on the session row.
- R-2Q321: Unresolved non-resolving kinds and earlier launches' warnings stay as history; the helm's clearing deletes
  nothing in the supervisor.
- R-JP0N2: Every supervisor start resolves all unresolved `old_terminal` rows in one update not fenced by session,
  generation or conversation.
- R-9Q1JR: `old_terminal_ended` is recorded at startup, at the converted launch's generation, for each session whose
  agent the ending of the old terminals interrupted; nothing resolves it.
- R-RZNNN: `podman_stop_failed` records a failed Podman cleanup on Stop, Restart or tab close against the launch current
  at the reap, and never resolves on conversation capture; Delete carries the warning in its reply instead (the helm's
  handling in detail).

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
falls back for that sample only. After a few such samples in a row, so that a half-drawn startup frame does not count,
the supervisor logs it once per run, without screen content, as likely rule drift.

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
anything different, however many sessions moved. So the wake is bounded per refresh while the writes are bounded per
session, and without a quantum a single busy agent would re-render every connected client on every drain.

enforced_by: review

### R-3YG7J: Holding steady drift for one flush

An advance is published at once only when the same sample already hints for its session (a status transition, a work
start, a permission change), which costs no extra refresh. That includes the sample that sees a working session go idle,
which publishes the advance the session held, and the ticker noticing that a session ended (an exit or a Stop), which no
later sample would see. Every other advance, the steady drift of a session that keeps working, is held and published
together with all other held advances in one flush per quantum, with one hint. Its costs are R-88N50 and R-XK4BD.

Why: a per-session quantum alone does not keep the wake rare at scale: with hundreds of working sessions, crossings
spread across the sampler's rotation and changed nearly every refresh, about one a second at 500 sessions
(`lore/2026-11-26-desktop-idle-cpu.md`).

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::activity_to_hold_holds_the_newest_crossing_against_the_published_value,
test:crates/farhelm-supervisor/src/service/ticker.rs::held_activity_is_published_by_the_flush_once_per_quantum,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_session_going_idle_publishes_what_it_held_while_it_worked,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_session_that_exits_publishes_what_it_held_while_it_worked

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
sequence number that only grows, a kind naming the problem, the launch generation it belongs to, the time it was
recorded, its user-facing text and a nullable `resolved_at`. The in-memory copy each session's replies read is the
session-scoped notifications cell in `crates/farhelm-supervisor/src/service/core.rs`, which keeps kind and generation so
a capture pass with nothing resolvable for the current launch skips the store.

Why: the supervisor holds the specifics the wording depends on.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::session_notifications_cap_once_per_launch_and_follow_the_session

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

Beyond R-TPNTJ (the product's silent-hook notification and its wording): the 65-second tripwire is run, and the kind
recorded, by the capture pass, only for an agent whose report is due by its first prompt
(`RestartReadiness::due_by_first_prompt`), and not for a launch already told its OMP reporter does not match. Its text
uses `AgentKind::display_name` and `RestartReadiness::clause(ToTheUser)` to name the agent and its usual timing, then
explains the loss of Resume and suggests checking `{farhelm_args}` for custom commands or sending feedback from the help
menu.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_notifies_once_unless_the_store_holds_an_identity,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_does_not_notify_for_an_agent_that_reports_after_its_reply,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_is_not_recorded_over_a_stored_identity_or_a_reporter_mismatch,
test:crates/farhelm-supervisor/src/service/notifications.rs::silent_hook_advice_follows_each_eligible_agents_restart_timing

### R-Q5QBJ: The hook-not-added kind

Beyond R-MN1BR (a launch Farhelm could not add its hook to is told so, unless the user turned hooks off): the spawn that
decided it records the kind, except when `FARHELM_AGENT_HOOKS` turned hooks off for that agent, which is the user's own
choice, and except for an agent kind that adds no hook at all.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::hook_skips_notify_except_for_the_users_own_opt_out

### R-8CRM9: The resume-withdrawn kind

Beyond R-H13YT (a withdrawn resume offer is told to the user): a Codex or Grok record whose verification withdrew the
resume offer is recorded only after the withdrawal is committed, and only on a clean verdict, not a read error. Both the
background refresh and Grok's final check before a Restart record it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_record_restoration_resolves_and_reopens_its_notification,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume

### R-KK4K6: The OMP reporter kind

Beyond R-KX083 (an OMP reporter that does not match is told to the user): the kind is recorded for an OMP launch whose
recorded reporter is older than this build's, or whose installed reporter file is there with different contents. A
missing or unreadable reporter file records nothing.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_for_a_launch_without_provenance_fails_closed,
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_with_an_unverifiable_asset_file_fails_closed, review

### R-CSH0B: The pin-corrected kinds

Beyond R-VFKDN (a corrected conversation choice is told to the user): a Claude, Codex, Grok, Muse, Antigravity or custom
agent's process pin corrected after a recorded ancestor replaces a child-first conversation (verified against the exact
record for Codex) is recorded as its own kind: `ClaudePinCorrected`, `CodexPinCorrected`, `GrokPinCorrected`,
`MusePinCorrected`, `AntigravityPinCorrected` or `CustomPinCorrected`. Each correction records the consequence for
Restart before adoption and stays unresolved, giving one notification per launch.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_corrects_ancestors_once_and_keeps_version_zero_resume,
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_ancestor_correction_is_verified_and_notified_once,
test:crates/farhelm-supervisor/src/store.rs::report_pin_correction_notification_is_atomic_and_survives_reopen, review

### R-QCJ51: No "cannot resume" over a captured conversation

Beyond R-X8YP0 (a launch that still carries a captured conversation is never told Restart cannot resume it): the
silent-hook and hook-not-added kinds are refused whenever the launch's row holds a captured conversation, and the check
is in the same statement as the insert.

Why: the single statement also closes the race between a report's commit and the tripwire.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_is_not_recorded_over_a_stored_identity_or_a_reporter_mismatch

### R-WBQ3F: Resolution follows the Resume offer

Beyond R-W6C2T (these warnings resolve when Restart can resume the launch's conversation again): each capture pass
resolves the silent-hook and resume-withdrawn kinds only when the generic restart offer is Resume, rather than merely
when a captured conversation exists, including for reports admitted before startup publishes the entry. A pass with no
unresolved resolving kind for the current launch skips the store; an eligible pass resolves with two indexed updates in
one transaction.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_late_report_resolves_silent_hook_history_across_supervisor_restart,
test:crates/farhelm-supervisor/src/service/capture.rs::notification_resolution_skips_transactions_without_eligible_history

### R-JZAHN: The resolve is fenced by the exact conversation

The resolve statement compares the exact captured conversation and generation on the session row, so an earlier Resume
observation cannot erase a later withdrawal.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::notification_resolution_guards_recurrence_without_trimming_history

### R-2Q321: The supervisor keeps notification history

Beyond R-MT19N (what clearing a notification means to the user): an unresolved non-resolving kind or an earlier launch's
warning remains history, and clearing in the helm deletes nothing in the supervisor's store; the 10-row cap ages records
out there.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::notification_resolution_guards_recurrence_without_trimming_history, review

### R-JP0N2: Every start resolves `old_terminal`

Beyond R-E26TS (every supervisor start resolves any unresolved old-terminal warning): the old-terminal kind
(`old_terminal`, `NotificationKind::OldTerminal`) is about the session rather than a launch. Every supervisor start
resolves every unresolved row of it in one update fenced by neither session, generation nor conversation
(`SessionStore::resolve_notifications_of_kind`).

enforced_by:
test:crates/farhelm/tests/e2e/old_terminals.rs::a_dead_old_agents_scoped_job_is_ended_and_the_session_restarts_in_a_host,
test:crates/farhelm/tests/e2e/old_terminals.rs::with_no_server_the_old_rows_leftovers_and_files_are_cleaned_up

### R-9Q1JR: `old_terminal_ended`

Beyond R-D9GZB (a session whose agent the upgrade ended is told so, once): `old_terminal_ended`
(`NotificationKind::OldTerminalEnded`) is recorded by the startup step in
`crates/farhelm-supervisor/src/service/core/old_terminals.rs` that ends the old terminals, at the converted launch's
generation, for each session whose agent that ending converted to interrupted. Nothing resolves it, so a later start,
which resolves `old_terminal` rows, leaves it as it is. The capture pass touches neither kind.

enforced_by:
test:crates/farhelm/tests/e2e/old_terminals.rs::a_dead_old_agents_scoped_job_is_ended_and_the_session_restarts_in_a_host

### R-RZNNN: `podman_stop_failed`

Beyond R-SH76K (resuming the conversation leaves the Podman warning in place): `podman_stop_failed`
(`NotificationKind::PodmanStopFailed`) records a failed Podman cleanup on Stop, Restart or tab close against the launch
current at the reap, and never resolves on conversation capture. Delete carries the warning in its reply instead,
because the row and its notifications go away together; the helm discards the reply's warning when it destroys the
environment.

enforced_by: test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_without_failing_stop_or_tab_close,
test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_on_restart_and_in_the_delete_reply, review
