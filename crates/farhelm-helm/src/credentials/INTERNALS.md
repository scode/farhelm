# Credentials: internals

Rules for changing the catalog's storage and the delivery component: where secrets may live in memory, what the per-host
delivery record holds, the order and independence of delivery slots, how deliveries to one host are serialized, and how
the one-time legacy settings cleanup and the onboarding seed edit a host's agent files.

## Summary

**Secrets in storage and memory**

- R-FNKHG: Credential values are stored apart from shared preferences and the Tensorlake account singleton.
- R-FBY6W: A credential's revision and value come from one read; the delivery record and a connection's active selection
  (a recipe's, or an ordinary SSH host's stored choices) hold metadata only.

**The delivery record and its slots**

- R-Q6YPE: The delivery record holds the known home and per-slot stamps (legacy cleanup and launch environment per
  agent, GitHub token) identifying name, revision and creation UUID (list in detail); the local host's holds only the
  take-over cleanup mark.
- R-0FYHC: Mark slots unknown before sending. Retry unknowns. Commit each success before the next slot. Environment
  removals unlink before and after clearing copies. Try GitHub despite launch failures. Supervisor orders strictly
  increase in memory. Retry `Behind` once. `Replaced` stops the pass and fails unless a newer lease is live.
- R-FXK33: Delivery reconciles the combined launch environment, then GitHub, resolving each name at its own slot.
- R-210AQ: On an environment host a successful GitHub token stamp implies helper setup succeeded or gh was missing, so
  ordinary token replacements do not rerun it; on an ordinary SSH host it covers only the token file.
- R-HR7TV: Delivery-record reads and writes require the same host entry identity and the same kind of row: an
  environment host's environment binding, a row that is still an ordinary SSH host, or, for the take-over cleanup mark
  alone (R-VFXDK), the local row.

**Serializing deliveries to a host**

- R-MPQRS: A per-host mutex serializes setup, connect, replacement, take-over cleanup and an ordinary SSH host's
  credentials save; each noncancellable `Db::call` write holds its guard until it finishes, so a cancelled caller cannot
  let later work overtake.
- R-7JGF0: Legacy hosts recover their home with a bounded read-only backend query, without rerunning user-manager
  preparation.

**Editing agent files on the host**

- R-PTR5G: The one-time legacy cleanup reads at most 1 MiB of settings and installs the merged result atomically, mode
  0600, through backend stdin.
- R-WA32Z: Claude's legacy cleanup requires the settings JSON, and any existing `env`, to be objects.
- R-D2WRD: Codex cleanup removes only a `farhelm` `model_provider` selection and that provider's
  `experimental_bearer_token`, preserving the table, other keys and comments.
- R-C4P1G: A missing or already clean settings file settles the legacy cleanup.
- R-Z6EBN: Codex cleanup runs after a compatible connection, in None mode too.
- R-RW2DS: A successful legacy cleanup commits Cleared before the snapshot upload, so an upload retry preserves later
  settings edits.
- R-XSVRY: A helm may retire its earlier Claude settings-file credential keys during delivery, because the hello refuses
  supervisors that still expect them.
- R-390R6: The onboarding seed uses at most the first third of the delivery deadline, leaving time for credentials.

## Rules

### R-FNKHG: Credentials are their own store

enforced_by: review

### R-FBY6W: One read for revision and value

The revision and value come from the same credential read, and the record and the connection's active selection (a
recipe's, or an ordinary SSH host's stored choices) carry metadata only.

enforced_by: review

### R-Q6YPE: What the delivery record holds

The record holds the known absolute home, separate legacy cleanup and launch-environment stamps for Claude and Codex,
plus a stamp for the GitHub token. Endpoint stamps include the URL and, if a token is selected, its name, revision and
creation UUID. An ordinary SSH host's legacy cleanup stamps settle as Cleared without any read or write of agent
settings, since Farhelm never edits a vendor file there.

The local host gets no delivery, so its record holds no home and no stamps, only the mark that cleanup after a take-over
is due (R-VFXDK). Identity adoption keeps that mark.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::container_connections_resolve_shared_recipe_selections_and_delivery_records,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::recreated_endpoint_names_do_not_match_a_previous_delivery,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::forgetting_stamps_keeps_the_local_cleanup_mark,
review

### R-0FYHC: Stamps commit file by file

Beyond R-64NN4 (each host remembers successes per setting, and a later failure does not undo an earlier success): each
successful file's stamp commits before the next file is attempted. Unknown slots retry. A launch slot that fails,
whether at its write, at cleaning up its temporary copies, at its share of the deadline or at recording its state, does
not keep the GitHub slot from running in the same pass, and the host's delivery mutex is held across both (R-MPQRS). If
recording the launch slot's state failed, the GitHub slot's own write leaves the launch file unknown. Only a failure
before either slot, a host row that is gone, a Replaced answer, or the pass deadline or the end of the lease ends the
pass early.

