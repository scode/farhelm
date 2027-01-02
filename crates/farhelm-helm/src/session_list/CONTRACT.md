+++
summary = "The merged multi-host session list and helm-local viewer marks: whole-list serving with per-host truncation, the session cache, sort vocabulary and counts; seen stamps, timed mutes, blocked marks and their clearing, pins and manual order, session groups, read marks on session notifications (never sent to supervisors)."
depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/store","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/sessions","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch"]
wire_depends = ["crates/farhelm-supervisor/src/service/status"]
implements = ["session-list","session-status-row","destructive-consent","notifications-notices","hosts-ui","session-identity","host-operation-waits","environments-containers","hosts-connection","notifications-alerts","harness-grok","sessions-restart"]
implements_rules = ["R-J62NK","R-AM9XZ","R-655AB","R-K3WPG","R-6BT3F","R-CZ0W6","R-4MQ7F","R-D30DP","R-8X97J","R-FYHV7","R-XRY0V","R-Z6GFB","R-WP6AH","R-QJB3P","R-YXP5M","R-RXD4A","R-QK6P5"]

[[owns]]
path = "crates/farhelm-helm/src/aggregate.rs"
tag = "move"
reason = "merged list serving"

[[owns]]
path = "crates/farhelm-helm/src/attention.rs"
tag = "move"
reason = "(from viewer_state) user attention and the blocked mark it clears"

[[owns]]
path = "crates/farhelm-helm/src/session_cache.rs"
tag = "move"
reason = "rules both session caches share"

[[owns]]
path = "crates/farhelm-helm/src/session_mute.rs"
tag = "move"
reason = "(from viewer_state) timed mute expiry"

[[owns]]
path = "crates/farhelm-helm/src/sessions/groups.rs"
tag = "move"
reason = "(from viewer_state) session group routes"

[[owns]]
path = "crates/farhelm-helm/src/store/manual_order.rs"
tag = "permanent"
reason = "(from viewer_state) pin order table; persistence stays under store/"

[[owns]]
path = "crates/farhelm-helm/src/store/session_blocked.rs"
tag = "permanent"
reason = "(from viewer_state) blocked-mark table; persistence stays under store/ beside the schema ladder, rules live here"

[[owns]]
path = "crates/farhelm-helm/src/store/session_groups.rs"
tag = "permanent"
reason = "(from viewer_state) session group table; persistence stays under store/"

[[owns]]
path = "crates/farhelm-helm/src/store/session_mutes.rs"
tag = "permanent"
reason = "(from viewer_state) mute table; persistence stays under store/"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the served list's REST surface plus every viewer-mark route and row field is about 46 consumer rules; splitting list serving from viewer marks needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "46 rule summaries come to 7.2 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "the cache, list builder, viewer-state tables, mute timer, blocked-mark clearing and pin and group ordering are about 56 rules in one spec-only module; splitting needs a module redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "56 rule summaries come to 8.6 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# The helm's session list and viewer marks

What the GUI, the CLI and the helm's session routes may rely on from the merged session list (`GET /api/sessions` and
the UI channel's session collection) and from the helm-local viewer marks: seen stamps, mutes, blocked marks, pins,
groups and notification read marks. The listing code is `crates/farhelm-helm/src/aggregate.rs`; the cache and the
viewer-state tables live in `helm.db` through `crates/farhelm-helm/src/store.rs`. None of the viewer marks is ever sent
to a supervisor.

## Summary

**The served list**

- R-9X5HR: The served list merges what the helm recorded for every host; a host's connection decides the stale flag,
  never where rows come from, except for an identity-less host served from memory only while connected (R-61YQM).
  Current permissions require a successful refresh on that connection (R-QJB3P).
- R-DS2K6: `GET /api/sessions` reads, decodes, filters, sorts and counts every host's rows in Rust and answers with one
  array cut at `LIST_SESSIONS_CAP`.
- R-YC0FY: A host's list reply over `LIST_SESSIONS_CAP`, with an over-long id, or with a duplicate id is refused whole;
  a reply cut exactly at the cap is kept as truncated.
- R-JM7BE: `truncated` is set when the reply was cut or when any host the filter could draw from cut its own list at the
  wire cap.
- R-44NN4: A list reply is one snapshot: rows and both counts come from the same in-memory view.
- R-7P4ZT: Session ids are unique only per host entry: equal bare ids on different entries are independent rows with
  independent counts, seeds and viewer state.
- R-2K9Y4: A full session reference chooses the entry; membership is proven by raw paired cache membership or that
  entry's coherent identity-less live list.

**Order and counts**

