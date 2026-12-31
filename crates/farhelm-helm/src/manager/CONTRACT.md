+++
summary = "Hosts as the helm tracks them: the registry REST surface (add, retarget, remove, adopt, retry, outbound tunnels, alias, appearance words, the reserved local row, ensure-hosts, which build is newer) and the connection manager (one actor per registry row, connection states and remedies, retry ladder, deadlines, host identity recorded and verified, shutdown that joins actors)."
depends = ["crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/client","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/ntfy"]
wire_depends = ["crates/farhelm-supervisor/src/service"]
implements_rules = ["R-MX8V1","R-DP4DG","R-D2FPQ","R-RXATZ","R-QC2AG","R-7Y32C","R-JGP9G","R-MSEN9","R-CP3RF","R-BBMQG","R-08DR0","R-ZTSHZ","R-QJB3P","R-CR7XB","R-YXP5M","R-RXD4A","R-QK6P5"]
implements = ["hosts-connection","hosts-ui","tensorlake-hosts","environments-sandbox-sessions","host-operation-waits","durability-and-upgrades","agent-cli-launch","session-identity","notifications-alerts","session-status-row","hosts-provisioning","environments-credentials","agent-cli-approvals","environments-containers","hosts-supported-setup","notifications-notices","open-url-and-tunnels","session-list"]

[[owns]]
path = "crates/farhelm-helm/src/ensure.rs"
tag = "move"
reason = "(from hosts) ensure-hosts file, applied at startup in its own batch transaction"

[[owns]]
path = "crates/farhelm-helm/src/hosts.rs"
tag = "move"
reason = "(from hosts) registry REST surface"

[[owns]]
path = "crates/farhelm-helm/src/manager.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 35 consumer rules (registry rows and names, appearance, management verbs, the full connection-state list, ensure-hosts); splitting registry from connection manager needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "35 rule summaries come to 5.2 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "44 rules, one per reviewable promise; 23.5 KB, over the 20.0 KB budget; not folded to fit"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "44 rule summaries come to 6.7 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Hosts: the registry and the connection manager

What the GUI, the agent request handler, the session routes and the rest of the helm may rely on from the host registry
(`crates/farhelm-helm/src/hosts.rs`, `crates/farhelm-helm/src/ensure.rs`) and the connection manager
(`crates/farhelm-helm/src/manager.rs`): the registry's rows and names, the host-management verbs, the connection states
a host can be in, and what the ensure-hosts file and shutdown do. A rule that starts "Beyond R-..." adds only what this
module promises on top of that product rule.

## Summary

**The registry and host names**

- R-FMHRZ: The registry always has one local row, created at open if absent; the management API never registers,
  retargets or removes it, but its alias is editable.
- R-NCM7A: Each registry entry has a helm-minted UUID, kept across a converging registration, edit, retarget and
  adoption; removing and adding the entry again mints a new one.
- R-PBV73: A host alias is nullable display data. When set, it replaces the SSH destination, the environment resource
  name or the local `this machine` label as the host's name.
- R-YDGWJ: Alias input is trimmed and an empty result clears it; a nonempty alias rejects control characters and is at
  most 64 Unicode characters.
- R-3WFN8: The helm owns alias collision checks and is the authority for accepting an alias write; the desktop only
  mirrors the syntax checks.
- R-S6C8B: Setting an alias is checked against every other host's current display name, alias or derived.
- R-4V6T5: Clearing an alias checks the restored name against every other host's display name. Registering or
  retargeting an SSH host that displays its destination checks it against other hosts' aliases and the local host's
  display name.
- R-FP9RZ: The alias rides the connection manager's host snapshot, so session rows, single-session reads and agent relay
  views derive one coherent host name.
- R-NV97H: A null icon or color means the host kind's default (local: laptop, red; every other kind: cloud, default);
  choosing the defaults stores null.
- R-G6P48: `POST /api/hosts/{id}/appearance` requires both the icon and color words and refuses extra fields and an
  unknown host.
