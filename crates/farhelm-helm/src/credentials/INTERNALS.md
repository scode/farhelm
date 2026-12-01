# Credentials: internals

Rules for changing the catalog's storage and the delivery component: where secrets may live in memory, what the per-host
delivery record holds, the order and independence of delivery slots, how deliveries to one host are serialized, and how
the one-time legacy settings cleanup and the onboarding seed edit a host's agent files.

## Summary

**Secrets in storage and memory**

- R-FNKHG: Credential values are stored apart from shared preferences and the Tensorlake account singleton.
- R-FBY6W: A credential's revision and value come from one read; the delivery record and a connection's active recipe
  selection hold metadata only.

**The delivery record and its slots**

- R-Q6YPE: The delivery record holds the known home and per-slot stamps (legacy cleanup and launch environment per
  agent, Codex auth, GitHub token) identifying name, revision and creation UUID (list in detail).
- R-0FYHC: Each delivered file's stamp commits before the next file is attempted; unknown slots retry.
- R-FXK33: Delivery reconciles the combined launch environment, then Codex auth, then GitHub, resolving each name at its
  own slot.
- R-210AQ: A successful GitHub stamp implies helper setup succeeded, so ordinary token replacements do not rerun it.
- R-HR7TV: Delivery-record writes require the same host entry identity and environment binding.

**Serializing deliveries to a host**

- R-MPQRS: A per-host mutex serializes setup, connect and replacement; its guard moves through each noncancellable
  `Db::call` write, so a cancelled caller cannot let later work overtake.
- R-7JGF0: Legacy hosts recover their home with a bounded read-only backend query, without rerunning user-manager
  preparation.

**Editing agent files on the host**

- R-PTR5G: The one-time legacy cleanup reads at most 1 MiB of settings and installs the merged result atomically, mode
  0600, through backend stdin.
- R-WA32Z: Claude's legacy cleanup requires the settings JSON, and any existing `env`, to be objects.
- R-D2WRD: Codex cleanup removes only a `farhelm` `model_provider` selection and that provider's
  `experimental_bearer_token`, preserving the table, other keys and comments.
- R-C4P1G: A missing or already clean settings file settles the legacy cleanup.
- R-Z6EBN: Codex cleanup runs after a compatible connection, in None and Subscription modes too.
- R-RW2DS: A successful legacy cleanup commits Cleared before the snapshot upload, so an upload retry preserves later
  settings edits.
- R-XSVRY: A helm may retire its earlier Claude settings-file credential keys during delivery, because the hello refuses
  supervisors that still expect them.
- R-390R6: The onboarding seed uses at most the first third of the delivery deadline, leaving time for credentials.

## Rules

### R-FNKHG: Credentials are their own store

enforced_by: review

### R-FBY6W: One read for revision and value

The revision and value come from the same credential read, and the record and the connection's active recipe selection
carry metadata only.

enforced_by: review

### R-Q6YPE: What the delivery record holds

The record holds the known absolute home, separate legacy cleanup and launch-environment stamps for Claude and Codex,
plus stamps for Codex auth and the GitHub token. Endpoint stamps include the URL and, if a token is selected, its name,
revision and creation UUID. A Claude subscription stamp uses its name, revision and creation UUID.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::container_connections_resolve_shared_recipe_selections_and_delivery_records,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::recreated_claude_login_replaces_the_previous_subscription_stamp,
review

### R-0FYHC: Stamps commit file by file

Beyond R-64NN4 (each host remembers successes per setting, and a later failure does not undo an earlier success): each
successful file's stamp commits before the next file is attempted. Unknown slots retry.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_auth_success_is_durable_before_later_github_failure,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_without_gh_keeps_the_file_and_retries_only_the_unfinished_slot

### R-FXK33: Slot order

Each name is resolved at its own slot, so a later missing retained selection cannot withhold an earlier successful
replacement.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_deleted_github_selection_does_not_block_endpoint_replacement,
review

### R-210AQ: The GitHub stamp covers helper setup

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::recreated_github_names_do_not_match_a_previous_delivery

### R-HR7TV: Guarded record writes

enforced_by: review

### R-MPQRS: The per-host delivery mutex

Beyond R-64NN4 (each host serializes its credential deliveries): a per-host mutex serializes setup, connect and
replacement. Its owned guard moves through each noncancellable `Db::call` write, so cancelling the caller cannot let
later work overtake a queued SQLite update.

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
supervisor that passes it injects Claude recipe credentials from its private state file (R-ZVWEX).

enforced_by: review

### R-390R6: The seed's share of the deadline

The seed uses the first third of the existing delivery deadline, so a slow settings update leaves time for credentials.

enforced_by: review