- R-9RJ8R: The list has three orders chosen by `?sort=`; absent means `created`, an unrecognized word is a 400.
- R-YME0K: `created` order: `created_at` descending, then session id ascending, then host id ascending.
- R-FRZG9: `activity` order: connected Waiting and Running rows free to move under the mute rules first, then the
  work-start key descending, then the creation tail.
- R-A79RS: `title` order: collated title ascending, then the creation tail; all three orders are total and stable.
- R-N84P5: The effective work-start key is `last_work_started_at` when positive, otherwise `created_at * 1000` in
  saturating arithmetic (R-0QZ1T).
- R-S8RR8: Title collation is Rust `str::to_lowercase` compared by code point, except that runs of ASCII digits compare
  by numeric value. Use full lowercasing, not folding, not locale-aware (`ß` and `SS` stay distinct).
- R-16ZZB: Sorting never changes membership or the `total`/`matching` counts; under truncation it only decides which
  rows fit.
- R-BC1VC: `matching` counts the rows satisfying the caller's filter across the whole merged view and is present exactly
  when a predicate is active.
- R-G3HC9: `total` is the size of the view, the denominator of the narrowed count (R-DQE51), and does not change when a
  query narrows membership.
- R-Z8SM3: The ordinary list reads as unfiltered: its reply makes no matching claim, and filtered wording belongs only
  to filters a person applied.

**What a row carries**

- R-4B1P8: Session listing and detail rows carry `host_identity`; when New opens, the install-bound create default holds
  only if the open session's row carries the identity its host entry records.
- R-KYGQ4: `host_identity` is serialized even when null; only a row predating the field degrades to row-id-only
  comparison.
- R-K13E4: For identity-less hosts the default check passes as `null == null`; a host frozen in identity mismatch is
  disqualified outright (accepted gap).
- R-2VW0Z: The helm carries `terminal_missing` through its session cache into the app's session row; older cached rows
  decode it as false until refreshed.
- R-PR742: For the same agent, on a provisional `unknown` reply the helm keeps the status, restart and background work
  flags it has for that row (and, for a mutation reply, also keeps a cached authoritative `unknown` mark) and otherwise
  updates the row subject to R-86HKJ and R-TA3J8. Even a definite Rename reply keeps a cached authoritative `unknown`
  and its flags. An authoritative `unknown`, from a permanently refused host, an unreadable later host or launch folder,
  another agent's later launch or a conflict at the recorded launch (cases in R-6EKEX), or a later launch of the
  session's own directly integrated agent awaiting its first state (R-N0Z5E), replaces them all. A provisional `unknown`
  listing clears a cached authoritative mark, and after a disconnect an identity-less host has none to keep. When a
  listing names a different agent, take its status, flags and failed run as they are. Do the same for a mutation reply
  unless it carries an older launch number. From another agent's older mutation reply keep only a Rename's title and the
  session's recency maxima (R-86HKJ), even on authoritative `unknown`.
- R-BW23J: A cached row offering Resume that its stored launch's restart-compatibility check refuses (old Grok) is
  served as `not_captured`; the stored row is unchanged.
- R-66338: Listing and detail rows carry `blocked: bool`, read with the other viewer state; the mark never changes
  `status`.
- R-8XAHJ: Listing and detail rows carry optional `seen_marked_at` (helm Unix seconds, omitted when absent) beside
  `seen_activity_at`; `SessionRow::seen_activity_at` keeps the host activity stamp (a timed mute's deadline if that is
  earlier).
- R-F0H4X: The helm's Activity grouping, work-start key and `?status=` filter read status through
  `SessionStatus::effectively_waiting`: waiting, or blocked and not ended.
- R-YQS9C: The mute sort reads stored values without writing to the database; list and detail replies carry the active
  mute and its optional deadline.
- R-CZYVW: Rows carry `pinned` and `pin_position` (integer or null), read in one batch for cached and identity-less live
  rows; the quick switcher uses the helm's order.
- R-JWC9X: The session list carries the full group roster from the same snapshot even when filtered, and each row
  carries its group id.
- R-4PZE9: The UI channel pushes the group roster as session collection metadata; group writes use the helm-local viewer
  ownership preamble and publish only after a committed change.
- R-MXQDN: Viewer-state store APIs take the (host_id, session_id) pair from the caller's resolved host; equal bare ids
  on different entries never share viewer state.
- R-CN3XF: For the app's plain Stop, Restart, Rename and New terminal, a session row carries a number per action that
  rises only on success after the 20-second reply bound. The helm keeps these numbers in memory, omits the field when
  empty and drops the numbers with the session, its host or the host's old identity.

**Seen, mute and attention routes**