- R-NT66D: A helm-owned task writes the appearance atomically under the host write lock and bumps the hosts feed only
  when the stored choice changes.
- R-YBD2Z: The hosts listing carries both appearance choices, and every surface draws them from the pushed store, so a
  change redraws session rows without another read.
- R-10W5P: Ordinary host registry commits survive a process crash but may be lost on an OS crash or power loss (known
  gap); host removals, withdrawn permissions and other trust-revoking writes commit at FULL to survive power loss
  (R-7D4YH).

**Host management verbs**

- R-4QT1V: The owned `PUT /api/hosts/{id}/tunnels` replaces only an ordinary SSH host's tunnels (16 KiB cap, shape
  checked before locking, identity and refusals in detail). Commit at FULL under the host write lock. Only a change
  bumps the feed and immediately reconnects a connected host, preserving shared SSH and sessions (setup and dial races
  in detail). Return the host view without waiting for listeners.
- R-MBSGY: Host probe, Update plan, uninstall plan, destination or alias change and an ordinary SSH host's credentials
  save answer within the 20-second host reply bound, each saying where its late outcome shows (list in detail).
- R-VW8VG: Host management commits its registry write first and converges the live connection actors after it.
- R-74XK6: Remove tears the host's actor down by the ID it just committed, without a registry read that could fail.
- R-1A68K: Add rolls its registry row back if no actor could be started for the host.
- R-KNKQM: Retarget keeps its durable write when converging the actor fails, so convergence is not guaranteed
  (exceptions in detail).
- R-H7FQC: Editing a row's connection fields reconnects at once: the connection is torn down, a non-connected state is
  published with the new row, and the actor gets a fresh active window.
- R-AGKEP: Retry on a connected host drops the connection and starts a fresh active window (R-542A7). On an unreachable
  host it makes one immediate attempt, then returns to 45-second checks if still unreachable. During that probe the host
  stays unreachable unless the phase changes. The hosts list reports the user's running probe and any failure.
  Interruption clears the report (R-N2MWH). Other states follow R-DG7E9.
- R-2K0SM: Retry reports whether it found the host, and retrying a retired host respawns its actor from the current row.
  Any registry sync respawns it too. No timer looks for retired actors.
- R-B3258: Adoption is a separate, explicit compare-and-swap that only a user's adopt choice may invoke.
- R-3XSY1: An adopt request names the identity the user was shown and is refused if the host now reports a different
  one.
- R-ZC715: After an agent's host edit or remove is allowed, the helm re-reads the row under the GUI writers' locks,
  refuses if the destination changed or, for an edit, a field the card shows changing did, and writes while still
  holding them.

**Connection states**

- R-SKZ9H: A row's connection is always in exactly one state. Refusals stay distinct from unreachable (list in detail).
  A duplicate records the collision at detection. Name another entry only when its current claim is confirmed (R-JWFRY).
- R-SRMYE: The version-skew state carries both protocol versions, the peer's build and remediation text, and, when
  another helm is known to manage the host, that helm's tag, which the remediation text names.
- R-ZE16Y: When SSH asks a question the host shows that it waits for sign-in, unless it already shows an ownership
  refusal, which stays.
- R-K156Q: First contact checks for another entry holding the reported identity before comparing with its own; an adopt
  prompt shown before another entry recorded that identity becomes the duplicate state when its adoption is refused.
- R-6E0GJ: A row with a recorded identity meeting a peer that reports none freezes as identity-unverified, connects
  nothing and keeps serving its cache stale.
- R-DRFP1: Identity-unverified offers no adopt; its ways out are fixing the host and, where its kind allows,
  retargeting, removing or deleting the entry, and it is re-probed automatically.
- R-VHDXM: An entry whose actor stopped (a panic, or an actor that outlived its row) reads as retired with no client,
  unless the actor was cancelled on purpose.
