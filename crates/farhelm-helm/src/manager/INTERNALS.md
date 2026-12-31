# Hosts: internals

Rules for changing the host registry's storage and identity writes, the connection actors and their shutdown, the retry
ladder and deadlines, the removal hold and the in-memory environment seal record, how a connected host's session list is
refreshed, and the reconnection trail in the helm's log. The registry's tables live in the helm store
(`crates/farhelm-helm/src/store.rs`); the actors are in `crates/farhelm-helm/src/manager.rs`.

## Summary

**Registry storage and identity**

- R-Y5ZYK: An SSH row's optional `remote_farhelm` and `remote_state_dir` mean "use the remote's own default" when
  `None`, not "unset for now".
- R-R1B7Z: A `hosts` CHECK pins the local row's NULL destination and remote fields; partial unique indexes allow one
  local row, unique SSH destinations and one row per identity.
- R-46YC8: Reading a row whose entry UUID is missing or not canonical fails rather than inventing a replacement.
- R-JPS6M: A row's `host_identity` is NULL until first contact succeeds for that row, the local row included, except an
  imported SSH row. It keeps its exported identity unless that belongs to this machine, in which case it gets NULL.
- R-W3F3H: First contact records an identity only over NULL (a match is a no-op); a different stored identity is
  refused, unchanged, as a mismatch value.
- R-PHTF0: At most one registry row holds an identity, enforced by a partial unique index resolved inside the write's
  transaction; the loser shows as duplicate.
- R-S5F87: Identity writes carry the configuration the attempt was dialed under and are refused if the row does not
  match it when they commit.
- R-K7PC6: A cache write refused because the connection's identity is not the row's any more also ends that connection.
- R-0VR9F: The ensure-hosts JSON5 file is applied once at startup in one batch transaction
  (`HelmStore::ensure_ssh_hosts`), before serving begins; outside tests only the desktop app's agent builds set it.
- R-QG53M: The local dial failure names the socket and no remedy; the helm adds no hand-start command for its own
  machine.

**Connection actors and shutdown**

- R-H1KS5: There is one connection actor per registry row, local included, owning its transport connection, reconnect
  state machine and slice of the session cache.
- R-0H7FC: Manager shutdown is terminal: its flag is checked under the reconciliation lock, so a late reconcile adds no
  actors.
- R-VW8GB: Embedded-helm shutdown withdraws clients, cancels connection actors and joins their supervisors before
  returning, so connection leases drop while the runtime still exists.
- R-JK3NS: Tunnels have no child process, parent-death signal or platform-specific lifetime helper; they live and die
  with the in-process connection lease.

**Removal holds and environment seals**

- R-E8182: Removing a host whose removal deletes its machine first holds the host's connection actor: a not-connected
  state with no client is published, the actor is interrupted, removal waits until it parks, and nothing then makes it
  dial or publish.
- R-PM4WD: A dead actor's replacement inherits the hold and displayed state under the actor-map lock before it starts;
  its parking acknowledgement starts empty.
- R-2XDFW: Releasing or stopping a held actor addresses the current entry, so replacing the actor cannot end the host's
  hold.
- R-TYBE0: The removal hold lasts until the actor stops with the row; a failed removal releases it with a fresh retry.
- R-9WKD8: A sealed host stays in an in-memory seal record and always reads as Deleting with its failure and no client,
  whatever its connection does.
- R-5PPA5: At startup recorded seals load as pending before any host is published, and the finisher tries each once when
  it can take the lock, retrying a busy lock every 10 seconds.

**Retry ladder and deadlines**

- R-542A7: Active retries wait 1, 2, 4, 8, 15 and 30 seconds after an immediate attempt; then background re-probes run
  every 45 seconds, forever.
- R-DG7E9: A re-probe is a single attempt that keeps the host's current state; a fresh active window comes only where
  something changed: startup, losing a live connection (including Retry on a connected host), resolving a freeze, host
  edits (R-H7FQC), a container host's confirmed new address for its unconnected containers (R-S6JK2), provisioning
  attach, replacing a retired actor (R-2K0SM), an environment Resume, or a hold released with a fresh retry (R-TYBE0).
- R-8G6T1: Version-skewed entries are re-probed on the 45-second cadence, so an upgraded host resurfaces by itself.
- R-Y54PP: Identity-mismatch, duplicate, ownership refusal and sign-in needed are never re-probed on a timer; they wait
  for a user action.
