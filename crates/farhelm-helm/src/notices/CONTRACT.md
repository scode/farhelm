+++
summary = "App-wide messages and alerts: persistent condition notices (stable keys, read/resolved, trash failures by incarnation, session ceiling, login PATH), the durable announcement queue (release table, signed feed v1), and ntfy alerts (connection-local waiting policy, grace and withdrawals, one bounded fleet queue, quiet hours, blocked alerts, write-only settings)."
depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/store","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/ntfy"]
wire_depends = ["crates/farhelm-supervisor/src/checkouts/trash"]
implements = ["notifications-alerts","notifications-notices","feedback-announcements-help","checkouts-trash","sessions-delete","security","agent-integration","agent-cli-core"]
implements_rules = ["R-5ET5A","R-PHXYW","R-FYHV7","R-6Y7V6","R-AJ1SR","R-19PR4","R-0Z07M","R-6ZWQB","R-RY0KN","R-S3ZQR","R-W9PAV","R-Z6GFB","R-CC2S1"]

[[owns]]
path = "crates/farhelm-helm/src/announcements.rs"
tag = "move"
reason = "announcement queue"

[[owns]]
path = "crates/farhelm-helm/src/network_announcements.rs"
tag = "move"
reason = "signed network announcement import"

[[owns]]
path = "crates/farhelm-helm/src/notices.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-helm/src/ntfy_tests.rs"
tag = "move"
reason = "(from ntfy) ntfy tests"

[[owns]]
path = "crates/farhelm-helm/src/ntfy.rs"
tag = "move"
reason = "(from ntfy) ntfy alerts"

[[owns]]
path = "crates/farhelm-helm/src/release_announcements.json"
tag = "move"
reason = "compiled release announcement table"

[[owns]]
path = "crates/farhelm-helm/src/release_announcements.rs"
tag = "move"
reason = "compiled release announcement producer"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "three consumer surfaces in one module (condition notices, the announcement queue and feed format, the ntfy settings routes), about 28 rules; splitting them is a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "28 rule summaries come to 4.8 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "The alert queue, waiting policy, announcement feed and HTTP diagnostic rules share this module."

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "38 rule summaries come to 6.5 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Notices, announcements and ntfy alerts

What the GUI, the rest of the helm and the release tooling may rely on from the helm's app-wide messages: the condition
notices behind the rail's bell (`crates/farhelm-helm/src/notices.rs`), the announcement queue and its two producers
(`crates/farhelm-helm/src/announcements.rs`, `crates/farhelm-helm/src/release_announcements.rs`,
`crates/farhelm-helm/src/network_announcements.rs`), and the stored ntfy settings with their routes
(`crates/farhelm-helm/src/ntfy.rs`). The user-visible promises are in the notifications-notices, notifications-alerts
and feedback-announcements-help parts; the waiting policy and the sender are in this module's INTERNALS.

## Summary

**Condition notices**

- R-JHPB3: The helm keeps non-session condition notices in one table: a never-reused integer ID, a condition key per
  kind and optional host, first raise time, read and resolved flags and a tagged content snapshot; removing a host
  deletes its notices.
- R-KFETC: A repeated trash failure updates its reason and time but keeps its notice ID, raise time and read state;
  unknown disk usage keeps the last known size.
- R-N9SX3: Only a capable host's successful listing resolves trash notices, and only for IDs absent from its checkouts
  and diagnostics, and a host-wide diagnostic prevents all resolution from that listing; a queued Retry, an old host's
  listing, unreachability and cleanup receipts resolve nothing.
- R-DEVQF: Resolving a notice also marks it read, so reopening retained history never re-alerts it.
- R-068V0: Save each Delete or Replace cleanup notice once per host and session, best effort, whoever asked and however
  the reply went. Wake the feed on insert, preserve the original notice and read state on repeat, and include the saved
  ID in a timely app reply. A saved cleanup notice also keeps the session's title and the left-behind folder paths it
  could keep, when known. Past the helm's reply deadline, also save why a Delete or Replace, or the app's plain Stop,
  Restart, Rename, ordinary create, tab open or tab close, failed or could not be confirmed (a whole-environment Delete
  follows R-3575J), and any tabs a late plain Stop could not close or check. Keep these problems separate from cleanup
  notices. A newer problem for the same host, session and action replaces the old one with a fresh unread ID. Each
  create attempt gets its own entry, as does each tab's close. Keep agent and app Replace problems separate. A timely
  failure adds nothing to the notice history, except an agent's Replace that leaves or may leave both sessions
  (R-5ET5A).