- R-VDBMV: A host's state and its live client are read together, from one borrow; a client exists exactly while the
  state is connected.
- R-NH767: When SSH reaches a remote host directly and finds Farhelm stopped or missing (`internal stdio` exits 75, or
  its program exits 126 or 127, as R-18MN3 allows), the failure text says which. If Update accepts the entry (the panel
  can update that kind of host, and its program is unset or an absolute path), the text gives no command. Once the host
  reads Unreachable, Hosts, the attention list, the session card and refusals advise **Update** from the host's menu in
  Hosts. Hosts leaves that advice out while a setup, Update or uninstall is running on the host. For any other entry,
  exit 75 shows the helm's own start command from the entry's program and state directory (R-V5KSH), and exits 126 and
  127 show none.
- R-Q0EWA: For SSH Remove and confirmed Forget, only the latest attempt for the registry entry can publish a late
  failure through the hosts list. The result lives only in memory and goes away with the host.

**Ensure-hosts and shutdown**

- R-408VG: The ensure-hosts file adds only missing hosts; an already registered destination keeps its fields and learned
  identity.
- R-7W95T: Ensure-hosts validation is all-or-nothing: a malformed file, unusable destination or duplicate fails helm
  startup naming the entry, and nothing is written.
- R-NGYDM: Sessions keep running on their supervisors when the embedded helm shuts down.

## Rules

### R-Q0EWA: Late host removal failures

For SSH Remove and confirmed Forget, the helm publishes a late failure for the matching host and attempt through the
hosts list. Only the latest attempt across both actions for that registry entry can publish its result. This state lasts
at most for the helm process and is discarded with the host.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_late_ssh_removal_failure_skips_the_bell,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_new_removal_supersedes_both_actions_even_when_busy,
review

### R-FMHRZ: The reserved local row

The registry reserves one row for the machine running the helm. Its destination and its existence are not user
management surface; its alias is user-editable on the same terms as any other host's.

Why: the local host then has a cache row to serve stale sessions from while its own supervisor is down; a row-less local
host would have nowhere to cache into.

enforced_by: test:crates/farhelm-helm/src/store.rs::fresh_open_creates_the_current_schema_with_the_local_row_present,
test:crates/farhelm-helm/src/store.rs::concurrent_double_open_mints_exactly_one_local_row,
test:crates/farhelm-helm/src/store.rs::remove_ssh_host_refuses_the_local_row,
test:crates/farhelm-helm/src/store.rs::update_ssh_destination_refuses_the_local_row,
test:crates/farhelm-helm/src/hosts.rs::the_local_host_accepts_an_alias

### R-NCM7A: The registry entry UUID

The UUID (`hosts.entry_uuid`) is canonical and independent of the supervisor's reported installation identity. The local
entry and every new SSH entry receive one, and the column has a unique index.

enforced_by: test:crates/farhelm-helm/src/store.rs::host_entry_uuids_follow_the_entry_lifetime

### R-PBV73: Aliases are display data

Beyond R-SD8RV (a host can have an alias, unique among host names).

enforced_by:
test:crates/farhelm-helm/src/hosts.rs::setting_an_alias_renames_the_listing_without_touching_the_destination,
test:crates/farhelm-helm/src/hosts.rs::clearing_an_alias_with_null_restores_the_derived_name

### R-YDGWJ: Alias syntax

enforced_by: test:crates/farhelm-helm/src/store.rs::validate_alias_trims_and_empty_clears,
test:crates/farhelm-helm/src/store.rs::validate_alias_refuses_control_characters,
test:crates/farhelm-helm/src/store.rs::validate_alias_caps_at_64_characters

### R-3WFN8: The helm decides alias writes

The desktop app's Add host dialog mirrors the alias syntax checks. A host's settings dialog sends an edited alias as
typed, except that a blank one (empty or only whitespace) is sent as `null`.

