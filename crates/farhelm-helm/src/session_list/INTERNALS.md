# The helm's session list and viewer marks: internals

Rules for changing the session cache, the list builder (`crates/farhelm-helm/src/aggregate.rs`), the shared cache rules
(`crates/farhelm-helm/src/session_cache.rs`) and the viewer-state tables with their timers and clearing paths
(`crates/farhelm-helm/src/attention.rs`, `crates/farhelm-helm/src/session_mute.rs`, and the table code under
`crates/farhelm-helm/src/store/` this module claims). The tables themselves are created and migrated by the helm store.

## Summary

**The session cache**

- R-W8FW7: The helm caches each host's last listing in `helm.db` as `SessionInfo` JSON whose decode ignores unknown
  fields, so rows cached before protocol 77 still read. A cached direct Error without a run identity still lists as
  Error. Actions requiring that identity must refuse.
- R-S3SEB: Cached session rows that still carry the removed `source_profile` member keep listing; the member is ignored,
  and the cache is not rewritten for it.
- R-500CV: A refresh is one `ListSessions` request followed by one identity-bound replacement of that host's cache
  slice.
- R-F7V95: Each successful refresh replaces a host's cache in one transaction, writing only rows that changed; a refresh
  with nothing new writes nothing.
- R-X2PC1: A failed refresh records the failure and keeps the previous cache; it never wipes it.
- R-Z06T2: Removing a host cascades its cache rows.
- R-H1NR7: Adopting a new identity at a known destination purges that host's cache in the same transaction as the
  identity write.
- R-Z3GK6: A cache write carries the identity it was produced under and is checked against the stored identity in the
  same transaction.
- R-KN8H1: A host whose supervisor reports no identity, with none on record either, connects and serves live but writes
  no cache; a recorded identity meeting an identity-less hello fails closed (R-61YQM).
- R-61YQM: An identity-less host with no recorded identity is served from manager memory only while connected; its rows
  vanish when it disconnects.
- R-1CGAR: A host listing one id twice has its whole refresh refused (previous cache kept); direct duplicate-row writes
  roll back.
- R-327YV: A host's cap flag is stored with its cache (`hosts.cache_truncated`, same transaction), not with its
  connection.
- R-AMVY9: An undecodable cache row is dropped from reads and counts with a warning; a corrupt registry row fails
  `list_hosts` loudly.
- R-NPGCW: `session_cache` keeps `created_at` as a cross-check that a read applies to the decoded payload.
- R-CPAG8: Helm schema 29 removes the retired archive column and strips the retired member only from valid object
  payloads; malformed and non-object payload bytes stay untouched.
- R-TA3J8: Stale mutation replies merge `last_work_started_at` by maximum in the helm's memory and durable caches, so it
  never moves backward.
- R-FPCJ7: Old helm cache JSON without the work-start field is not migrated: its decode default and the creation-time
  fallback apply until an authoritative refresh.
- R-DGZFS: For the same agent a mutation reply's provisional `unknown` status preserves the cached status, a cached
  authoritative `unknown` mark, restart and background work flags and the failed run's identity on a direct Error. An
  authoritative `unknown` about that agent replaces them regardless of launch order. A definite reply from an older
  launch keeps the cached status and flags. Even a definite Rename reply keeps cached authoritative `unknown` with its
  flags (R-PR742). When a listing names a different agent, take its status, flags and failed run as they are. Do the
  same for a mutation reply unless it carries an older launch number. From another agent's older mutation reply keep
  only a Rename's title and the session's recency maxima (R-86HKJ), even on authoritative `unknown`.
- R-2WM17: After its epoch bump a mutation write keeping a definite status over provisional `unknown` wakes that host's
  refresh. Recording Rename wakes it immediately for the post-write check in R-611TM, even with a definite reply.

**Building the list**

- R-5JN3H: Both listing assembly paths read the registry before the session snapshot, so a straddling retarget can only
  produce a safe mismatch.
- R-VMB04: The helm neither validates nor relies on a supervisor's list order; it sorts the union of all rows itself per
  request.
- R-NX5P0: Sorting happens in memory over the whole merged fleet on every request; the only stored activity-order value
  is a mute's held key.
- R-JZ83D: The whole-list reply costs per-request work that grows with the fleet (decoding every cached payload); this
  is accepted.

**Viewer-state tables**

- R-9T31D: Per-session seen state lives in its own `session_seen` table keyed by (host_id, session_id), not as a
  `session_cache` column.