- R-T383X: Marking a notice about a finished event read also resolves it. This covers Delete and Replace cleanup
  notices, any late failure, unconfirmed outcome or unclosed-tab notice saved under R-068V0, a late whole-environment
  Delete that failed, and an agent's environment launch that failed with nobody waiting.
- R-PWMJ4: For a failed agent environment launch with nobody waiting (R-6Y7V6), save one app-wide notice per launch
  (best effort). For a container, keep its host's name as it was at launch. Wake the notices feed on success and log a
  failed save.
- R-359X4: Historical login PATH notices remain readable with a fixed message. The helm stores no PATH values or failure
  details in them and never creates a new one.
- R-GFYXA: `GET /api/notices` returns history newest first; `POST /api/notices/marks` needs an explicit action and exact
  IDs, and deletes only resolved rows.
- R-WBM3M: A failure to save trash observations keeps the host's listing and returns a separate optional `notice_error`;
  it never fabricates a trash issue or hides archives.

**Announcements**

- R-2QSFJ: Enqueueing an announcement is atomic and idempotent by ID, even after dismissal, and never replaces the
  original content; pending entries sort by insertion, history by shown time.
- R-6EZS5: `GET /api/announcements` reads pending and history in one snapshot; `POST /api/announcements/shown`
  timestamps only the listed pending IDs, atomically.
- R-QC0T4: Only a producer interprets versions or supplies release-notes links (stable entries link to their notes,
  prereleases omit it); the queue, routes and consumers carry display-ready content and know nothing about releases.
- R-6FGS2: The nullable shared `check_announcements` preference defaults to enabled and is sampled before each feed
  request and again before admitting its result.
- R-DB2F5: The v1 announcement feed is `version: 1` plus an `announcements` array with a fixed entry field set; an entry
  field the schema does not name is a schema error (fields and targeting in detail).
- R-SZ0HK: The feed is verified against the release key ring with the trusted comment `farhelm announcements` before any
  JSON is parsed.
- R-FQ1QG: The feed signature binds the bytes and the signing purpose but not the filename or freshness; the resulting
  replay risk is accepted.
- R-809DX: There is one app-wide announcement notice: a network enqueue that inserts entries replaces it with a fresh
  unread row, and a dismissal that empties the pending queue resolves it.

**ntfy settings**

- R-QC9C7: Protected `GET`/`PUT /api/ntfy-alerts` read and save an ntfy singleton of their own, not the shared
  preferences.
- R-HFHJS: A save keeps an omitted or null token only for the same server origin, clears it on an origin change or an
  empty token, and replaces it with a non-empty one, judged against the stored settings atomically.
- R-8FS5D: ntfy URL, topic and token validation, malformed JSON included, uses fixed refusals, so no decoder diagnostic
  can echo secret input.
- R-7YYNM: Save trims surrounding whitespace from the ntfy server URL and topic. Server URLs are http(s), at most 2048
  bytes, without credentials, query or fragment. Topics follow ntfy's 64-character grammar and may be empty only with
  alerts disabled. Tokens are at most 4096 visible ASCII bytes.
- R-DGH04: `grace_period_secs` is a `u32` in the ntfy singleton: 10 when absent, kept when a save omits it, refused
  above 600 with a fixed message.
- R-CQFTW: Quiet hours are stored in the ntfy singleton; absent, they read as off, 22:00 to 07:00 at Low; a save that
  omits them keeps them.
- R-4HTJ2: Every ntfy save refuses a quiet-hours hour above 23 or a start equal to the end, with fixed messages, whether
  or not quiet hours are on.
- R-8FHWR: Whether agents are asked to report being blocked is a separate optional setting in the ntfy singleton;
  absent, it reads as `enabled && notify_blocked`.
- R-T62T2: A save that omits `ask_agents_when_blocked` keeps the stored value; the desktop form always sends it, so its
  first save stores the implied choice.
- R-8X42V: The blocked-agent instruction sent on every create and Restart follows `ask_agents_when_blocked` alone,
  independently of ntfy.
- R-SS16D: `POST /api/ntfy-alerts/test` sends with the saved settings even while disabled, bypassing queue, policy and
  cap, at the priority alerts would have now; quiet hours set to Off do not stop it.

## Rules