A slot whose stamp differs from what the pass will send is set unknown and committed before the send, on every
transport; the new stamp is written only after the send is confirmed, the file's temporary copies are gone (R-42X20) and
any gh setup the slot needs has succeeded (R-GEKT5). On an environment host, delivery checks for leftover copies after
the new file is in place and before gh setup, so a cleanup that keeps failing never reruns that setup. For the launch
credentials file only Claude's stamp is cleared: that alone makes the shared file unknown, and the Codex stamp stays
because Setup reads it to leave an installed file alone (R-WPGZ2). When a connection sends that file while the Codex
stamp is unknown, the same write records the Codex stamp it is about to send, so Setup leaves the file alone even if the
reply is lost. A change can take effect on the host without the helm hearing of it. The connection can drop before the
reply. Over the supervisor connection, the helm also gives up on a request at the slot's or the pass's deadline or when
the connection's lease ends, but the supervisor may still apply it, unless a helm connection admitted after the one it
was sent on has delivered first or a newer request for the slot was tried first (R-4FXJF in the supervisor service
contract). Had the slot kept its earlier stamp, a later save back to that value would compare equal and send nothing,
leaving the abandoned content (a withdrawn token, say) on the host. A connection treats an unknown slot as it does one
on a NULL record or after a take-over: its pass sends the slot whatever its value.

Each slot's remote steps end before the pass deadline, so a stalled one is reported as that slot's failure beside the
other slot's result. On an environment host, a removal unlinks the file, removes leftover copies, then unlinks the file
again in case an abandoned upload put its copy in place meanwhile. The first unlink comes before the look for copies, so
a look that stalls doesn't stop the installed file from being removed. All three must succeed before the stamp is
written. Unless the host has no GitHub token chosen and none recorded, the launch slot gets only a share of the
remaining time, so it cannot use up the GitHub slot's. Record writes are never cut off by a slot's deadline, since they
carry the mutex guard.

Each request over the supervisor connection carries the helm's order for its host and slot, which the supervisor
compares with the last order it tried there (R-4FXJF): the greater of the last order issued there plus one and the wall
clock in microseconds since the Unix epoch, kept in memory only. The order is taken and the request sent under the
host's delivery mutex (R-MPQRS), so for one host and slot requests go out in the order their orders were issued. The
local host's take-over removals (R-VFXDK) go out the same way.

The orders only order this helm's requests on one connection. A request left on an older connection is kept from landing
after a newer one by the supervisor's fence (R-4FXJF): after a reconnect, a restart of this helm, a removed and re-added
host or a take-over, the next delivery goes out on a connection admitted after the one holding the stale request, and
once that connection's first request reaches the supervisor, the stale one is answered Replaced whatever its order. A
stale request that lands before that first request is overwritten by it, since its slot's stamp is unknown and the pass
sends it. So nothing about the orders needs to outlive this process or a host's entry: removing a host or adopting
another identity drops its orders with the rest of its runtime state (R-GNCXH), and its next delivery starts from the
clock. A pass begun before that can only still be sending on a connection that ended or that the next connection
replaces.

A Replaced answer (R-26B5T) stops the pass: nothing more is sent, and the slot's stamp stays unknown. What it reports
depends on whether a lease of the host newer than the one the pass delivered on is live:

- With a newer live lease, the pass reports nothing, as a pass whose lease ended does: no warning is published and a
  save does not name the host as failed. That lease's own pass sends the slot again, since its stamp is unknown, and
  reports for the host. If that lease's connect hook is cancelled before its pass runs (a Retry, a Suspend, an edit of
  the host), the slot's stamp stays unknown and nothing reports it until the next connection's pass delivers it, as when
  a pass's own lease ends.
- Otherwise the pass's connection is the host's newest, and a newer connection that has since ended (one that ended
  first while the leases overlapped, R-XVWGW) or another helm's connection after a take-over has fenced it out. Nothing
  else will deliver the slot, so it fails as a refused push does: the stamp stays unknown, a save reports the slot's
  failure (a GitHub save too when the launch slot was the one refused, since its own slot then did not run), and the
  host warns until a later pass on a newer connection delivers it.

Whoever delivers on a new connection can start below the slot's tried order, since the supervisor keeps its orders
across connections: a different helm that took the supervisor over, or this helm restarted with a clock that stepped
back. The supervisor then answers `CredentialFileBehind` with that order, and the helm raises its own to it and sends
the same content once more. Neither the Behind answer nor a resend that succeeds is a failure the user sees. A second
Behind in a row, or any other refusal, fails the slot as a failed push does: its stamp stays unknown, a save reports it
as its delivery failure, and the host warns. Orders never wrap: a Behind naming the largest order, or a next order that
would pass it, fails the slot the same way and raises nothing. A supervisor can still use up its own host's orders for a
slot: a Behind naming one below the largest order is accepted, the supervisor tries the resend at the largest order, and
from then on every delivery to that host's slot fails, reported, until both sides have reset: the supervisor, whose
tried order for the slot resets only when it restarts, and this helm's own orders, which reset when it restarts or the
host is removed or adopts another identity. No other host's orders move (R-KT45S).