- R-ZHCRA: Seen rows survive retargeting and adoption of their host entry and cascade away when the entry is removed.
- R-E3168: `session_seen` stores `seen_activity_at` (the host activity stamp, or a timed mute's deadline if that is
  earlier, R-5PHKR) alongside `seen_marked_at` (the helm's nullable wall-clock time of the mark, advanced only while the
  host is connected and its last refresh succeeded), accepting R-ZYMSN's clock-skew and unreachable-host gaps.
- R-DNNJY: Finished work stays seen if its last dated observation falls in the same whole second as a mark-read, or if a
  terminal finishes after the mark without another sample that dates activity before it reads idle (accepted gap).
- R-17B85: A session that vanishes from its host's listing without a helm Delete leaves its seen row until the host
  entry is removed (accepted gap).
- R-YR551: Upgrading to helm schema 63 keeps a legacy viewer-state row only when exactly one cached host claims its id;
  ownerless or multiply claimed rows are dropped.
- R-Z7KQJ: The schema 63 migration cannot recover a live contested marker forgotten at restart, since those were never
  persisted (known gap).
- R-VPW6S: Mutes live in `session_mutes` keyed by the pins' (entry, session) pair; a row holds an optional ms deadline,
  the held work-start key, and after unmute the stamp observed at unmute.
- R-M52H9: Blocked marks live in their own `session_blocked` table keyed by (entry, session) with the latest report time
  and the reporting agent's ID (absent for a session's first agent) and launch number, outside `session_seen` and the
  cache.
- R-5D6N1: Pins live in `session_pins` keyed by (host_id, session_id) with a NOT NULL signed position.
- R-KYY30: The 73→74 upgrade seeds pin positions from the oldest positive cached creation time, then unknown times, ties
  by (host_id, session_id); a version-only rewind keeps existing positions.
- R-M7A94: Pins cascade on host removal, survive retarget and adoption, are cleared on Delete, and tolerate bounded
  stray rows from other deletion paths without a reaper (accepted gap).

**Mutes**