- R-D77PC: One connection attempt has a 20-second budget covering recording that credential cleanup is due before a
  take-over (R-VFXDK), the transport, hellos, identity recording and the browser-link setting.
- R-6Y9YG: An expired ordinary attempt names the last observed connection stage, the step still pending before the dial,
  or the pre-hello stdout diagnosis on an SSH route (R-WAPH7). For a container's status check it also names the
  container host, with that host's connection state if it is a remote host that is not connected. The ladder and
  re-probe cadence carry on as for any failure.
- R-Z4DX3: Stage evidence is kept outside the cancelled attempt; local socket, waiting for hello and final setup are
  separate stages (detail).
- R-PGBW2: Active attempts publish stage changes through the changed-only host snapshot, guarded against retargeting;
  re-probes keep their state unless SSH asks a question.
- R-F15QJ: One cache refresh is bounded at 30 seconds; expiry drops the connection so the actor goes through its normal
  loss handling.

**Session list refresh**

- R-G5W07: The helm tracks activity per host, including raw listing changes that the session cache can hide. The idle
  timer's own provisioning lock never counts as activity. See detail for generation checks, guard lifetimes and timer
  wakes.
- R-7P9NS: A connected host's session list is refreshed on its supervisor's change hints; the fixed poll is only a
  30-second backstop (R-9HWHF).
- R-ZHA8A: The helm refreshes a hinted host at once unless a hinted refresh began under 200 ms ago, keeping at most one
  more pending, and enforces that gap itself.
- R-6D8FH: Only a hint's own wake waits out the gap; the backstop poll, a user's refresh and a nudge do not.
- R-PA1T9: A refresh a hint caused always raises a feed event, even when the cache compares equal.
- R-7TRZ7: A hint stays pending until a refresh that started after it completes; while one is pending, a refresh the
  helm discarded because one of its own seeded writes overtook it is retried as soon as the gap allows, not left to the
  poll. A discarded refresh never publishes success of its own: one that succeeded leaves the host's published refresh
  result as it was, and one that failed publishes the failure.
- R-9HWHF: The 30-second backstop poll raises an event only on change. It picks up missed hints (bugs) and hints delayed
  by saturation (accepted gap, R-B18YY).
- R-611TM: While connected, coalesce Rename checks per host until a successful listing begun after the latest such write
  is applied. A failed or discarded attempt leaves that check due again after 3 seconds unless another refresh runs
  sooner. A refresh that fails while a hint is pending retries after 3 seconds. A waiting session's ntfy alert gets a
  refresh at its deadline (R-49RWM), and enabling waiting alerts refreshes every host at once (R-KBGC5).
- R-68S0P: A supervisor that stays connected but stops answering is caught only when a refresh runs: up to about a
  minute on a quiet host (accepted gap).

**The reconnection trail**

- R-57E84: Every host actor runs inside a span carrying the host ID and kind, so the reconnection trail comes from span
  context.
- R-MTDDE: Adopting an identity and reconfiguring an edited host, decided outside the actor's span, attach the same host
  metadata explicitly.
- R-BZN5Z: A host's destination is attached to each log event, never carried in the actor's span.
- R-AXV8P: A host's phase transition is logged only when the phase changes, never on every republish.
- R-2PEHE: Only the host half of span-based diagnostics exists: session spans and resume's own trail are not built yet.

## Rules

### R-Y5ZYK: Remote fields default to the remote's own

These are the fields the first command-line host flags (`--remote-farhelm`, `--remote-state-dir`) carried.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::a_hosts_remote_fields_reach_the_transport_that_dials_it, review

### R-R1B7Z: Schema shape of the registry

Two distinct SQL mechanisms enforce two distinct invariants: the `hosts` table's own CHECK constraint pins the local
row's shape, and separate partial unique indexes enforce the cardinalities.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_index_rejects_a_duplicate_destination_bypassing_the_api,
test:crates/farhelm-helm/src/store.rs::schema_index_rejects_a_duplicate_identity_bypassing_the_api,
test:crates/farhelm-helm/src/store.rs::concurrent_double_open_mints_exactly_one_local_row

### R-46YC8: Entry UUID reads never invent one

enforced_by: test:crates/farhelm-helm/src/store.rs::host_entry_uuid_reads_refuse_corruption_and_sql_refuses_duplicates

### R-JPS6M: Identity starts unknown

The local row is minted with no identity and learns one the same way any other host does. A configuration import's SSH
rows carry the exporting helm's identity so first contact verifies the same machine and offers Take over (R-QPEP8); one
naming this machine's own identity arrives without it.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_first_contact_records_the_hosts_identity, review