enforced_by:
test:crates/farhelm-helm/src/hosts.rs::an_invalid_alias_is_refused_with_400_and_leaves_the_stored_alias_untouched,
test:crates/farhelm-helm/src/hosts.rs::aliasing_onto_another_hosts_name_is_a_conflict, review

### R-S6C8B: Alias collisions

Beyond R-SD8RV (aliases are unique among host display names).

Why: a stored alias is arbitrary text with no uniqueness index of its own, so this is the only check that can catch it
colliding with anything.

enforced_by: test:crates/farhelm-helm/src/store.rs::update_alias_rejects_a_collision_with_another_hosts_alias,
test:crates/farhelm-helm/src/store.rs::update_alias_rejects_a_collision_with_another_hosts_derived_name,
test:crates/farhelm-helm/src/store.rs::update_alias_allows_a_host_to_alias_itself_to_its_own_derived_name

### R-4V6T5: Destination writes and aliases

An alias can hide a name another host starts using. Clearing it checks the name that would become visible in the same
transaction as the write, just as setting one does (R-S6C8B).

For SSH registration and retargeting, the `hosts_ssh_destination` unique index catches duplicate destinations. The local
host has no destination, so its display name needs a separate check.

enforced_by: test:crates/farhelm-helm/src/store.rs::add_ssh_host_rejects_a_destination_matching_another_hosts_alias,
test:crates/farhelm-helm/src/store.rs::add_ssh_host_rejects_the_local_display_name,
test:crates/farhelm-helm/src/store.rs::update_ssh_destination_rejects_the_local_display_name,
test:crates/farhelm-helm/src/store.rs::update_alias_clearing_the_local_row_compares_other_effective_names,
test:crates/farhelm-helm/src/store.rs::update_ssh_destination_rejects_a_collision_with_another_hosts_alias,
test:crates/farhelm-helm/src/store.rs::update_alias_clearing_rejects_a_collision_with_another_hosts_alias,
test:crates/farhelm-helm/src/store.rs::update_ssh_destination_allows_aliased_host_to_match_another_alias,
test:crates/farhelm-helm/src/store.rs::a_new_entry_with_its_own_alias_may_share_a_destination_with_another_alias

### R-FP9RZ: One coherent host name

The snapshot carries the alias, destination, environment resource name and connection state, so no consumer joins the
registry on its own.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::session_rows_carry_the_alias_in_host_name,
test:crates/farhelm-helm/src/manager.rs::a_reconcile_applying_an_alias_edit_announces_it

### R-NV97H: Default appearance is null

Beyond R-2W26P (the local host shows a red laptop and other hosts a cloud in the default color by default): the choice
is kept in nullable `hosts.icon` and `hosts.color` columns. Resetting to the kind's defaults restores null, so an
untouched host and an explicitly reset one have the same durable shape, and an untouched local row keeps the red laptop
without a backfill.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_58_opens_local_appearance_and_preserves_remote_words, review

### R-G6P48: The appearance route

enforced_by: test:crates/farhelm-helm/src/hosts.rs::appearance_route_validates_stores_and_announces_only_changes

### R-NT66D: How the appearance is written

The router owns the operation, so a client leaving does not cancel it. The ordinary host write lock serializes it with
removal. An agent's approved host edit uses the same write.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::appearance_route_validates_stores_and_announces_only_changes, review

### R-YBD2Z: Appearance reaches every surface from the pushed store

Beyond R-2W26P (the appearance is kept by the helm and shared with every client).

enforced_by: review

### R-10W5P: Host registry durability

Ordinary helm commits run in SQLite WAL mode with the NORMAL synchronous level; host removals, withdrawn permissions and
the other trust-revoking writes listed in `crates/farhelm-helm/src/store/CONTRACT.md` (R-7D4YH) commit at FULL so they
survive an OS crash or power loss.

enforced_by: test:crates/farhelm-helm/src/store.rs::open_selects_durability_by_ownership_and_preserves_the_cli_exception

### R-4QT1V: Saving an ordinary SSH host's outbound tunnels