- R-XJBGQ: `PUT /api/sessions/{id}/seen` is a helm-local write that never contacts the owning host, so a session on an
  unreachable host can still be marked.
- R-A8882: The seen route's only refusal of a listed session is a retired containerized session, refused as an invalid
  request before owner checks or table writes.
- R-WYVYZ: A seen write bumps the fleet-events revision only when the stored activity stamp changed or the record was
  created or removed; a write that only advances the mark time does not.
- R-MCBY4: `PUT /api/sessions/{id}/mute` takes an explicit mute or unmute action, resolves ownership without contacting
  the host, and muting an already-muted session keeps its deadline.
- R-7MAKJ: `POST /api/sessions/{id}/attention` takes kind `switch` or `interaction` and an optional `age_ms` of at most
  a minute. It is helm-local. Only a switch clears a blocked mark, and only for the agent on the chosen row.
- R-BNZR6: The attention route accepts a retired containerized session, unlike the seen route, since a switch is its
  only way to clear a blocked mark short of Delete.

**Blocked marks**

- R-13P8M: `farhelm agent notify` upserts the blocked row with the reporting agent's ID and launch number unless another
  agent is known to have a later launch. A host keeps only its `LIST_SESSIONS_CAP` newest marks because the session id
  comes from an untrusted supervisor.
- R-X79PX: The blocked mark clears on user-produced terminal input (including a forwarded direct-agent prompt,
  retraction, answer, stop, clear or manual compaction even if later refused), a successful Stop or Restart, confirmed
  Delete, Replace's source removal, and accepted listings (including another agent from a later launch, cases in
  detail).

**Notification read marks**

- R-C0QKK: The helm keeps per-session read and cleared marks ("through N") in `session_notification_marks`, set by
  `PUT .../notifications/read` and `.../cleared`.
- R-KH73H: A notification mark never moves backwards and is clamped to the newest sequence the helm's cached row holds;
  the revision bumps only when a mark moved.
- R-KPMHA: Building UI rows, the helm keeps at most the 10 newest notifications whatever a supervisor sent, drops
  cleared ones, and reports the read mark.

**Pins and groups**

- R-RJ7AZ: `PUT /api/sessions/{id}/pin` requires `{pinned: bool}`, checks helm-local ownership even for an unreachable
  host, and bumps the revision only when membership changes.
- R-CAERH: `PUT /api/sessions/{id}/pin-order` takes a neighbor full reference and before/after; both sessions must be
  known to the helm and still pinned, and a missing pin is a 409.
- R-M7TXH: Group-aware moves check source and neighbor areas before changing pin order or membership; an older client's
  request stays within one area.
- R-9J9CJ: Session groups have a name, manual position and collapsed flag, and each (host_id, session_id) has at most
  one membership.
- R-6A6WQ: A group id is never reused, because an open menu or queued collapse save can outlive its group.
- R-39DH9: Group names are unique under Unicode case folding and at most 256 bytes; the helm budgets roster space within
  the session list response.

## Rules

### R-9X5HR: The list is served from records