### R-W3F3H: First contact never merges

Beyond R-NEN0F (the helm never silently merges hosts): identity recording is split into two operations, first contact
and adoption (R-B3258). The mismatch is a value the caller acts on, not an error.

Why: it makes silent identity merging structurally impossible at the storage layer.

enforced_by: test:crates/farhelm-helm/src/store.rs::record_first_contact_is_idempotent_for_a_matching_identity,
test:crates/farhelm-helm/src/store.rs::record_first_contact_leaves_a_conflicting_identity_unchanged,
test:crates/farhelm-helm/src/manager.rs::an_identity_mismatch_freezes_the_host_and_writes_nothing

### R-PHTF0: One holder per identity

This is a schema invariant, not a check the connection manager makes before writing. First contact and adoption resolve
the claim inside the same transaction as the write; a loser gets a typed outcome naming the row that holds the identity,
which the manager renders as the ordinary duplicate state.

Why: with check-then-record, two entries reaching one freshly installed supervisor could both see no twin and both
record; at the next helm start each would see the other as its twin and both would freeze as duplicates, so a live host
would appear zero times.

enforced_by: test:crates/farhelm-helm/src/store.rs::concurrent_first_contact_on_one_identity_has_exactly_one_winner,
test:crates/farhelm-helm/src/store.rs::adopt_identity_refuses_an_identity_a_rival_already_claimed

### R-S5F87: Identity writes are bound to the dialed configuration

Both identity writes (first contact and adoption) carry the connection-defining configuration (destination, remote
farhelm, remote state directory, Tailscale mode). Tearing down in-flight attempts on an edit narrows the window;
checking the dialed configuration inside the write's own transaction closes it.

Why: a hello that crossed the wire while the user was retargeting describes the old endpoint; committing its identity
under the new configuration would durably attribute one machine's identity to another.

enforced_by: test:crates/farhelm-helm/src/store.rs::identity_writes_are_refused_after_the_row_is_retargeted

### R-K7PC6: A refused cache write ends the connection

The next attempt asks the identity question again against the row as it now stands.

Why: every later refresh on that connection would be refused the same way, so keeping it up would show a host as
healthily connected while its stale list silently stopped advancing.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_refresh_under_a_superseded_identity_tears_the_connection_down

### R-0VR9F: The ensure-hosts file

The file (`HelmArgs::ensure_hosts`) lists hosts guaranteed to be registered. Outside tests, only the desktop app's agent
builds set it, from `FARHELM_DESKTOP_AGENT_ENSURE_HOSTS`. `ensure::ingest` validates the file all-or-nothing (R-7W95T)
and inserts missing rows in one startup batch transaction (`HelmStore::ensure_ssh_hosts`, R-408VG) before serving
begins, and the file is never consulted again.

enforced_by: test:crates/farhelm-helm/src/ensure.rs::a_fresh_file_registers_its_hosts_with_their_remote_fields, review

### R-QG53M: No hand-start remedy for the local host

`farhelm_common::supervisor_socket::connect` names the socket and no remedy.

Why: the desktop app starts that supervisor when it opens, so a hand-start command would be the wrong fix there.

enforced_by: test:crates/farhelm-helm/src/manager.rs::the_local_row_with_no_supervisor_says_so,
test:crates/farhelm-helm/src/manager.rs::a_remote_rows_refused_dial_is_never_the_local_supervisor_hint

### R-H1KS5: One actor per row

enforced_by: test:crates/farhelm-helm/src/manager.rs::sync_registry_starts_and_stops_actors_to_match_the_registry,
test:crates/farhelm-helm/src/manager.rs::sync_registry_starts_and_stops_the_actors_work_not_just_their_entries

### R-0H7FC: Shutdown is terminal

A reconcile that read the registry just before shutdown becomes a no-op instead of filling the map with actors nothing
can stop.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_shutdown_beats_a_reconciliation_that_is_already_running

### R-VW8GB: Embedded shutdown joins its actors

The embedded owner's shutdown receiver starts the serving teardown; the actors' supervisors await the actors before
teardown returns.

enforced_by: test:crates/farhelm-helm/src/manager.rs::shutdown_retires_a_retained_published_client,
test:crates/farhelm-helm/src/manager.rs::dropping_the_manager_stops_every_actor_and_closes_its_connections, review

### R-JK3NS: Tunnels need no lifetime helper

enforced_by: review

### R-E8182: Removal holds the actor first