The router owns the request (R-97TAW). Refuse over 16 KiB with 413. Decode and validate the whole list before taking the
host write lock. Malformed bodies, an omitted `expected_identity` and invalid mappings get 400. Under the lock, refuse a
missing host (including an unpublished SSH entry, R-1A68K) with 404 and any other kind or a changed identity with 409.
Explicit null requires the identity still to be absent. Refusals write nothing.

Serialize the identity check and replacement with adoption (R-NQMYN). The write can revoke access, so commit at FULL
(R-7D4YH). An unchanged list skips both feed invalidation and reconnect. Return the host view on success. Saving doesn't
wait for the new connection or guarantee the listeners are up.

A changed list, even an empty one, retires the connected supervisor client without closing its shared SSH master or
stopping sessions. A save can land after the actor reads the tunnels but before it publishes its client. That client
must also retire and reconnect immediately. The save itself never wakes a disconnected, frozen, sign-in-waiting or held
host, including identity mismatch, duplicate and ownership refusals.

enforced_by: test:/crates/farhelm-helm/src/hosts.rs::offline_tunnel_saves_invalidate_only_on_change,
test:/crates/farhelm-helm/src/hosts.rs::an_ssh_route_lock_does_not_publish_a_host_for_tunnel_saves,
test:/crates/farhelm-helm/src/manager.rs::ssh_tunnel_saves_during_dial_and_before_publication_replace_obsolete_connections,
test:/crates/farhelm-helm/src/manager.rs::saving_tunnels_does_not_nudge_an_identity_mismatch,
test:/crates/farhelm/tests/e2e/tcp_relays.rs::ssh_host_tunnels_follow_identity_and_the_live_connection,
test:/crates/farhelm-helm/src/hosts.rs::host_tunnel_saves_require_valid_mappings_and_the_edited_installation,
test:/crates/farhelm-helm/src/hosts.rs::only_ordinary_ssh_hosts_take_tunnels, review

### R-MBSGY: Host management answers within the bound

These routes answer within the same 20-second `HOST_REPLY_BOUND` as session operations (R-JEEEJ), and each says where
its late outcome shows:

- a host probe: a supervisor that answers late is still registered, so it appears in the pushed hosts list. If a listed
  host turns out to have another owner, its connection is refreshed and Hosts can show **Take over** (R-QPEP8).
  Otherwise the user probes again.
- an Update's plan: nothing changed on the host, so the user asks again. A late refusal for a changed identity or
  another owner still refreshes the connection (R-89MR5), so Hosts can show **Adopt** or **Take over** (R-NEN0F,
  R-QPEP8).
- an uninstall's plan: nothing changed, so the user chooses uninstall again;
- a destination or alias change: it waits for any setup or update running on that host (the host-operation-waits part)
  and lands when the run ends. Only a new address for a container host that containers or recipe images refer to answers
  busy instead of waiting, because it must first be confirmed (R-S6JK2); if the reply still runs out of time after that
  check, it says that the hosts list will show whether the address changed, and a late refusal is logged;
- an ordinary SSH host's credentials save (`PUT /api/hosts/{id}/credentials`): the save has already landed. The reply's
  `delivery` says delivery is still in progress. A late failure shows as the host's credential warning, and the host
  converges at its next connection in any case (R-HK5RP).

The destination and alias changes first refuse at once what the registry already refuses, so the "still waiting" reply
is never given for a change that cannot land as things stand.

enforced_by:
test:crates/farhelm-helm/src/hosts.rs::registry_edits_behind_a_running_setup_answer_within_the_bound_and_land_after,
test:crates/farhelm-helm/src/provisioning.rs::update_planning_answers_a_stalled_host_within_the_bound,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::a_host_that_is_busy_refuses_the_change_at_once,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::a_check_that_stalls_is_refused_within_its_limit,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::a_confirmed_address_that_saves_slowly_says_where_the_result_shows,
review