### R-JHPB3: One table of condition notices

The notices are shared by every client. Host removal cascades: it deletes that host's notices.

enforced_by: test:crates/farhelm-helm/src/notices.rs::marks_only_affect_supplied_ids_and_cleared_ids_are_never_reused,
test:crates/farhelm-helm/src/notices.rs::binding_checks_refuse_old_entries_and_host_removal_cascades, review

### R-KFETC: A repeated trash failure keeps its identity

Beyond R-20W3N (the bell's trash failure notice and what it shows): a repeated trash failure updates its reason and time
without changing its notice ID, raise time or read state. Unknown disk usage preserves the last known size in the
notice.

enforced_by:
test:crates/farhelm-helm/src/notices.rs::repeated_failures_preserve_identity_read_state_and_known_size_across_reopen

### R-N9SX3: What resolves a trash notice

Beyond R-C5M3Z (Retry acceptance alone never resolves a cleanup notice): a capable successful listing resolves only the
notice IDs absent from both its checkouts and its diagnostic IDs, and a host-wide diagnostic (an issue with an empty ID)
prevents resolution. A queued Retry, an old host's listing, unreachability and a cleanup receipt establish no
resolution.

enforced_by:
test:crates/farhelm-helm/src/notices.rs::only_capable_authoritative_absence_resolves_and_reopens_without_realerting,
review

### R-DEVQF: Resolved means read

enforced_by:
test:crates/farhelm-helm/src/notices.rs::only_capable_authoritative_absence_resolves_and_reopens_without_realerting

### R-068V0: Notices of a session action's outcome

Beyond R-74JV4 and R-CP3RF: the helm saves the cleanup notice of every Delete and Replace under the host and the
session's ID, and wakes the notices feed after committing it. A second observation of the same outcome keeps the first
notice and its read state. A timely reply to the app also carries the saved notice's ID, so that dismissing the inline
notice can mark it read. Saving is best effort (R-TD4PH). If the reply deadline expires, the helm also saves the reason
a late Delete or Replace failed or could not be confirmed. This includes Replace's source Delete and the Delete of one
session in an environment; a whole-environment Delete follows R-3575J. A failed or unconfirmed one names the session and
is marked as such: unconfirmed when the request was sent, or may have been, and no usable answer came. It never hides a
later cleanup notice. A newer one for the same session and action replaces it as a new row, so that marking the old one
read cannot hide the new one (as in R-809DX). A late Delete's answer that the session no longer exists adds nothing; a
Replace that fails because its source was already gone before the replacement was created is saved like any other
failure (one gone by the time it is removed is no failure: R-WBB7X). A timely failure of an app request carries its own
text in the reply and adds nothing to this history. An agent's Replace that leaves or may leave both sessions is saved
as a problem even when its reply was timely, because the agent may no longer be listening (R-5ET5A, R-HFCDH). It counts
as a different action from the app's Replace so neither problem hides the other (R-W9SPS).

Besides the supervisor's words, a cleanup notice keeps the session's title from before the Delete and the folders the
supervisor listed. Both are optional: a notice saved earlier has neither, and one from a supervisor that sends no list
has no folders. The title is bounded like a late problem's. A path too long to keep, or beyond the number kept, is left
out whole, never shortened, because the app offers it for copying; the notice's words still come from the supervisor
unchanged.

The helm saves late failures and unconfirmed outcomes of the app's plain Stop, Restart, Rename, ordinary create, tab
open and tab close the same way, including bulk actions (R-W9SPS). A late tab close's answer that the tab, session or
host no longer exists adds nothing (R-W9PAV). A late plain Stop saves its notice of tabs it could not close or check
(R-PHXYW) under Stop, so it never hides a Delete's or Replace's notice for the same session. A successful late Stop with
no such notice adds nothing. Stop and suspend (R-KND66) and an agent's Stop, Restart, Rename or create add nothing here,
and an agent's Replace adds only its cleanup notice and a result that leaves or may leave both sessions (R-5ET5A).

Each new problem notice carries the full public session reference from the resolved entry (R-C8037, R-E8PAW). The
condition key uses the action and bare session ID within the host. A tab close also carries the tab ID and uses it in
the key so each tab's close has a row of its own. A create has no session ID yet, so its notice carries only the
intended name (R-RY0KN) to identify the session and each attempt gets a separate key.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_keeps_its_checkout_notice_in_the_feed,
test:crates/farhelm-helm/src/notices.rs::clean_notice_paths_keeps_whole_paths_in_order,
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/farhelm-helm/src/sessions_tests.rs::timely_session_problems_stay_in_the_reply,
test:crates/farhelm-helm/src/sessions_tests.rs::agent_replace_keeps_the_guard_and_saves_only_relevant_notices,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_close_of_an_absent_tab_adds_no_notice,
test:crates/farhelm-helm/src/notices.rs::late_closes_replace_only_the_same_tabs_problem,
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_passes_the_supervisors_notice_to_the_caller,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_reply_carries_the_source_deletes_notice,
test:crates/farhelm-helm/src/notices.rs::a_late_checkout_notice_can_be_cleared_after_it_is_read,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_or_replace_failure_reaches_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_or_replace_that_lost_its_answer_is_unconfirmed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_delete_of_a_session_already_gone_adds_nothing_to_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_timely_delete_or_replace_failure_adds_nothing_to_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::only_a_request_that_may_have_been_acted_on_is_unconfirmed,
test:crates/farhelm-helm/src/agent_requests.rs::a_late_environment_delete_that_does_not_succeed_says_why_in_the_bell,
test:crates/farhelm-helm/src/notices.rs::a_mark_for_an_older_late_failure_leaves_a_newer_one_unread,
test:crates/farhelm-helm/src/notices.rs::late_problems_and_cleanup_notices_never_hide_each_other,
test:crates/farhelm-helm/src/notices.rs::a_session_id_that_looks_like_a_problem_key_keeps_its_own_notice,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_replace_of_a_session_gone_before_its_create_reaches_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_replace_of_a_session_gone_by_its_removal_adds_nothing_to_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_stop_keeps_its_tab_notice_in_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_stop_that_closed_every_tab_adds_nothing_to_the_feed,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_stop_whose_caller_left_keeps_its_tab_notice, review

### R-T383X: Read resolves a finished event's notice

None of these has a later condition to resolve it, even when its outcome could not be confirmed. A cleanup notice that
still arrives (R-5T0NE) is a notice of its own and resolves nothing. Only the read mark resolves the notice. The helm
does not follow the tabs a Stop left open or the session a create may have started.

enforced_by: test:crates/farhelm-helm/src/notices.rs::a_late_checkout_notice_can_be_cleared_after_it_is_read,
test:crates/farhelm-helm/src/notices.rs::failed_agent_launches_resolve_and_clear_by_run,
test:crates/farhelm-helm/src/notices.rs::a_late_environment_failure_replaces_only_its_own_notice

### R-PWMJ4: Storing the failed agent launch notice

It is app-wide because the host row that would own it is already gone. It keeps the container host's name as it was at
launch. A failed save is logged. The launch is over and host progress already holds its failure.

enforced_by: test:crates/farhelm-helm/src/notices.rs::failed_agent_launches_resolve_and_clear_by_run,
test:crates/farhelm-helm/src/notices.rs::agent_launch_migration_keeps_history_and_retired_rows,
test:crates/farhelm-helm/src/agent_requests.rs::retiring_the_asking_connection_ends_the_wait_for_an_environment_launch,
review

### R-359X4: The login PATH notice holds no paths

enforced_by: review

### R-GFYXA: Notice routes

`POST /api/notices/marks` marks the named IDs read, or deletes only those of them that are resolved; it never acts on
IDs it was not given.

enforced_by: test:crates/farhelm-helm/src/notices.rs::marks_only_affect_supplied_ids_and_cleared_ids_are_never_reused,
test:crates/farhelm-helm/src/notices.rs::routes_authenticate_and_reject_ambiguous_mark_requests, review

### R-WBM3M: A failed observation save

An observation-save failure preserves the host's successful listing and returns a separate optional `notice_error`; it
never fabricates a selectable trash issue or hides actual archives. No extra observer, timer or channel records trash
notices.

enforced_by:
test:crates/farhelm-helm/src/notices.rs::forwarded_lists_and_delete_receipts_drive_changed_only_notices_and_errors,
review

### R-2QSFJ: The announcement queue

Beyond R-72AWX (an announcement's stable id and content): each announcement stores its stable unique ID, title,
plain-text body, optional display-ready detail and labelled link, insertion sequence, and nullable shown timestamp.
Enqueue is atomic and idempotent by ID, including after dismissal: original content is never replaced. Pending rows sort
by insertion sequence; shown history sorts by shown time descending, then by sequence descending within a batch.

enforced_by:
test:crates/farhelm-helm/src/announcements.rs::announcement_queue_is_durable_and_duplicate_ids_are_immutable,
test:crates/farhelm-helm/src/announcements.rs::announcement_history_orders_batches_by_time_then_insertion, review

### R-6EZS5: Announcement routes

Beyond R-DKAM9 (the Announcements dialog): both routes are device-authenticated. `POST /api/announcements/shown` takes
an explicit `ids` list; unknown or already-shown IDs do nothing. A client can therefore dismiss an older window without
draining newer unseen content, and a failed write leaves the whole batch pending.

enforced_by:
test:crates/farhelm-helm/src/announcements.rs::announcement_routes_expose_display_content_and_dismiss_named_ids,
test:crates/farhelm-helm/src/announcements.rs::announcement_routes_require_auth_and_an_explicit_id_list,
test:crates/farhelm-helm/src/announcements.rs::announcement_dismissal_failure_keeps_the_whole_batch_pending, review

### R-QC0T4: Only producers know about releases

Beyond R-PD3JQ (stable release announcements link to their notes, prereleases omit it): the producers (the compiled
release table and the network feed) are the only code that interprets versions, and the release table's producer the
only code that composes release-notes destinations. Queue storage, routes and consumers carry display-ready content.

Why: curated notes need not exist for prereleases.

enforced_by:
test:crates/farhelm-helm/src/release_announcements.rs::release_producer_uses_full_precedence_and_orders_skipped_releases,
review

### R-6FGS2: The network check preference

Beyond R-RASPD (Check for announcements is on by default, and off stops the helm requesting the feed):
`check_announcements` lives in the shared preferences. Unset means enabled. Sampling it a second time before admitting a
result means a response that completes after the user turned checks off adds nothing.

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::opt_out_prevents_fetching_and_refuses_an_inflight_result, review

### R-DB2F5: The v1 feed format

Beyond R-SW54T (inclusive version bounds, OS targeting and expiry): the v1 feed object has `version: 1` and an
`announcements` array. Each entry has `id`, `title`, `body`, optional `detail`, and optional `link { label, url }`.
Optional `min_version` and `max_version` use inclusive SemVer precedence; `os` is `macos` or `linux` (or a list of
those); `expires_at` is RFC 3339, and at or after expiry the entry is excluded. A link outside the allowed destination
is discarded and the entry's text is kept; the allowed destination is the project site (today `safe_link` in
`crates/farhelm-helm/src/network_announcements.rs` admits only `https` on `farhelm.io` with no port and no credentials).
This is a published cross-version format that the release tooling produces.

Why: a misspelled targeting field must not widen an entry's audience.

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::an_active_feed_filters_locally_and_retains_text_from_unsafe_links,
test:crates/farhelm-helm/src/network_announcements.rs::unauthenticated_and_unsupported_feeds_are_refused

### R-SZ0HK: Feed verification

`verify_signed_metadata` uses `RELEASE_KEY_RING` and requires the trusted comment `farhelm announcements`. The standing
brick-test feed deliberately uses the production key and signing purpose.

Why: so the brick test exercises the production verification path.

enforced_by: test:crates/farhelm-helm/src/network_announcements.rs::unauthenticated_and_unsupported_feeds_are_refused,
review

### R-FQ1QG: Feed replay is accepted

enforced_by: review

### R-809DX: The announcement reminder

Beyond R-E5TRM (a live delivery raises a bell notice and does not open the dialog by itself): a network enqueue that
inserts entries replaces the reminder in the same transaction with a new unread row. Dismissal records the exact shown
IDs and, when the pending queue is then empty, resolves the reminder in the same transaction. Changes invalidate the UI
feed. Schema 101, which admits the reminder, also adds the nullable `check_announcements` preference (R-6FGS2).

Why: a fresh ID prevents a stale panel acknowledgement from reading a later delivery.

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::delivery_is_idempotent_and_only_the_last_dismissal_resolves_the_bell,
test:crates/farhelm-helm/src/ui_channel_tests.rs::dismissing_an_announcement_outside_the_channel_moves_it_to_history_on_the_ui

### R-QC9C7: ntfy settings are their own singleton

Beyond R-WDN9G (the ntfy alerts settings and their defaults): the singleton is saved explicitly and is not part of the
queued shared preferences.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::settings_secret_lifecycle_and_persistence,
test:crates/farhelm-helm/src/ntfy_tests.rs::the_grace_period_round_trips_through_the_route, review

### R-HFHJS: Token preservation is bound to the origin

Beyond R-FN3SH (the token is never sent back to the form): the origin is scheme, host and effective port, with default
ports normalized. The comparison uses the stored settings in the same save operation, so a stale form cannot carry a
saved token across origins.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::token_preservation_is_limited_to_the_saved_origin,
test:crates/farhelm-helm/src/ntfy_tests.rs::changing_server_from_a_stale_form_never_forwards_the_saved_token,
test:crates/farhelm-helm/src/ntfy_tests.rs::settings_secret_lifecycle_and_persistence

### R-8FS5D: Fixed refusals

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::validation_never_echoes_values_or_changes_saved_settings

### R-7YYNM: ntfy field limits

Topics use ntfy's grammar of at most 64 ASCII letters, digits, underscores and dashes, and may be empty only while
alerts are disabled. These limits are user-visible.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::validation_never_echoes_values_or_changes_saved_settings,
test:crates/farhelm-helm/src/ntfy_tests.rs::save_trims_the_server_url_and_topic_before_validation,
test:crates/farhelm-helm/src/ntfy_tests.rs::server_url_must_fit_after_encoding,
test:crates/farhelm-helm/src/ntfy_tests.rs::server_url_refusals_distinguish_a_missing_scheme_from_forbidden_parts,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_server_path_ending_in_the_topic_survives_configuration_import, review

### R-DGH04: The stored grace period

Beyond R-8XZ82 (the grace period's default, Off and maximum): a configuration saved before the grace period existed
reads as the 10-second default.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::the_grace_period_saves_within_its_bound,
test:crates/farhelm-helm/src/ntfy_tests.rs::the_grace_period_round_trips_through_the_route,
test:crates/farhelm-proto/src/ntfy.rs::a_missing_grace_period_reads_as_the_default

### R-CQFTW: Stored quiet hours

Beyond R-ZWP0Q (quiet hours' defaults and range): quiet hours (`farhelm_proto::ntfy::QuietHours`) are a switch, a start
and end hour, and a priority where `null` is Off.

enforced_by: test:crates/farhelm-proto/src/ntfy.rs::missing_quiet_hours_read_as_off_and_off_round_trips,
test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_save_within_their_rules,
test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_round_trip_through_the_route

### R-4HTJ2: Quiet hours are validated even while off

Beyond R-ZWP0Q (Save refuses a start equal to the end).

Why: turning quiet hours on later never meets a broken range.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::quiet_hours_save_within_their_rules

### R-8FHWR: The ask-agents choice

Beyond R-0QJFB (the Blocked agents settings): the choice is `Settings::ask_agents_when_blocked`, an optional bool, read
through `asks_agents_when_blocked`, which treats an absent value as `enabled && notify_blocked`.

Why: that is what the instruction followed before the choice existed, so an upgrade changes nothing.

enforced_by: test:crates/farhelm-proto/src/ntfy.rs::asking_agents_when_blocked_upgrades_from_the_ntfy_switches

### R-T62T2: Omitting the ask-agents choice keeps it

An omitted `ask_agents_when_blocked` keeps the stored value, as for the other switches.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::asking_agents_when_blocked_is_independent_of_ntfy, review

### R-8X42V: The instruction follows the choice alone

Beyond R-WZ1M0 (sessions started while the choice is on get the instruction): `blocked_instructions`, and so every
create and Restart, follows the ask-agents choice alone, whatever the ntfy switches say.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::asking_agents_when_blocked_is_independent_of_ntfy,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_launch_sends_the_blocked_instruction_the_saved_settings_call_for,
test:crates/farhelm-proto/src/ntfy.rs::the_blocked_instruction_is_the_framing_and_the_chosen_criteria

### R-SS16D: Send test

Beyond R-YAFDH (Send test's product behavior): the route waits on one owned send under the same timeout as alerts. It
answers 200 with the priority it used and whether quiet hours were in force (`TestOutcome`). Under quiet hours set to
Off it goes at the saved priority and says that real alerts are silenced, so the connection can still be checked.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::test_send_request_shape_and_saved_secret,
test:crates/farhelm-helm/src/ntfy_tests.rs::send_test_reports_the_priority_quiet_hours_give_it