- R-5PHKR: Ending a mute, by request or timer, advances both `seen_activity_at` (for a timer, no further than the
  deadline) and `seen_marked_at` (to the helm's clock when the mute ended, while the host is connected) and releases the
  mute in one transaction; a timer expiry with no remaining observation releases it without advancing seen (R-XPFWZ).
- R-5AX54: The mute timer subscribes to the fleet revision before reading the earliest deadline, and wakes for a
  revision or that deadline.
- R-XPFWZ: Timed unmute uses the helm's last servable observation, read in the mute transition's transaction; with none
  it ends the mute without advancing seen; it matches the observed deadline.
- R-KSS5D: Mute expiry checks also run at helm start, and with a deadline armed the timer checks wall time at least once
  a minute.

**Blocked marks**

- R-WS4A4: The store's in-memory set of blocked keys is always a superset of the table, so clearing paths answer "not
  blocked" without SQLite; a failed seed read makes it answer "may be blocked".
- R-QFDQ8: The terminal clearing path reads only frame tag and mouse fields (a direct-agent input's `t` tag alone) and
  clears on its own per-session task (one at a time, retry no sooner than 5 s after failure), so typing never waits on
  the database; the relay forwards the frame unchanged (R-4DZA6). The same input verdict resets host idle time in memory
  (R-AM9XZ). A forwarded manual compaction counts even on later refusal.
- R-7GK73: Every blocked-mark removal, including replacement by another agent's mark, ends in `attention::cleared_marks`
  (revision bump and withdrawal of the former agent's blocked alert). Host-entry removal cascades instead, so
  per-session state hung there must also drop with the host.
- R-1CJ8X: Both attention kinds and each counted terminal input frame go to `Alerts::note_attention`, which withdraws
  the session's alerts during their grace period.
- R-T0W1T: A trailing interaction send carries the latest interaction's age, and the helm withdraws only alerts that
  began by receipt minus that age.

**Pin order and groups**

- R-X8CSF: A new pin appends after the stored maximum; retries keep its position, unpin and re-pin appends again, and
  only an overflowing maximum triggers compaction in the same transaction.
- R-DKDY8: A pin move reads the full stored set (including invisible pins), moves the pin beside its neighbor and
  renumbers from zero in one transaction; ties and gaps normalize even when the requested adjacency already holds, and a
  present self-move does nothing.
- R-S3T13: The fleet revision advances when a position or membership changes; the router keeps the write and event going
  after a client disconnects, and a failed write rolls back.
- R-BCZ3G: Pin positions are one sequence across all areas; group order and pin order share neighbor placement,
  renumbering and overflow-safe append, differing only in SQL keys and tie breaks.
- R-K7XVW: Cross-area drag uses the pin move transaction; a drop with no visible neighbor uses the membership write with
  a source-area check; menu moves and Ungroup append existing pins in the same sequence.
- R-8776G: A complete refresh may clear membership for a session gone from the same host installation's cache; a cut
  list or an adoption does not prove absence.

**Replace and Delete**

- R-GBQAC: Replace copies an active mute, the pin and group membership in one transaction before deleting the original.
  What an original that has already left the list has lost of them is copied as it was when Replace began.
- R-5PSB5: Replace copies the source pin and position to the new id before requesting the source's deletion; ties are
  ordered by (position, host_id, session_id).
- R-4NS6X: Replace holds a per-session deletion mark from the viewer-state copy through cleanup, so no viewer write
  lands on the source after the copy.
- R-3G2F9: Confirmed Delete clears the mute and any held key before clearing the seen stamp.
- R-FT2PX: Deleting a session drops its `session_seen` row explicitly.
- R-YYFAZ: Delete clears group membership in the viewer-state cleanup and host removal cascades it; both remove empty
  groups without a sweeper.

## Rules

### R-W8FW7: Cached rows decode across versions

Rows cached before protocol 77 still carry a terminal kind; the decode must keep ignoring such unknown fields. A cached
direct Error can lack a run identity. It still lists as Error and any action requiring the identity must refuse until
the user acts on a row with one (R-399SH).

enforced_by: test:crates/farhelm-proto/src/lib.rs::a_session_cached_with_terminal_kinds_still_decodes,
test:crates/farhelm-proto/src/lib.rs::a_direct_error_requires_positive_evidence_of_the_same_failed_run,
test:crates/farhelm-helm/src/store.rs::cached_tabs_survive_removal_of_child_samples

### R-S3SEB: Rows from the profile era still list

Sessions created from a profile were cached with a `source_profile` member, which profile removal deleted from
`SessionInfo`. The decode ignores it, so such rows stay in the list without a cache rewrite.

enforced_by: test:crates/farhelm-helm/src/store.rs::migrating_from_v35_drops_profiles_and_keeps_profiled_cached_sessions

### R-500CV: One request and one replacement per refresh

The reply to the single `ListSessions` carries the host's whole list; that host's whole cache slice is then replaced in
one identity-bound write. Report reconciliation stays on the supervisor's timer rather than multiplying with polls and
hints.

Why: one request per refresh bounds round trips and terminal-state reads.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_refresh_is_one_list_request

### R-F7V95: Wholesale in meaning, not in writes

A session dropped from the host's live list is dropped from its cache too. The one transaction, never a partial mix,
compares each fresh row with the stored one and writes only what differs: an insert for a new id, an update for a
changed row, a delete for a departed one.

Why: rewriting every row on every refresh cost work that grew with the fleet for no change
(`lore/2026-11-26-desktop-idle-cpu.md`).

enforced_by: test:crates/farhelm-helm/src/store.rs::replace_host_sessions_writes_only_what_changed,
test:crates/farhelm-helm/src/manager.rs::a_refresh_replaces_the_cache_with_the_whole_list

### R-X2PC1: A failed refresh keeps the cache

Why: the cache answers "what did this host have, last we knew" while it is unavailable; clearing it on failure would
destroy that answer when it is the only one, and make a transient failure look like "no sessions".

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_failed_refresh_keeps_the_previous_cache,
test:crates/farhelm-helm/src/manager.rs::a_connection_lost_during_a_refresh_keeps_the_previous_cache

### R-Z06T2: Host removal cascades the cache

enforced_by: test:crates/farhelm-helm/src/store.rs::remove_ssh_host_cascades_its_session_cache

### R-H1NR7: Adoption purges the cache

Why: the old identity's cached sessions belong to another install, which may still be running elsewhere (R-VDHBP).
Carrying them forward would misattribute one install's history to another.

enforced_by: test:crates/farhelm-helm/src/store.rs::adopt_identity_purges_only_that_hosts_cache,
test:crates/farhelm-helm/src/store.rs::adopt_identity_rolls_back_wholly_if_the_purge_fails

### R-Z3GK6: Cache writes are identity-bound

This closes the window where a refresh already in flight when a user adopts a new identity could land after the
adoption's purge and repopulate the cache with the dead install's sessions.

enforced_by: test:crates/farhelm-helm/src/store.rs::replace_host_sessions_rejects_a_stale_identity

### R-KN8H1: No identity, no cache

The identity binding has nothing to bind to.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_host_reporting_no_identity_connects_but_caches_nothing

### R-61YQM: Identity-less hosts serve from memory

Beyond R-KN8H1: a supervisor reporting no identity, against a registry row with none on record either, keeps its
refreshes in the connection manager's memory, merged into the list and the owner lookup from there. They serve while it
is connected and vanish when it is not, since there is no durable copy to stand behind. A row that does have a recorded
identity meeting an identity-less hello is a different case and fails closed (the manager's identity rules).

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::an_identity_less_hosts_sessions_serve_while_connected_and_vanish_after

### R-1CGAR: Duplicate ids

Beyond R-YC0FY (a reply with a duplicate id is refused whole): direct writes of a duplicate row roll their transaction
back.

enforced_by: test:crates/farhelm-helm/src/store.rs::replace_host_sessions_rolls_back_a_mid_batch_failure

### R-327YV: The cap flag lives with the cache

The flag is written in the same transaction as the rows it describes, because the cut rows go on being served stale in
every non-connected state and across a helm restart, and the product forbids presenting a cut list as the whole one in
any of them. The one host with no cache (an identity-less supervisor serving from the actor's memory) carries its flag
on the snapshot beside its rows, and both vanish with the connection.

enforced_by: test:crates/farhelm-helm/src/store.rs::a_cut_lists_flag_is_kept_with_the_cache_and_survives_a_reopen,
test:crates/farhelm-helm/src/sessions_tests.rs::a_capped_hosts_notice_survives_the_host_going_down_and_a_helm_restart

### R-AMVY9: Undecodable cache rows and corrupt registry rows

Reads of the two tables deliberately differ. A cache row that does not decode is dropped from the read with a warning
naming the host and session rather than failing the read. It is in neither count, so `total` and `matching` describe
rows a client can see and "Showing 4 of 5" never appears over a row nobody can render. A corrupt registry row still
fails `list_hosts` loudly.

Why: cache rows are last-known display data, not authority; the registry is the authority for which hosts exist at all.

enforced_by: test:crates/farhelm-helm/src/store.rs::cached_rows_skips_a_poisoned_blob_and_serves_the_rest,
test:crates/farhelm-helm/src/store.rs::cached_sessions_skips_a_poisoned_blob_and_serves_the_rest,
test:crates/farhelm-helm/src/store.rs::list_hosts_fails_loudly_on_a_corrupt_kind_bypassing_the_check, review

### R-NPGCW: The created_at cross-check

enforced_by: review

### R-CPAG8: The archive removal keeps malformed payloads

Why: so the migration does not turn pre-existing corruption into invented data.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_28_cache_rows_keep_their_visible_payload_and_malformed_bytes

### R-TA3J8: The work-start stamp never moves backward

Delayed request traffic cannot move a later supervisor observation backward.

enforced_by: test:crates/farhelm-helm/src/store.rs::a_mutation_reply_never_walks_recency_keys_backwards,
test:crates/farhelm-helm/src/manager.rs::an_in_memory_reply_never_walks_recency_keys_backwards

### R-FPCJ7: Old helm caches are not migrated

Beyond R-913E1 (creation time is the stable fallback where there is no work-start observation): old helm cache JSON
without the field keeps its serde default and the creation-time fallback until an authoritative refresh arrives.

enforced_by: test:crates/farhelm-proto/src/lib.rs::effective_work_start_falls_back_stably_and_saturates, review

### R-DGZFS: A provisional unknown never overwrites a definite status

This applies when recording a mutation reply for the same agent. Create replies and a terminal's Restart reply always
carry a provisional `unknown`: it means "not yet known" (the terminal exists but the agent's exec inside it has not been
observed), not "not running". List and rename replies, and a direct agent's Restart reply, compute a fresh status, which
can be a provisional `unknown` too, as while a direct agent's new runtime is still connecting (R-N0Z5E). No provisional
`unknown` mutation reply overwrites a definite status, its `restart_settling`, `has_background_work` and
`background_work_unknown` flags, a direct Error's failed run, or a cached authoritative `unknown` mark. An authoritative
`unknown` about the same agent replaces them all regardless of launch order. A definite status replaces them unless the
reply carries a lower launch number (R-86HKJ) or a Rename would clear a cached authoritative `unknown`. A whole-host
listing carrying provisional `unknown` clears only a cached authoritative `unknown` mark while still keeping a cached
definite status and its flags (R-PR742). Keeping a direct Error also keeps the failed run that produced it. Substituting
the identity of a Restart's new run could authorize stopping that run from the previous one's Error.

enforced_by: test:crates/farhelm-helm/src/session_cache.rs::only_a_provisional_unknown_keeps_the_previous_status,
test:crates/farhelm-helm/src/session_cache.rs::provisional_reply_preserves_background_work_and_gaps,
test:crates/farhelm-helm/src/session_cache.rs::only_a_provisional_mutation_keeps_cached_authoritative_unknown,
test:crates/farhelm-helm/src/session_cache.rs::rename_keeps_status_loss_in_either_order,
test:crates/farhelm-helm/src/store.rs::a_late_rename_preserves_durable_status_loss_until_a_provisional_listing,
test:crates/farhelm-helm/src/manager.rs::a_late_rename_preserves_identity_less_status_loss_until_a_provisional_listing,
test:crates/farhelm-helm/src/store.rs::an_authoritative_unknown_replaces_a_cached_exit_through_both_writers,
test:crates/farhelm-helm/src/sessions_tests.rs::a_reply_carrying_unknown_never_erases_a_known_status

### R-2WM17: Keeping a definite status wakes the refresh

The wake is refresh-only: it cuts short the wait between drains and touches nothing else (unlike the retry verb, which
drops the connection and re-enters the retry ladder). The first attempt need not wait for the poll. A list already in
flight cannot settle the write, and another mutation can overtake even the next attempt.

Why: it keeps a restart of an exited session from reading `exited` afterwards.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_restart_that_cannot_improve_the_status_wakes_the_refresh,
test:crates/farhelm-helm/src/manager.rs::rename_retries_failed_and_discarded_refreshes_without_a_hint

### R-5JN3H: Registry before snapshot

The identity is a second read beside the session snapshot and cannot be atomic with it. Reading the registry first means
a retarget straddling the reads yields a stale identity on fresh content (a mismatch, with a safe fallback) rather than
a fresh identity on stale content, which would be a false match onto the wrong machine.

enforced_by: test:crates/farhelm-helm/src/aggregate.rs::a_retarget_between_the_identity_read_and_the_snapshot_fails_safe

### R-VMB04: Supervisor list order is not relied on

The union covers cached and in-memory rows alike, so an unsorted or differently sorted reply costs nothing and the host
that serves from memory needs no special handling.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_supervisors_reply_order_is_accepted_and_resorted_per_request,
test:crates/farhelm-helm/src/sessions_tests.rs::an_identity_less_hosts_rows_are_reordered_into_the_requested_order

### R-NX5P0: Sorting in memory

enforced_by: review

### R-JZ83D: The accepted cost of whole-list serving

Accepted outright. The decode work is bounded per host (up to `LIST_SESSIONS_CAP` rows from every cache-serving host,
before the merged output is cut back to one cap), which at the product's scale of a few hosts is a few hundred JSON
decodes per request.

enforced_by: review

### R-9T31D: The seen table

Seen state is the idle dot's grey/blue split and the read/unread toggle.

Why: `session_cache` is replaced wholesale by each refresh, which would have to carry forward a viewer fact the
supervisor never reported.

enforced_by: review

### R-ZHCRA: Seen rows follow the host entry

Beyond R-JM5AR (viewer state belongs to the host entry): the host number names the durable registry entry, so
retargeting and adoption preserve the state, and a foreign key to `hosts` with `ON DELETE CASCADE` removes it with that
entry.

enforced_by: test:crates/farhelm-helm/src/store.rs::viewer_state_is_paired_and_follows_only_the_entry_lifetime

### R-E3168: Seen is an activity stamp and a mark time

Beyond R-S6QD9 (the seen record is an activity stamp plus the helm time it was marked): `seen_activity_at` is the host
activity stamp the mark was given, and comparing a later stamp against it from the same host involves no clock. The
exception is a mute that ended by its timer while the session's latest activity was dated after the deadline: it stores
the deadline's second on the helm's clock (R-5PHKR), and comparing against that carries the clock skew R-ZYMSN accepts.
The relative-age column reads an activity stamp for the same reason. `seen_marked_at` is the helm's Unix-seconds
wall-clock time of the latest mark or unmute taken while the session's host was connected. It stays `NULL` while a row
was last marked before schema 110 or only while its host was not connected, until the next connected mark. It only moves
forward, and Mark unread deletes it with the row.

A mark taken while the host is not connected (the route, the manual Unmute and the timer alike) writes the activity
stamp but keeps the stored mark time: the helm has not fetched that host's newest activity, and a mark time taken then
would make activity from before it read as seen when it arrives, although nobody saw it (the unreachable-host gap
R-ZYMSN accepts). In these seen rules a host counts as connected only while its last session refresh succeeded: one
whose first refresh after reconnecting has not finished, or whose refreshes are failing, still serves the old cached
list.

Why: a supervisor holds a working session's activity back and publishes it later with the time it was sampled (R-QRGDS),
so a stamp alone cannot tell activity sampled before a mark from activity after it. The mark time can, at the price of
comparing the host's clock with the helm's, which R-ZYMSN accepts.

enforced_by: test:crates/farhelm-helm/src/store.rs::mark_seen_and_clear_seen_round_trip,
test:crates/farhelm-helm/src/store.rs::the_seen_mark_time_only_moves_forward_and_alone_is_no_change,
test:crates/farhelm-helm/src/store.rs::schema_110_adds_the_seen_mark_time_to_existing_records_unset,
test:crates/farhelm-helm/src/sessions_tests.rs::mark_read_on_an_unreachable_host_records_no_mark_time,
test:crates/farhelm-helm/src/session_mute.rs::a_timed_expiry_on_an_unreachable_host_records_no_mark_time,
test:crates/farhelm-helm/src/session_mute.rs::a_timed_expiry_leaves_output_after_the_deadline_unseen, review

### R-DNNJY: Same-second and unsampled finishes

A session that goes idle or changes status publishes its held activity at once, but `last_activity_at` and
`seen_marked_at` are whole Unix seconds. Work whose last dated observation shares the mark-read's second therefore stays
seen. So does a sampled terminal's turn that finishes after a mark-read before another sample dates activity, since idle
never dates activity (R-R1Z4Y). These cosmetic gaps are accepted. Fixing them would require sub-second stamps or dating
idle readings.

enforced_by: review

### R-17B85: Stray seen rows

Accepted gap: garbage bounded by the number of sessions that ever existed, at a few dozen bytes each.

enforced_by: review

### R-YR551: Re-keying legacy viewer state

Beyond R-JM5AR (viewer state belongs to the session on its host entry): the schema 63 upgrade re-keys `session_seen`,
`session_pins` and `session_notification_marks` from bare ids to `(host_id, session_id)`. Each table is rebuilt in the
schema transaction; hosts and their cache are retained.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_63_attributes_only_uniquely_cached_viewer_state

### R-Z7KQJ: Forgotten contests

Known gap: live contested markers were never persisted, so the migration cannot recover a contest forgotten at restart.

enforced_by: review

### R-VPW6S: The mute table

Beyond R-RHKJX (the product's mute sort behavior): an active row has a fixed Unix-millisecond deadline or none, and the
work-start key held while muted. An ended row also has the work-start stamp observed at unmute, so the list uses the
held key and second group until the live stamp advances. Connected Waiting uses the live key and first group throughout.

enforced_by: test:crates/farhelm-helm/src/store.rs::mute_deadlines_hold_order_and_copy_with_pins

### R-M52H9: The blocked table

The time stored is the helm's Unix-millisecond time of the latest report.

Why: a seen row requires a stamp and Mark unread deletes it; the cache is replaced by every refresh.

enforced_by:
test:crates/farhelm-helm/src/store/session_blocked.rs::a_mark_is_set_once_read_back_cleared_once_and_survives_reopening

### R-5D6N1: The pin table

enforced_by: review

### R-KYY30: Seeding pin positions

The step rebuilds the presence-only table with the same DDL as fresh creation. Missing cache rows and nonpositive times
are unknown; the separately recorded creation time does not depend on decoding the cached JSON.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_74_seeds_pin_order_and_preserves_it_on_rewinds

### R-M7A94: Pin row lifetime

Beyond R-JM5AR: pins follow the same lifetime as `session_seen` rows.

Accepted gap: stray pin rows from deletion paths other than the helm's Delete stay, bounded, with no reaper.

enforced_by: test:crates/farhelm-helm/src/store.rs::viewer_state_is_paired_and_follows_only_the_entry_lifetime, review

### R-5PHKR: Ending a mute marks the session seen

Beyond R-QCJP5 (when a mute ends, including by expiry, the helm marks the session seen through its current activity):
for a timer, that is the activity up to the deadline, so output after it stays unseen even when the helm knew of it
before the timer ran, unless a mark already covers it; on a host whose clock runs ahead of the helm's, output from just
before the end can stay unseen too (R-ZYMSN). The seen advance, its mark time and the release share one transaction. The
mark time is the helm's clock when the mute ended: the request's own second for Unmute, and the deadline's second for a
timer, never the second the timer ran, which after a suspend or a helm restart can be hours later. So activity a
supervisor held back from before the end does not turn the session unseen once published, while output after it that
reaches the helm only after the expiry still does. A host that is not connected records no mark time (R-E3168).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mute_route_shares_state_and_unmute_marks_seen,
test:crates/farhelm-helm/src/session_mute.rs::startup_expires_a_due_mute_without_a_client,
test:crates/farhelm-helm/src/session_mute.rs::a_timed_expiry_dates_its_mark_by_the_deadline_not_the_scan,
test:crates/farhelm-helm/src/session_mute.rs::a_timed_expiry_on_an_unreachable_host_records_no_mark_time,
test:crates/farhelm-helm/src/session_mute.rs::a_timed_expiry_leaves_output_after_the_deadline_unseen

### R-5AX54: Subscribe before reading the deadline

A revision that lands between the query and the wait, such as a new mute, still wakes the timer, because the
subscription already exists.

enforced_by: review

### R-XPFWZ: The timed unmute

The cache read shares the mute transition's transaction, so a refresh cannot advance activity between the observation
and the write. Matching the observed deadline lets a newer mute survive.

enforced_by: test:crates/farhelm-helm/src/store.rs::mute_deadlines_hold_order_and_copy_with_pins, review

### R-KSS5D: Expiry at start and after clock changes

Why: clock adjustments or suspend.

enforced_by: test:crates/farhelm-helm/src/session_mute.rs::startup_expires_a_due_mute_without_a_client, review

### R-WS4A4: The in-memory blocked set

The set is seeded at open and changed only inside the connection calls that write the table: a key enters before its row
and leaves after it. A failed read at open does not refuse the open; clears then go to the database until a later
connection call reads the table and completes the set.

enforced_by:
test:crates/farhelm-helm/src/store/session_blocked.rs::clearing_an_unmarked_session_never_waits_on_the_database,
test:crates/farhelm-helm/src/store/session_blocked.rs::an_unreadable_seed_leaves_every_key_clearable_until_it_completes

### R-QFDQ8: The terminal clearing path

Each input frame the terminal WebSocket forwards that the user's hand produced clears the session's blocked mark: keys,
text, paste parts and mouse button reports count, while focus reports, wheel reports and mouse motion with no button
held do not. To tell them apart the path reads only the frame's tag and mouse fields, never its text, and the relay
forwards the frame whole and unchanged whatever the verdict (R-4DZA6). Each counted frame also goes to the ntfy sender's
attention hook, which withdraws the session's held waiting and blocked alerts during their grace period (R-1CJ8X).

On a direct-agent stream the path reads only the message's `t` tag, never the prompt text, permission or question answer
or setting. `send_prompt`, `respond_permission`, `respond_question`, `stop`, `new_conversation` and `compact` count when
forwarded, even on later refusal. `set_config_option` and `set_mode` do not, and an undecodable message does not.
`respond_question` counts whether it submits, declines or cancels, which the path doesn't read. `stop` counts whatever
its target, including a waiting prompt or a manual compaction. The path doesn't read that target. The verdict runs on
the same non-blocking per-session path as a grid frame's. A `/clear` that restores permissions comes through the
permission route instead and starts that path itself (R-X79PX).

The same verdict resets the host's idle clock (R-AM9XZ). Recording input takes no database or fleet feed write. An
attention route call, including a switch to a session, does not count as terminal input.

The input task clears only the report the in-memory gate held when the helm forwarded the input. Another agent can take
the same session and report a block before that task runs. Check the report again inside the write transaction.

enforced_by: test:crates/farhelm-helm/src/attention.rs::terminal_clears_run_one_at_a_time_and_space_out_retries,
test:crates/farhelm-helm/src/attention.rs::only_counted_input_resets_host_idle_time_without_a_feed_bump,
test:crates/farhelm-helm/src/ntfy_tests.rs::attention_keeps_a_held_alert_from_being_sent,
test:crates/farhelm-helm/src/attention.rs::only_acting_on_the_agent_counts_as_direct_attention,
test:crates/farhelm-helm/src/attention.rs::every_direct_agent_input_variant_has_a_known_tag

### R-7GK73: One exit for a blocked mark

Every removal, including the cap's evictions, ends in `attention::cleared_marks`, which bumps the fleet-events revision
and withdraws the held blocked alert of the agent whose mark it was. Another agent's report that replaces the mark also
removes the old mark in this sense. The new agent can already have an alert of its own by the time the withdrawal runs.
A host entry's removal is the exception: its rows cascade away without passing through it. For the alerts, the two paths
that abort a removed host's actor (`ConnectionManager::stop_actor` and the registry reconcile, through
`Alerts::cancel_host`) do that drop.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::a_cleared_mark_withdraws_its_held_blocked_alert,
test:crates/farhelm-helm/src/store/session_blocked.rs::removing_a_host_removes_its_marks, review

### R-1CJ8X: Attention reaches the alert sender

Beyond R-8XZ82 (attending to a session withdraws its alerts during their grace period): the helm's hook for it is the
ntfy sender's `Alerts::note_attention`. A switch withdraws only alerts for the agent the app showed (R-7MAKJ).

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::attention_since_an_alert_began_withdraws_it,
test:crates/farhelm-helm/src/ntfy_tests.rs::a_replacement_can_notify_before_the_host_lists_it, review

### R-T0W1T: Dated interaction sends

An alert that began between the interaction and the send is not withdrawn by evidence the user never gave.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::attention_dated_in_the_past_withdraws_only_what_began_by_then

### R-X8CSF: Appending a pin

Beyond R-D1N9C (Pin to top adds at the bottom of the pinned area; pinning again appends): compaction, when the maximum
would overflow, happens before the append in the same transaction.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_pin_positions_append_and_repin_at_the_bottom,
test:crates/farhelm-helm/src/store.rs::session_pin_append_compacts_only_when_needed_and_rolls_back_on_failure

### R-DKDY8: Moving a pin

One store call under the existing connection mutex does the read and the writes. Ties and gaps normalize even when the
requested adjacency already holds; a present self-move does nothing. Later concurrent moves act on the earlier result.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_pin_moves_use_paired_neighbors_and_keep_hidden_pins,
test:crates/farhelm-helm/src/store.rs::session_pin_moves_normalize_ties_and_report_position_changes

### R-S3T13: Order writes and their events

Router ownership keeps the event attached to the write after a client disconnects.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_pin_moves_refuse_stale_keys_and_roll_back_failed_writes,
review

### R-BCZ3G: One placement mechanism for pins and groups

enforced_by: test:crates/farhelm-helm/src/store.rs::session_groups_share_roster_and_inherit_pins, review

### R-K7XVW: Cross-area moves

enforced_by: test:crates/farhelm-helm/src/store.rs::session_groups_move_pins_between_areas_and_reject_stale_area, review

### R-8776G: Forgetting departed members

This covers a session gone after a lost Delete reply too.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_groups_forget_departed_members_only_on_a_complete_refresh

### R-GBQAC: Replace copies viewer state first

Beyond R-AVVY5 (Replace and Replace with carry the mute to the new session, deadline included). Only active mute state
is copied. Replace reads all three before its create, and starts nothing if it cannot. If the source has left the helm's
list before the copy, for example because an agent deleted it during the create, whatever it has lost of the three by
then is copied as that reading had it. What it still has is copied as it is now. An unpin, unmute or ungroup made during
the create cannot be told from that loss, so it can be undone. A group that went with the source comes back under its
old ID, or the replacement joins a group that has taken its name since.

enforced_by: test:crates/farhelm-helm/src/store.rs::mute_deadlines_hold_order_and_copy_with_pins,
test:crates/farhelm-helm/src/store.rs::session_pins_round_trip_and_replacement_inheritance,
test:crates/farhelm-helm/src/store.rs::an_earlier_reading_counts_only_for_an_original_that_left_the_list,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replacement_keeps_the_group_pin_and_mute_of_an_original_deleted_meanwhile,
test:crates/farhelm-helm/src/sessions_tests.rs::a_host_without_an_identity_tells_a_deleted_original_from_an_unpinned_one,
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_that_cannot_read_the_viewer_state_starts_nothing

### R-5PSB5: Replace and the pin

Beyond R-CPW3S (Replace and Replace with carry the pin at its current position; Delete removes it): copying first means
a pin write failure leaves the source intact. If the deletion then fails, both survivors can be pinned at the same
position, which the total order `(position, host_id, session_id)` covers. A replay keeps existing replacement choices
and appends a pin if its area changes. Confirmed deletion clears the old pin like the other viewer metadata.

enforced_by: test:crates/farhelm-helm/src/store.rs::session_pins_round_trip_and_replacement_inheritance, review

### R-4NS6X: The deletion mark

Beyond R-GBQAC: membership is copied with the pin and active mute, and the mark makes a concurrent viewer write on the
source fail after the copy.

enforced_by: review

### R-3G2F9: Delete and the mute

enforced_by: review

### R-FT2PX: Delete and the seen row

The viewer row is independent of the cache.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_drops_viewer_state

### R-YYFAZ: Delete, host removal and groups

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::session_group_routes_keep_filtered_destinations_and_remove_empty_groups