### R-VW8VG: Registry first, then actors

Add, retarget, remove, adopt, configuration import and outbound tunnel changes (R-4QT1V) commit before the manager
updates the actors. Retry changes no host configuration. The user's Retry clears the host's saved wait for a sign-in
(R-K0SBY, R-MX1T3) and then converges the actor (R-2K0SM).

enforced_by: test:crates/farhelm-helm/src/manager.rs::sync_registry_starts_and_stops_actors_to_match_the_registry,
review

### R-74XK6: Remove needs no registry read

enforced_by: test:crates/farhelm-helm/src/hosts.rs::removing_a_host_forgets_it_and_its_cached_sessions, review

### R-1A68K: Add fails closed

Why: a registered host with no actor is invisible and never dialed, while its destination is taken.

enforced_by: review

### R-KNKQM: Retarget does not roll back

Exception: with an unreadable registry, reviving a dead actor fails (and that failure is reported), and a live actor
keeps its old row.

Why: the durable write is what the user asked for, and the actor can be told to reconnect.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::retargeting_a_host_reconnects_it_to_the_new_destination, review

### R-H7FQC: Editing connection fields reconnects

The edit does not wait for the current connection to end. Publishing the non-connected state together with the new row
means a hosts list can never pair an edited destination with the old connection's state. The fresh active window is the
same treatment resolving a freeze earns.

enforced_by: test:crates/farhelm-helm/src/manager.rs::editing_a_connected_hosts_destination_reconnects_to_the_new_one,
test:crates/farhelm-helm/src/manager.rs::a_refresh_racing_a_retarget_cannot_republish_the_old_connection

### R-AGKEP: An explicit retry

Dropping a live connection earns the usual active window (R-DG7E9). If the immediate attempt fails, up to six more
attempts follow before background checks resume. The waits add up to a minute, plus the time the attempts take. Retry
alone gives an already unreachable host no fresh window.

Only the user's own retry reports progress (R-N2MWH). Progress ends however the attempt ends. A connection edit,
removal, takeover, hold or replacement of the host's actor clears the report, including an earlier failure. Never report
an interrupted attempt as failed.

Why: a user clicking retry is not evidence that a down host is back.

enforced_by: test:crates/farhelm-helm/src/manager.rs::retry_now_on_a_connected_host_reconnects_rather_than_refreshing,
test:crates/farhelm-helm/src/manager.rs::user_retry_on_a_connected_host_runs_the_ladder_then_reprobes,
test:crates/farhelm-helm/src/manager.rs::retry_now_on_an_unreachable_host_is_a_single_probe,
test:crates/farhelm-helm/src/manager.rs::user_retry_reports_running_then_failed,
test:crates/farhelm-helm/src/manager.rs::a_hold_clears_a_running_user_retry,
test:crates/farhelm-helm/src/manager.rs::a_replacement_actor_does_not_inherit_a_user_retry

### R-2K0SM: Retry revives a retired actor

Why: without it an actor that panicked would leave its host dark until something else happened to sync the registry.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::retrying_a_retired_host_respawns_its_actor_and_reconnects,
test:crates/farhelm-helm/src/hosts.rs::a_retry_racing_a_removal_leaves_no_ghost,
test:crates/farhelm-helm/src/manager.rs::a_retry_reaches_an_actor_a_registry_sync_respawned_frozen

### R-B3258: Adoption is explicit

Changing a recorded identity is never a side effect of connecting.

enforced_by: test:crates/farhelm-helm/src/manager.rs::adopting_a_host_that_is_not_mismatched_is_refused,
test:crates/farhelm-helm/src/hosts.rs::adopting_resolves_an_identity_mismatch_and_purges_the_old_cache, review

### R-3XSY1: Adopt names what the user saw

Beyond R-NEN0F (the helm asks whether to adopt a changed host and never silently merges).