Whether gh's git helper setup runs is decided from the GitHub stamp as it was before the send (R-GEKT5). An abandoned
provisioning command that is still running can finish on the host after a newer delivery has ended. A removal's second
unlink catches only an upload that finished before it; anything later is not handled.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_sweep_leaves_only_the_copy_for_reconnect,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::either_unlink_failure_keeps_the_slot_unknown,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::removal_catches_an_upload_during_the_sweep,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_gh_setup_keeps_the_file_and_retries_only_the_unfinished_slot,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_save_succeeds_despite_a_failed_launch_write,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_launch_copy_left_behind_does_not_prevent_github_removal,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_refused_launch_does_not_prevent_github_removal_on_ssh,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_save_reports_a_pass_stopped_by_replaced,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_launch_record_write_leaves_no_codex_stamp_after_github,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_host_removed_during_launch_gets_no_github_request,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_launch_upload_leaves_time_for_github,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::none_removes_a_token_whose_gh_setup_failed,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_change_whose_reply_was_lost_is_undone_when_the_earlier_choice_returns,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_delivery_abandoned_at_the_deadline_is_resent_when_the_save_returns,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_delivery_abandoned_with_its_connection_is_resent_on_reconnect,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::delivery_orders_grow_per_host_and_slot_from_the_clock,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_second_behind_answer_is_reported_as_a_failed_delivery,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_helm_whose_orders_start_below_the_supervisors_resends_above_them,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_behind_at_the_largest_order_fails_without_raising,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_replaced_answer_on_the_newest_lease_is_a_failed_push,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_replaced_answer_on_an_older_lease_leaves_the_slot_to_the_newer_one,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_newer_connection_ending_hands_delivery_back_to_the_older_one,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::forgetting_a_host_starts_its_delivery_orders_from_the_clock

### R-FXK33: Slot order

Each name is resolved at its own slot, so a later missing retained selection cannot withhold an earlier successful
replacement.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_deleted_github_selection_does_not_block_endpoint_replacement,
review

### R-210AQ: The GitHub stamp covers helper setup

Ordinary SSH hosts get no helper setup (R-2DMB9), so their GitHub stamp records the token file alone.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::recreated_github_names_do_not_match_a_previous_delivery

### R-HR7TV: Guarded record writes

Both the record's reads and its writes are guarded by the row's exact kind as well as the entry identity, so delivery
for one kind of host never reads or writes another kind's row.

enforced_by: review

### R-MPQRS: The per-host delivery mutex

Beyond R-64NN4 (each host serializes its credential deliveries): a per-host mutex serializes setup, connect,
replacement, take-over cleanup (R-VFXDK) and an ordinary SSH host's credentials save. Each noncancellable `Db::call`
write holds its guard until it finishes, so cancelling the caller cannot let later work overtake a queued SQLite update.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_cancelled_record_write_keeps_serialization_until_sqlite_finishes,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::replacement_deadline_includes_waiting_for_the_host_lock

### R-7JGF0: Recovering a legacy host's home

enforced_by: review

### R-PTR5G: The cleanup's read and install

The cleanup streams the merged result through backend stdin into a mode-0600 atomic install.

enforced_by: review

### R-WA32Z: Claude's cleanup needs objects

enforced_by: review

### R-D2WRD: Codex cleanup removes only Farhelm's selection

Beyond R-XM628 (a stamp from an earlier Farhelm endpoint authorizes one cleanup of Farhelm's entries in the Codex
config): `toml_edit` removes only a `farhelm` selection in `model_provider` and that provider's
`experimental_bearer_token`, preserving the table, unrelated keys and comments.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/agent_endpoints.rs::codex_cleanup_keeps_provider_tables_and_unrelated_settings,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_none_cleans_legacy_endpoint_once_without_touching_auth

### R-C4P1G: Missing or clean files settle the cleanup

A settled cleanup is not retried.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_cleanup_preserves_unrelated_and_absent_settings,
review

### R-Z6EBN: When Codex cleanup runs

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_none_cleans_legacy_endpoint_once_without_touching_auth,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::tokenless_codex_waits_for_hello_and_keeps_unstamped_settings

### R-RW2DS: Cleared commits before the upload

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment

### R-XSVRY: Retiring the old Claude settings keys

The hello refuses a supervisor that still expects settings-file credentials before it can accept a session command; a
supervisor that passes it injects Farhelm-managed launch credentials from its private state file (R-ZVWEX).

enforced_by: review

### R-390R6: The seed's share of the deadline

The seed uses the first third of the existing delivery deadline, so a slow settings update leaves time for credentials.

enforced_by: review