The served session list is a merge of what the helm has already recorded, not a fan-out to the hosts. Every connected
host's actor records its supervisor's whole list into `helm.db`; the list endpoint merges what is there (live hosts'
latest refresh and down hosts' last-known entries alike) into one order, tags each row with its host, and marks it stale
unless that host is connected right now. Until the first successful refresh on this connection, and after a failed
refresh, show current permissions as unknown. Retain warnings from earlier in the run and leave the stored rows intact
(R-QJB3P). A supervisor reporting no identity, against a registry row with none on record either, is the one exception:
its rows are served from the connection manager's memory while it is connected and vanish when it is not (R-61YQM).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::the_session_list_merges_every_host_into_one_creation_order,
test:crates/farhelm-helm/src/sessions_tests.rs::a_down_hosts_sessions_stay_listed_and_marked_stale,
test:crates/farhelm-helm/src/aggregate.rs::only_a_successful_refresh_supplies_current_permissions

### R-DS2K6: The list is served whole

Beyond R-H5R6G (the list is served whole, with no pagination at any layer): the reply reads every cached row of every
host plus the in-memory rows of identity-less hosts (R-61YQM), decodes them, filters, sorts and counts in Rust, and
answers with one array cut at `LIST_SESSIONS_CAP`.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::the_cap_cuts_the_sorted_filtered_array_and_flags_it,
test:crates/farhelm-helm/src/sessions_tests.rs::list_sessions_returns_the_merged_listing_object_shape

### R-YC0FY: A host's list reply is checked at ingress

The `ListSessions` reply is refused whole, as an ordinary failed refresh that keeps the previous cache (R-X2PC1), when
it is longer than `LIST_SESSIONS_CAP` (a peer ignoring the one bound on what this side retains), when a session id
exceeds the id length cap, or when an id appears twice. A reply cut exactly at the cap is accepted and remembered as
truncated, which the served list's `truncated` flag carries forward (R-JM7BE).

enforced_by: test:crates/farhelm-helm/src/manager.rs::draining_a_peer_that_ignores_the_cap_is_refused,
test:crates/farhelm-helm/src/manager.rs::draining_exactly_the_cap_is_accepted_with_the_peers_flag,
test:crates/farhelm-helm/src/manager.rs::a_refresh_listing_an_unusable_session_id_keeps_the_previous_cache, review

### R-JM7BE: The truncated flag

The reply's `truncated` flag is set when the cut at `LIST_SESSIONS_CAP` applied, or when a host the filter could draw a
row from (any host, unless a host or id filter names one) cut its own list at the wire's cap.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::the_cap_cuts_the_sorted_filtered_array_and_flags_it,
test:crates/farhelm-helm/src/sessions_tests.rs::an_identity_less_hosts_cap_flag_reaches_the_rest_reply, review

### R-44NN4: One snapshot per reply

Nothing can move between the rows and the counts of one reply.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::counts_describe_the_view_and_the_filter_from_one_array,
test:crates/farhelm-helm/src/aggregate.rs::a_live_change_before_the_snapshot_is_counted_by_the_reply_that_returns_it

### R-7P4ZT: Session ids are unique per entry

The cache's `(host_id, session_id)` primary key is its only index. Identity-less live rows follow the same rule when
merged. There is no contested-id state, no global owner lookup and no cross-entry list deduplication.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_65_preserves_rows_and_allows_entry_local_suffixes,
test:crates/farhelm-helm/src/sessions_tests.rs::an_identity_less_entry_can_list_the_same_suffix_as_a_cached_entry,
test:crates/farhelm-helm/src/store.rs::viewer_state_is_paired_and_follows_only_the_entry_lifetime

### R-2K9Y4: Full references choose the entry

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::full_references_route_same_suffix_only_on_the_selected_entry

### R-9RJ8R: The sort parameter

Beyond R-0D2WF (the list's orders): the order is chosen by the request's `?sort=` parameter. Absent, it defaults to
`created`, so every client written before there was a choice keeps its behavior. An unrecognized word is a 400, like an
unknown status.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::the_sort_parameter_selects_the_order_and_an_unknown_word_is_refused

### R-YME0K: Creation order

The first two keys are the order supervisors have always listed in; the host id keeps the merged order total across
hosts.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::the_order_is_time_descending_then_id_then_host

### R-FRZG9: Activity order

Beyond R-8TS0Q (the work-start key orders sessions within each activity bucket): `activity` starts with connected
Waiting rows and connected Running rows that are free to move under the mute rules, then sorts by the session's
effective (R-N84P5) or frozen (mute-held) work-start key descending, then falls into the creation-order tail.

enforced_by:
test:crates/farhelm-helm/src/aggregate.rs::activity_sorts_connected_running_and_waiting_first_regardless_of_key,
test:crates/farhelm-helm/src/aggregate.rs::mute_order_is_held_except_while_connected_and_waiting,
test:crates/farhelm-helm/src/aggregate.rs::activity_keeps_the_work_start_order_and_tiebreaks_inside_each_group

### R-A79RS: Title order and total orders

`title` starts with its collated title ascending (R-S8RR8). All three orders then fall into the same creation-order
tail, so every order is total and a stable sort of the same rows always yields the same sequence.

enforced_by:
test:crates/farhelm-helm/src/aggregate.rs::the_other_orders_lead_with_their_own_component_and_share_the_tail

### R-N84P5: The effective work-start key

An older sender, or a session with no observed burst, keeps a stable creation position rather than moving with ordinary
activity or piling up at the epoch.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::activity_order_moves_for_a_new_burst_or_a_group_change_only,
review

### R-S8RR8: Title collation

The collation is Unicode's locale-independent full lowercase mapping (which can lengthen a string, as `İ` does), neither
simple lowercasing nor case folding. The result is case-insensitive and otherwise ordinal, apart from runs of ASCII
digits (0–9), which compare by value at any length. Equal values (such as 02 and 2) compare equal, so the rest of the
title decides, and titles equal throughout fall through to the creation tail (R-A79RS).

Why: locale awareness would need an ICU dependency and a per-user setting this product does not have.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::title_order_compares_ascii_digit_runs_by_value,
test:crates/farhelm-helm/src/aggregate.rs::title_order_breaks_numeric_ties_by_creation_then_id_then_host,
test:crates/farhelm-helm/src/aggregate.rs::the_other_orders_lead_with_their_own_component_and_share_the_tail, review

### R-16ZZB: Ordering is not filtering

Past the cap the sequence does decide which rows the reply reaches: the counts describe the whole filtered view while
the array is what fits, so "membership unchanged" is about the underlying view, not identical returned rows under
truncation.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::activity_groups_by_reported_status_while_other_orders_and_counts_ignore_it,
test:crates/farhelm-helm/src/aggregate.rs::the_cap_selects_membership_in_the_requested_order

### R-BC1VC: The matching count

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::counts_describe_the_view_and_the_filter_from_one_array,
test:crates/farhelm-helm/src/aggregate.rs::the_default_view_reports_only_the_total_count

### R-G3HC9: The total count

Beyond R-DQE51 (the count beside the list's title, "N of M" when narrowed): `total` is how big the view is and
deliberately does not move when a query narrows membership.

Why: a denominator that tracked the query would compare a number against itself.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::counts_describe_the_view_and_the_filter_from_one_array

### R-Z8SM3: Unfiltered wording

Beyond R-DQE51 (the count's wording, including "N of M" when narrowed): the default view's reply carries no `matching`
(R-BC1VC), so the list shows the unfiltered count; narrowed wording belongs to filters a person applied.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::the_default_view_reports_only_the_total_count, review

### R-4B1P8: Rows carry their host's identity

Beyond R-505C2 (the New dialog's default host and recent setups stay tied to the install the user saw): the default
rests on a denormalized copy of the recorded identity. Every listing and detail row carries `host_identity`, the
registry's value for the row's host. When New opens, the GUI compares the open session's row with its host entry. The
identity is used, not the client-side fingerprint or the connection token, because only it changes exactly when the
install does: an address-only retarget or a reconnect must not evict the default. The check is made when New opens;
after that New keeps its host entry (accepted, R-505C2).

Why: only the identity changes exactly when the install does.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::each_listing_row_carries_its_own_hosts_identity, review

### R-KYGQ4: A null identity is still serialized

A client can then tell "records no identity" from "predates the field".

enforced_by: review

### R-K13E4: Identity-less and frozen hosts

Accepted gap: the identity-less residual the product accepts shows up here as `null == null` passing the check. A host
frozen in the identity-mismatch phase is disqualified outright, since its recorded identity still names the predecessor.

enforced_by: review

### R-2VW0Z: The missing-terminal fact

enforced_by: test:crates/farhelm-proto/src/lib.rs::session_terminal_missing_defaults_to_false_and_round_trips,
test:crates/farhelm-helm/src/store.rs::mutation_cache_takes_current_terminal_availability

### R-PR742: The helm keeps the prior status for a provisional `unknown`

Status belongs to an agent. Only merge it as described below when the agent IDs agree. Otherwise use the incoming row's
status, flags and failed run, even for provisional `unknown`, unless the mutation reply predates the cached agent
(R-86HKJ). Even authoritative loss of the earlier agent says nothing about the new one.

Beyond R-GPJJR (a reloaded live terminal reports provisional `unknown` until fresh status evidence): the helm retains
the prior status, `restart_settling`, `has_background_work` and `background_work_unknown` from its per-host cache for a
provisional `unknown` reply, if it has one, and otherwise updates the row subject to R-86HKJ and R-TA3J8. A mutation
reporting provisional `unknown` keeps any cached authoritative `unknown` mark. Rename also keeps that status, mark and
flags against a definite answer. The title can be current even when the supervisor sampled the status before it learned
of the loss. A whole-host listing carrying provisional `unknown` still clears that mark so a fresh supervisor restart
starts provisional until the new supervisor refuses the host again (R-A2A3P). The helm's identity-less in-memory list
follows the same rule within a connection. Disconnect clears those rows by the identity-less host rule (R-61YQM), so
there is no previous status to retain after that supervisor restarts.

An `unknown` marked authoritative (`crates/farhelm-proto`, R-8F034) is the supervisor's answer for an agent whose host
it refused for good (`crates/farhelm-supervisor/src/direct_agent`, R-N0Z5E), for a session with an unreadable later host
or launch folder, for another agent's later launch or a conflict at the recorded launch (cases in R-6EKEX), or for a
later launch of the session's own directly integrated agent awaiting its first state (R-N0Z5E). The last ends once that
agent reports or its host is found gone, or if the supervisor restarts again before it reports. Only memory holds the
record of that outstanding first report (R-N0Z5E, R-A2A3P). An unknown due only to the unreadable launch folder ends
when it can be read again (R-WQRM7). For the others, the supervisor looks again at its next start. It replaces a cached
`exited` just as a definite listing would, and the flags with it, so the row's Delete asks before ending an agent that
may still run. (Uninstall reads the live listing, never this cache: R-K8PV2.)

enforced_by: test:crates/farhelm-helm/src/session_cache.rs::only_a_provisional_unknown_keeps_the_previous_status,
test:crates/farhelm-helm/src/session_cache.rs::provisional_reply_preserves_background_work_and_gaps,
test:crates/farhelm-helm/src/session_cache.rs::only_a_provisional_mutation_keeps_cached_authoritative_unknown,
test:crates/farhelm-helm/src/sessions_tests.rs::rename_keeps_status_loss_recorded_while_the_reply_was_in_flight,
test:crates/farhelm-helm/src/store.rs::a_late_rename_preserves_durable_status_loss_until_a_provisional_listing,
test:crates/farhelm-helm/src/manager.rs::a_late_rename_preserves_identity_less_status_loss_until_a_provisional_listing,
test:crates/farhelm-helm/src/store.rs::an_authoritative_unknown_replaces_a_cached_exit_through_both_writers,
test:crates/farhelm-helm/src/store.rs::provisional_refresh_keeps_status_until_a_definite_reply,
test:crates/farhelm-helm/src/manager.rs::an_identity_less_refresh_keeps_only_a_provisional_status,
test:crates/farhelm-helm/src/sessions_tests.rs::a_reply_carrying_unknown_never_erases_a_known_status

### R-BW23J: A cached Resume offer the stored launch cannot honor is withdrawn

A host can be offline through an upgrade, so its cached rows can still carry a Resume offer an older supervisor made
before restart compatibility was checked. Reading such a row, the helm serves `not_captured` in place of an offer to
Resume when the row's stored launch fails its restart-compatibility check: today that is a launch that selected or
declared old Grok, which no verified invocation resumes under Grok Build 2.x (R-RQBTB). Nothing else changes: the cached
payload, the launch's command and permissions, and any more specific refusal the row already carries stay as they are,
and the host's next reply replaces the row as usual.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::grok_session_labels_and_offers_follow_the_recorded_launch

### R-66338: The blocked field

Beyond R-3N5WK (the status a supervisor reports stays as it is): the field is read from the blocked table in the same
batches as the other viewer state.

enforced_by:
test:crates/farhelm-helm/src/store/session_blocked.rs::a_mark_is_set_once_read_back_cleared_once_and_survives_reopening,
review

### R-8XAHJ: The seen mark time

Beyond R-S6QD9 (the seen record is an activity stamp plus the helm time it was marked): the mark time is served as its
own field so `seen_activity_at` keeps meaning the activity the mark covered (R-E3168 has the stored values). Rows never
marked, and rows whose marks all predate the field or were taken while their host was not connected (R-E3168), omit it.

enforced_by: test:crates/farhelm-helm/src/http_contract_tests.rs::session_list_body_serializes_to_the_shared_fixture,
review

### R-F0H4X: Blocked reads as waiting in the helm's list

Beyond R-3N5WK: these three read status and the blocked mark together, through the one predicate.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::a_blocked_row_sorts_as_waiting_and_breaks_through_a_mute,
test:crates/farhelm-helm/src/aggregate.rs::the_status_filter_sees_each_rows_blocked_mark,
test:crates/farhelm-helm/src/store.rs::a_blocked_session_filters_as_waiting_and_never_as_running_or_idle

### R-YQS9C: Mutes in the reply

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mute_route_shares_state_and_unmute_marks_seen, review

### R-CZYVW: Pin fields

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::pins_join_cached_and_identityless_rows_without_changing_sort,
review

### R-JWC9X: The group roster in the list

Beyond R-AAY7F (every existing group is a destination, even if a filter hides its header): the session placement read
joins the pin and membership through the existing paired-key batch reader, and the roster comes from the same database
snapshot. Because the full roster stays beside filtered rows, a group hidden by the filter still appears in Move to
group.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::session_group_routes_keep_filtered_destinations_and_remove_empty_groups

### R-4PZE9: Pushing the roster

A rename or collapse does not rewrite each member entry.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_session_group_collapse_pushes_metadata_to_a_client_that_filtered_it_out,
review

### R-MXQDN: Viewer state is keyed by the pair

The pair comes from the caller's resolved or snapshotted host, and batch results use the pair as their key.

enforced_by: test:crates/farhelm-helm/src/store.rs::viewer_state_is_paired_and_follows_only_the_entry_lifetime,
test:crates/farhelm-helm/src/store.rs::viewer_state_reads_cross_bounded_batches

### R-CN3XF: Late successes on the session row

A Restart can leave a live session looking exactly as it did before. The list and the single-session read both carry
`late_successes` so the app can tell the action succeeded. The helm updates its record of the session first, then the
number, then wakes the feed. A Stop that succeeded but left tabs open counts and also reports the tabs (R-FYHV7). A
failure or unconfirmed outcome never advances the number. The app receives sessions before notices and would take the
change for success. Delete, Replace and closing a tab show in the list itself, and a create has no row yet.

The numbers are keyed by host entry and session (R-MXQDN), but come from one increasing sequence across the helm. Even
after the helm drops an entry, the next number exceeds any the app saw before. A confirmed Delete or Replace drops the
session's numbers. Removing a host or adopting a new identity drops that host's numbers.

When recording a number the helm drops numbers for other sessions that have left that host's listing. It uses the cache
or, for a host without an identity, the live list in memory (R-61YQM). With no listing it drops nothing. Recording a
number never drops the entry being recorded.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::late_session_problems_distinguish_a_refusal_from_a_lost_answer,
test:crates/farhelm-helm/src/sessions_tests.rs::only_the_action_that_succeeded_late_advances,
test:crates/farhelm-helm/src/sessions_tests.rs::stop_and_tab_changes_are_listed_before_their_replies,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_open_after_disconnect_lists_the_tab_and_advances_its_number,
test:crates/farhelm-helm/src/sessions_tests.rs::late_successes_follow_cached_and_identity_less_rows,
test:crates/farhelm-helm/src/sessions_tests.rs::an_empty_list_before_refresh_cannot_retire_a_late_success,
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_drops_viewer_state,
test:crates/farhelm-helm/src/sessions_tests.rs::replace_of_a_live_raw_session_creates_a_new_id_and_removes_the_old,
test:crates/farhelm-helm/src/sessions_tests.rs::a_stale_sessions_detail_is_served_from_the_cache_and_marked_stale,
test:crates/farhelm-helm/src/manager.rs::adopting_a_mismatched_identity_purges_the_old_cache_and_reconnects,
test:crates/farhelm-helm/src/manager.rs::removing_an_actor_retires_a_retained_published_client,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_stop_keeps_its_tab_notice_in_the_feed, review

### R-XJBGQ: The seen route is helm-local

Unlike every lifecycle verb, it does not route through the session's owning host, so a session on an unreachable host
can still be marked read or unread.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mark_seen_route_succeeds_on_an_unreachable_host

### R-A8882: The seen route refuses retired containerized sessions

Beyond R-PB3GC (the helm refuses to record a retired containerized session as seen): when the helm's cached row holds an
agent launch whose selection still names a container, the route refuses it as an invalid request with the retired
reason, before checking the owner or touching the table.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::retired_container_http_mutations_dispatch_nothing, review

### R-WYVYZ: Seen writes wake others only on a change

A client re-marking the stamp it already recorded (a session reopened with no new activity, a retried PUT whose response
was missed, or the app leaving a running session) must not wake every other connected client. Such a write still
advances `seen_marked_at` while the session's host is connected (R-E3168); when held activity later arrives from the
supervisor, that refresh bumps the feed and serves the updated mark time with it.

Why: re-marking the same stamp must not make every other client redraw a dot that has not moved.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mark_seen_route_bumps_on_change_and_not_on_a_repeat,
test:crates/farhelm-helm/src/sessions_tests.rs::mark_read_of_a_working_session_covers_activity_held_back_before_it

### R-MCBY4: The mute route

Like pinning, it resolves ownership without contacting the host.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mute_route_shares_state_and_unmute_marks_seen, review

### R-7MAKJ: The attention route

The body takes `kind` and an optional `age_ms` dating the user's action. Refuse ages over one minute. Like the seen
route it resolves ownership without contacting the host.

For `switch`, the app sends the waiting row's `agent_instance`, omitted for the session's first agent. Compare it with
the reporting agent in the transaction that clears the mark. Replace can change the agent under the same session ID
while the switch is on its way. For `interaction` the app omits the field and the mark stays put.

enforced_by: test:crates/farhelm-helm/src/attention.rs::a_switch_clears_the_mark_and_an_interaction_does_not,
test:crates/farhelm-helm/src/attention.rs::attention_to_an_unknown_session_is_not_found, review

### R-BNZR6: Attention accepts retired sessions

A retired containerized session's terminal cannot be opened and Stop is refused.

Why: a switch is the only way to clear such a session's mark short of Delete.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_switch_clears_a_retired_rows_blocked_mark

### R-13P8M: Setting a blocked mark

Beyond R-F8MVJ (a host keeps at most as many marks as its session listing can show).

Why: the session id comes from an untrusted supervisor.

enforced_by: test:crates/farhelm-helm/src/store/session_blocked.rs::a_host_keeps_at_most_a_listing_of_marks

### R-X79PX: What clears a blocked mark

Beyond R-KAMR0 (the product's clearing rules), the clearing paths are:

1. Each input frame the terminal WebSocket forwards that the user's hand produced: a key, text, a paste part, or a mouse
   press, release or drag. Focus reports, motion with no button held, wheel reports and undecodable frames do not count,
   since the app sends the first by itself and the others can reach a window that is not active. On a direct-agent
   stream, sending a prompt, retracting a queued prompt, answering a permission question, answering, declining or
   cancelling a form question, stopping what the surface shows (a turn, manual compaction, permission request, or
   unanswered setting change or conversation clear) or requesting a clear or manual compaction counts. The frame counts
   when forwarded even if the supervisor later refuses it. Changing the agent's mode or a setting such as its model does
   not, since neither acts on what the agent is waiting for. A `/clear` that restores permissions arrives through the
   permission route and counts the same way. A permission choice there does not.
2. A successful Stop or Restart.
3. Confirmed Delete and Replace's removal of its source.
4. Each accepted listing on the current connection, which clears a session reported ended or, when the listing is not
   truncated, one it does not contain. A listing showing a different agent clears the mark only for a known launch
   number higher than the mark's. A mark without a number predates any known number. An older listing, even one showing
   an exit, can arrive after the new agent has already reported.

The attention route's switch (R-7MAKJ) clears it too.

enforced_by: test:crates/farhelm-helm/src/attention.rs::only_the_users_own_terminal_input_counts_as_attention,
test:crates/farhelm-helm/src/attention.rs::only_acting_on_the_agent_counts_as_direct_attention,
test:crates/farhelm-helm/src/attention.rs::terminal_input_clears_the_mark,
test:crates/farhelm-helm/src/sessions_tests.rs::only_a_restoring_clear_counts_as_attention_on_the_permission_route,
test:crates/farhelm-helm/src/attention.rs::a_refresh_clears_the_marks_of_ended_and_vanished_sessions_only, review

### R-C0QKK: Notification read and cleared marks

Beyond R-AHHN1 (read and cleared state is kept by the helm and shared by every client): the table sits beside
`session_seen`, keyed and cleaned up the same way. The two endpoints are `PUT /api/sessions/{id}/notifications/read` and
`PUT /api/sessions/{id}/notifications/cleared`, each taking `{"through": N}`.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::notification_routes_read_then_clear_through_the_listing,
test:crates/farhelm-helm/src/sessions_tests.rs::notification_marks_land_while_the_host_is_down

### R-KH73H: Notification marks only rise

The clamp means a mark can never cover an entry that arrives later.

enforced_by: test:crates/farhelm-helm/src/store.rs::notification_marks_only_rise_and_a_clear_also_reads,
test:crates/farhelm-helm/src/sessions_tests.rs::notification_marks_are_clamped_to_the_newest_known_entry, review

### R-KPMHA: Notification rows for the UI

The read mark lets the UI tell unread from read.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::notification_marks_drop_cleared_entries_and_cap_the_rest

### R-RJ7AZ: The pin route

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::pin_route_round_trip_changes_only_on_real_writes,
test:crates/farhelm-helm/src/sessions_tests.rs::pin_route_succeeds_on_an_unreachable_host

### R-CAERH: The pin-order route

The body is `{neighbor: full_session_reference, placement: "before" | "after"}`. Known includes cached sessions on
unreachable hosts; a missing pin is a 409 refusal.

Why: a neighbor stays meaningful when filters or a display hold hide or rearrange rows; an index would not.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::pin_order_route_moves_relative_to_a_neighbor_and_notifies_once,
test:crates/farhelm-helm/src/store.rs::session_pin_moves_refuse_stale_keys_and_roll_back_failed_writes

### R-M7TXH: Group-aware moves check both areas

enforced_by: test:crates/farhelm-helm/src/store.rs::session_groups_move_pins_between_areas_and_reject_stale_area, review

### R-9J9CJ: The group model

Beyond R-VF6NP (a session belongs to at most one group).

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_87_adds_session_groups_without_reordering_existing_pins,
test:crates/farhelm-helm/src/store.rs::session_groups_share_roster_and_inherit_pins

### R-6A6WQ: Group ids are never reused

enforced_by: review

### R-39DH9: Group names

Beyond R-GFF08 (the helm refuses a name another group already has, ignoring case): uniqueness uses Unicode case folding,
and a name is at most 256 bytes.

enforced_by: test:crates/farhelm-helm/src/store/session_groups.rs::group_names_trim_fold_and_bound_the_stored_name