Why: a re-probe between the decision and the request would otherwise adopt something nobody approved.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::adopting_without_the_displayed_identity_is_refused,
test:crates/farhelm-helm/src/manager.rs::adopting_a_superseded_identity_is_refused_and_writes_nothing,
test:crates/farhelm-helm/src/store.rs::adopt_identity_rejects_a_stale_expected_old

### R-ZC715: Checked host edit and remove

Beyond R-4H358 (what makes the helm refuse an agent's approved host change): `hosts::edit_identity_checked` and
`hosts::remove_host_checked` read the row again under the locks the GUI's writers of the same fields take, refuse if the
destination changed during the wait, and otherwise write while still holding them, through the cores the settings
dialog's and the hosts panel's routes share (`write_alias_locked`, `write_appearance_locked`, `forget_host_locked`). An
edit is also refused if a field its card shows changing was changed during the wait. A removal compares only the
destination, so a rename doesn't stop it.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::a_checked_host_edit_compares_and_writes_under_the_gui_writers_locks,
test:crates/farhelm-helm/src/hosts.rs::a_checked_host_remove_compares_under_the_provisioning_lock

### R-SKZ9H: Connection states

The states are:

- **connecting**: active retries in progress;
- **unreachable-reprobing**: the active window is spent, background probes continue forever, with no give-up;
- **sign-in needed**: SSH asked a question and did not connect; an explicit retry or an edit of the host's connection
  settings starts another attempt; a restarted helm does not, and keeps the host waiting (R-MX1T3);
- **connected**;
- **version-skew**: the hello was answered and refused;
- **owned-elsewhere** when another helm owns the host (R-QPEP8, R-Y54PP).
- **identity-mismatch**: frozen, carrying both identities, connecting nothing until the user adopts or fixes the
  destination;
- **identity-unverified**: the peer cannot confirm the recorded identity, so nothing is connected (R-6E0GJ);
- **duplicate**: another entry held the reported Farhelm ID when checked. The entry stays visible and frozen, connecting
  nothing until Retry, a connection edit or a helm restart asks again. The recorded collision alone cannot establish who
  still holds the ID. Follow R-JWFRY for naming and remedies;
- **retired** (R-VHDXM).

Environment hosts add **suspended** (the provider confirms suspension or reports a failed resume, and nothing is
dialed), **changing** during Suspend, Resume, a container start or provider-observed Suspending (R-43KJ4 gives the
direction, request or observation time and start-from-stopped flag), and **stopped** with any start failure. In that
state `ProviderKind::on_stopped` decides whether to attempt a start automatically (R-JXX48). Environment hosts also have
**deleting**, including a sealed host whose deletion failed (R-9WKD8).

Why: folding the refusal states into "unreachable" would throw away the only information that makes the situation
fixable.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::phase_matches_the_serialized_tag,
test:crates/farhelm-helm/src/manager.rs::the_environment_gate_decides_every_status,
test:crates/farhelm-helm/src/manager.rs::an_edit_lifts_a_restored_sign_in_freeze, review

### R-SRMYE: Version skew is actionable

Why: errors must be actionable, not merely diagnostic.

enforced_by:
test:crates/farhelm-helm/src/manager.rs::version_skew_names_both_versions_and_recovers_when_the_host_upgrades,
test:crates/farhelm-helm/src/hosts.rs::a_version_skewed_host_reports_both_versions_and_its_remediation,
test:crates/farhelm-helm/src/manager.rs::a_skew_remedy_names_the_side_that_is_behind,
test:crates/farhelm-helm/src/hosts.rs::a_version_refusal_names_only_another_farhelm

### R-ZE16Y: Waiting for sign-in

enforced_by: review

### R-K156Q: Duplicates win over mismatches

An entry that recorded one install and now receives an ID another entry holds is therefore a duplicate, even if the
installs are on different machines. An adopt prompt shown before the other entry recorded the identity turns into the
duplicate state when its adoption is refused, because the refusal starts the entry's next attempt.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_second_entry_reaching_a_known_identity_is_a_duplicate,
test:crates/farhelm-helm/src/manager.rs::a_refused_adoption_of_a_claimed_identity_becomes_a_duplicate,
test:crates/farhelm-helm/src/store.rs::record_first_contact_reports_a_claimed_identity_as_a_collision_over_a_mismatch

### R-6E0GJ: An identified row meeting an identity-less peer

Serving without an identity is only for a row with no identity on record.

Why: the mismatch check cannot see this case; connecting anyway would put an unverified peer in charge of a host whose
cache describes a different install, a silent merge.

enforced_by: test:crates/farhelm-helm/src/manager.rs::an_identified_row_meeting_an_identity_less_peer_freezes

### R-DRFP1: The identity-unverified remedy

It is distinct from identity-mismatch because the remedy differs: nothing was presented, so there is nothing to adopt.
Unlike a mismatch it is re-probed automatically, because there is no human decision to wait for.

Why: offering the wrong remedy would be worse than offering none.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::identity_advice_names_only_what_the_kind_of_host_has,
review

### R-VHDXM: The retired state

Retired describes this side rather than the host. Each actor is supervised by the task the manager actually holds, which
publishes the retired state (client dropped) when the actor finishes for any reason other than being cancelled on
purpose.

Why: otherwise an actor's last published status stands forever after it is gone, so a task that died mid-connection
would leave the entry reading connected, with a routable client, and nothing left to correct it.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_panicking_actor_is_retired_rather_than_left_claiming_its_host,
test:crates/farhelm-helm/src/manager.rs::a_refresh_for_a_deleted_row_ends_the_connection_and_retires

### R-VDBMV: State and client are read together

The pair comes from one borrow of the actor's published status, and session routing is built on the invariant: routing
reads the host's state and its live connection from that single borrow.

Why: two separate reads straddling a transition would let a caller refuse an operation against a host that is up, or
route one onto a connection that is already gone (a fresh connected state paired with a dead connection).

Coverage: the test samples on one thread, so it catches a wrong pair only when the pair is left published while the
actor waits. That the pair is published in one update and read in one borrow is held by review.

enforced_by: test:crates/farhelm-helm/src/manager.rs::the_status_pair_is_coherent_across_a_transition, review

### R-NH767: A remote host without a running Farhelm

`internal stdio` also prints a start command of its own, which shows in the helm's log and to someone running it by
hand.

The helm cannot tell from an exit status that a Mac has the desktop app. Such a Mac gets the same Update advice. Update
then refuses and says to use the app (R-5SQ6A, R-CAMDZ). Background probes continue, so a supervisor started another way
still connects by itself (R-HJNNB).

enforced_by: test:crates/farhelm-helm/src/manager.rs::start_remedy_is_exact_after_the_final_escaping_or_descriptive,
test:crates/farhelm-helm/src/manager.rs::only_updatable_direct_ssh_exits_report_stopped_farhelm, review

### R-408VG: Ensure-hosts is a floor

Why: helm.db is the durable authority; a startup file that overwrote user edits every boot would make the two fight.

enforced_by: test:crates/farhelm-helm/src/ensure.rs::re_running_the_same_file_neither_duplicates_nor_overwrites,
test:crates/farhelm-helm/src/ensure.rs::re_ingesting_preserves_a_hosts_learned_identity_and_cache,
test:crates/farhelm-helm/src/ensure.rs::a_host_absent_from_the_file_is_never_removed

### R-7W95T: Ensure-hosts is all-or-nothing

Why: a helm that came up with three of five guaranteed hosts looks healthy and is not.

enforced_by: test:crates/farhelm-helm/src/ensure.rs::a_bad_file_fails_loudly_and_registers_nothing,
test:crates/farhelm-helm/src/store.rs::ensure_ssh_hosts_rejects_a_batch_entry_matching_another_hosts_alias_atomically

### R-NGYDM: Helm shutdown does not end sessions

enforced_by: review