This covers every removal of a host whose removal deletes its machine (a sandbox or container host, through
`DELETE /api/hosts/{id}` or the helm's own environment cleanup); an agent never removes one (R-91NWJ). An ordinary SSH
host's removal, and a configuration import's removal of every ordinary SSH host, hold nothing first: they stop the actor
by the committed ID after the deletion (R-74XK6). Forgetting a gone container host (R-S6JK2) deletes no machine, so it
holds nothing first either: it stops the actors of the host and its containers by the committed IDs. The manager
publishes the not-connected state with no client, interrupts whatever the actor was doing, and waits until it parks.
After the actor parks, neither a nudge nor retry time makes it dial or publish: the hold flag is checked inside the same
`send_modify` every actor publication takes.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::no_dial_or_client_while_the_sandbox_is_being_terminated,
test:crates/farhelm-helm/src/manager.rs::a_held_connection_dials_nothing_until_released

### R-PM4WD: A replacement actor inherits the hold

The inheritance happens before the replacement's start gate opens, and includes a hold acquired while Retry is reading
the registry. The parking acknowledgement belongs to the new task.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_hold_acquired_during_revivals_registry_read_is_preserved,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::retry_preserves_a_retired_hosts_removal_hold,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::registry_sync_preserves_a_retired_hosts_removal_hold

### R-2XDFW: Release and stop address the current entry

Release follows a failure and stop follows success.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::failed_removal_releases_the_replacement_actors_hold

### R-TYBE0: How long the removal hold lasts

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::failed_removal_releases_the_replacement_actors_hold,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_removal_that_cannot_finish_keeps_the_row

### R-9WKD8: The seal record

Beyond R-3XMAB (the seal is reported in every listing so the helm can finish a deletion after a lost reply): the record
holds each sealed host as pending or with its last destruction's failure. The manager's status reads report every host
in the record as `HostState::Deleting` with that failure and no client, whatever its connection does meanwhile (held,
released, reconnected or retired).

Why: the failure and its Retry cannot be lost, and nothing is routed to a supervisor that takes no new sessions.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_listed_seal_is_finished_by_the_helm_and_a_failure_waits_for_retry,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_remembered_seal_that_fails_at_startup_keeps_retry_available

### R-5PPA5: Seals at startup

Beyond R-TDR5H (after a helm restart, the helm makes one attempt to finish each remembered deletion as soon as it can
take the host): failures are left for Retry.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::startup_finishes_a_remembered_seal_on_a_suspended_sandbox,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_remembered_seal_that_fails_at_startup_keeps_retry_available

### R-542A7: The retry ladder and re-probe cadence

The active window is an immediate attempt plus six, spread over about a minute, and re-probing never gives up. The
cadences and deadlines are injectable so tests can drive real transports without waiting out production timescales.

Why: a host that comes back is noticed within about a minute of returning, while a fleet of down hosts costs a little
over one connection attempt per host per minute.

enforced_by: test:crates/farhelm-helm/src/manager.rs::active_retries_follow_the_ladder_then_settle_into_reprobing,
test:crates/farhelm-helm/src/manager.rs::a_returning_host_reconnects_on_the_reprobe_cadence

### R-DG7E9: Active window versus re-probe

The two regimes are distinct rather than one repeating ladder. A fresh active window is granted only where something
changed: startup, losing a live connection (including Retry on a connected host), resolving a freeze, editing a host's
connection fields (R-H7FQC), a container host's confirmed new address (R-S6JK2), for each container on it that is not
connected, whose own row did not change, provisioning's attach after starting or restarting a supervisor, replacing a
retired actor (R-2K0SM), a successful environment Resume, and releasing a hold that asks for a fresh retry: a failed
removal or environment delete (R-TYBE0), a failed suspend or resume, a Tailscale SSH mode change, a retarget whose
reconcile failed, and Tensorlake provisioning steps.

Why: an entry unreachable overnight reads as unreachable instead of flickering into "connecting" every 45 seconds.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_lost_connection_re_enters_the_active_window_immediately,
test:crates/farhelm-helm/src/manager.rs::user_retry_on_a_connected_host_runs_the_ladder_then_reprobes,
test:crates/farhelm-helm/src/manager.rs::active_retries_follow_the_ladder_then_settle_into_reprobing,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::containers_reconnect_as_soon_as_their_host_has_its_new_address,
review

### R-8G6T1: Version skew is re-probed

enforced_by:
test:crates/farhelm-helm/src/manager.rs::version_skew_names_both_versions_and_recovers_when_the_host_upgrades

### R-Y54PP: States that wait for the user

Why: no amount of waiting answers a question only a user can.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_frozen_duplicate_never_dials_again_on_its_own, review

### R-D77PC: The per-attempt budget

enforced_by:
test:crates/farhelm-helm/src/manager.rs::a_peer_that_accepts_and_never_says_hello_still_advances_the_ladder,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_take_over_deadline_reports_the_unfinished_cleanup_note

### R-6Y9YG: An expired attempt is an ordinary failure

enforced_by:
test:crates/farhelm-helm/src/manager.rs::a_container_status_deadline_names_the_machine_and_its_current_state,
test:crates/farhelm-helm/src/manager.rs::a_peer_that_accepts_and_never_says_hello_still_advances_the_ladder,
test:crates/farhelm-helm/src/manager.rs::a_timeout_during_shell_startup_keeps_the_private_excerpt, review

### R-Z4DX3: Connection stages

Spawning SSH alone establishes only that the helm is connecting to the host. A remote connected marker establishes
waiting for hello. Without one, the timeout wording follows the SSH transport's marker-capability evidence (R-WAPH7),
except when stdout already explains the pre-hello failure.

enforced_by:
test:crates/farhelm-helm/src/manager.rs::ssh_marker_publishes_live_hello_and_refines_the_next_unmarked_timeout,
test:crates/farhelm-helm/src/manager.rs::startup_noise_outranks_connected_lines_until_hello, review

### R-PGBW2: Publishing stages

Backoff is shown explicitly as waiting to connect.

enforced_by:
test:crates/farhelm-helm/src/manager.rs::ssh_marker_publishes_live_hello_and_refines_the_next_unmarked_timeout, review

### R-F15QJ: The refresh deadline

Why: without these deadlines a transport that accepts and then goes silent parks the whole state machine indefinitely
while every layer below looks healthy: no error, no EOF, and a host that reads as connecting or connected forever.

enforced_by:
test:crates/farhelm-helm/src/manager.rs::a_host_that_stops_answering_its_list_is_dropped_and_keeps_its_cache

### R-G5W07: Host activity for idle suspension

The manager keeps a monotonic timestamp and generation per host in memory (R-AM9XZ). A generation change during a live
check invalidates it even when both events have the same timestamp. The connection actor records whether a listing
blocks idle suspension before the cache can substitute an older status for Unknown (R-PR742). Reconnecting or a failed
refresh blocks until a healthy, complete listing clears the condition. A failed, incomplete, sealed or active live check
at idle expiry blocks the same way until the actor sees a clean listing (R-4EN7D).

Counted input postpones the next deadline without waking the timer (R-QFDQ8). Session mutations, provisioning, approval
waits and open voice recordings (R-RVNEP) keep guards for the lifetime of the work. A checkout Trash delete keeps one
until the supervisor answers or the request fails, not for the removal the supervisor carries on afterwards. Clearing a
host's cached repositories keeps one until the supervisor answers or the request fails. The discard sent when ready
checkouts are turned off takes none. A group keeps its own across the gaps between Stops. Ending the last guard or
clearing a listing inhibitor wakes the timer even when nothing changed on the fleet feed.

enforced_by: test:crates/farhelm-helm/src/manager.rs::raw_unknown_breaks_idle_even_when_the_cache_keeps_idle,
test:crates/farhelm-helm/src/manager.rs::idle_recheck_excludes_provisioning_without_extending_idle_time,
test:crates/farhelm-helm/src/manager/activity.rs::nested_work_survives_pruning_and_restarts_idle_on_release,
test:crates/farhelm-helm/src/sessions_tests.rs::a_trash_delete_on_a_slow_host_answers_at_the_bound_and_its_late_result_shows,
test:crates/farhelm-helm/src/checkout_config.rs::cache_clear_timeout_keeps_activity_until_the_reply,
test:crates/farhelm-helm/src/checkout_config.rs::switch_off_reaches_each_connected_host_without_waiting,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::grouped_stop_has_one_reply_bound_and_keeps_working

### R-7P9NS: Hints keep a connected host's list current

The helm refreshes on each supervisor change hint (R-ZHA8A), so multi-host aggregation does not leave the visible list
staler than the supervisor's own reports. A refresh that failed while a hint waited is retried after 3 seconds
(R-611TM). The list is only as current as the hints that reach the helm: a hint held owed behind a saturated connection
leaves it to the backstop poll (R-9HWHF).

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_hint_refreshes_at_once_and_always_raises_a_feed_event, review

### R-ZHA8A: Hinted refreshes and their minimum gap

The gap is `SESSIONS_CHANGED_MIN_GAP` in the protocol crate (200 ms), which both ends use and which the supervisor
promises to keep between its hints. Within the gap the helm waits out the rest of it, and the one refresh that follows
answers every hint that arrived meanwhile. Each such refresh makes the helm re-run every list it pushes to the window,
so a host that hints without pause costs the helm no more than a busy honest one.

Why: supervisor messages are untrusted, so the helm cannot rely on the supervisor's spacing.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_flooding_peer_gets_at_most_one_hint_refresh_per_gap,
test:crates/farhelm-helm/src/manager.rs::a_hint_refreshes_at_once_and_always_raises_a_feed_event

### R-6D8FH: Only hint wakes wait out the gap

enforced_by: review

### R-PA1T9: Hinted refreshes always raise a feed event

Why: a hint is the supervisor saying that a client may be showing something stale, and a client re-reads only on an
event, so the helm does not second-guess the hint by comparing its cache.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_hint_refreshes_at_once_and_always_raises_a_feed_event

### R-7TRZ7: When a hint is answered

A discarded refresh is no evidence that the recorded list is current. A supervisor that reports itself sealed on a host
that is not a disposable environment is a failure, also when the refresh is discarded. The seen mark's time (R-E3168),
Suspend's question (R-0QQ0X) and idle suspension (R-4EN7D) read the published result.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_pending_hint_survives_a_discarded_refresh,
test:crates/farhelm-helm/src/manager.rs::a_hint_sent_during_the_handshake_is_still_pending,
test:crates/farhelm-helm/src/manager.rs::a_discarded_refresh_keeps_the_published_health

### R-9HWHF: The backstop poll

For changes that require a hint, a missing hint is a bug. Terminal output can keep an owed hint waiting on a saturated
connection. The poll then brings the list up to date, up to about 30 seconds late (R-B18YY).

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_periodic_refresh_replaces_the_cached_list_wholesale, review

### R-611TM: Refreshes with their own schedule

The immediate wake (R-2WM17) needs no supervisor hint. A later write can invalidate the list without generating another
hint. Retain the check independently of the hint schedule (R-7TRZ7).

Turning waiting alerts on refreshes every host at once so the waiting baseline is taken right away.

A waiting spell's deadline refresh starts only once a listing has read the session waiting, so it does not shorten the
lag of a hint held owed behind a saturated connection (R-B18YY's accepted gap): the alert is late by as much as the
list.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_failed_refresh_with_a_hint_pending_is_retried_soon,
test:crates/farhelm-helm/src/manager.rs::rename_retries_failed_and_discarded_refreshes_without_a_hint,
test:crates/farhelm-helm/src/manager.rs::a_waiting_spell_gets_a_refresh_at_its_alert_deadline,
test:crates/farhelm-helm/src/manager.rs::a_failed_alert_deadline_refresh_neither_spins_nor_waits_for_the_poll, review

### R-68S0P: A silent connected supervisor is caught late

The refresh timeout (R-F15QJ) catches it only when a refresh runs.

enforced_by: review

### R-57E84: The host span

The span is entered for the actor's whole life. The reconnection trail (connection attempts, phase transitions, hello
refusals, identity decisions: first contact, mismatch, adoption, duplicate; refresh outcomes; recovery) falls out of
that context rather than out of per-call-site discipline.

Why: span context makes the trail a property of the architecture instead of a discipline every call site must remember.

enforced_by: test:crates/farhelm-helm/src/manager.rs::the_reconnection_trail_names_the_host_and_its_current_destination

### R-MTDDE: Manager decisions log the host too

Why: so the trail has no gap where a user's decision should be.

enforced_by: review

### R-BZN5Z: Destinations are per event

Why: a span's fields are fixed at creation, so a retargeted host would keep being described by its old address,
including in the very lines about reconnecting to its new one.

enforced_by: test:crates/farhelm-helm/src/manager.rs::the_reconnection_trail_names_the_host_and_its_current_destination

### R-AXV8P: Phase transitions are logged on change

Why: a connected host refreshing on its poll cadence must not bury the handful of lines that describe what happened to
it.

enforced_by: review

### R-2PEHE: Session spans are not built

Structured lifecycle and failure events attach session or channel fields where that context exists. Spans carrying
session IDs, and resume's own diagnostic trail, are not built yet.

enforced_by: review
