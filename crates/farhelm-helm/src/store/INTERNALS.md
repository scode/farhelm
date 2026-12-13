# The helm store: internals

Rules for changing how `helm.db` is opened, synced, checkpointed and recorded into. The store owns the schema and its
migrations; the rules about what some tables mean live with the module that uses them. The session cache and the
viewer-state tables (`session_cache`, `session_seen`, `session_notification_marks`, `session_pins`, `session_mutes`,
`session_blocked`, `session_groups`, `session_group_members`) are governed by `crates/farhelm-helm/src/session_list`.
The stored environment seal (R-TKV17, R-J8BDP, R-PKYN7) and the deletion proof the store requires before forgetting an
environment host row (R-SQ5AE) are stated here.

## Summary

- R-VQGS2: Owning helm-store opens try WAL before migrations and continue in the current mode with a warning if that
  fails; non-owning opens never convert.
- R-R87KW: Schema migration and local-row setup are atomic or repeatable database-only work.
- R-D550Q: Schemas 107 and 109 rewrite stored JSON keys by path; their paths never follow later renames, current code
  must accept what they write, and replaying 107 over current rows changes nothing (109's replay is not a no-op).
- R-P98PP: The separate checkout-config CLI opener keeps FULL sync.
- R-CEPQG: Shared read-write opens set the supervisor's 6 MiB journal size limit at WAL rewind.
- R-68XSY: Owning opens refresh planner statistics as needed and log store sizes after schema setup.
- R-GBCK3: An orderly stop attempts a truncating WAL checkpoint after writers drain, waiting up to 250 ms on locks; the
  macOS app normally exits before the helm reaches it.
- R-4VQPH: Permission memory and launch history come from the user's submitted selection
  (`CreateAcceptance::explicit_selection`), never from the supervisor's reply.
- R-TKV17: `hosts.environment_sealed_at` (Unix seconds) and the host are the only finality state the helm stores on
  disk.
- R-J8BDP: The seal timestamp is written under the provisioning lock after the ownership check and before the provider
  call; retries keep the first timestamp.
- R-PKYN7: The destruction failure reason is kept only in memory, and removing the host clears the seal in the same
  transaction.
- R-SQ5AE: The store forgets a Tensorlake or Podman environment host row only when handed an `environment::Destroyed`
  proof for that row, and refuses to retarget such a row.

## Rules

### R-VQGS2: Who converts the journal

Ordinary helm store opens share the supervisor's journal setup. An owning open whose conversion fails, or does not
return `wal`, logs a warning and continues.

enforced_by:
test:crates/farhelm-helm/src/store.rs::open_selects_durability_by_ownership_and_preserves_the_cli_exception, review

### R-R87KW: Migrations need no special durability

Because they touch only the database and are atomic or safely repeatable, their durability under NORMAL needs no special
handling.

enforced_by: review

### R-D550Q: Migrations that rewrite stored JSON keys

Schema 107's subscription-login cleanup (`REMOVE_SUBSCRIPTION_LOGINS`) directly rewrites JSON paths in
`hosts.tensorlake_credential_delivery` (`claude_environment`, `codex_environment`, `claude`, `codex`, `codex_auth`;
R-FZTH7) and `tensorlake_recipes.spec_json` (`claude_login_credential`, `codex_login_credential`), each under a
`json_valid` guard, and its `credentials` delete matches the serde-encoded kind (`'"claude_login"'`). The step's paths
name schema-106 keys and must not follow later renames: a rename needs its own later step. Current decoding must accept
what the step writes (such as `"Absent"` at `$.claude`), and replaying it over current rows must stay a no-op. Schema
109's recipe-host refresh sets `$.claude_environment` to null in the same column under the same kind of guard. Its path
names the schema-108 key and current decoding must accept the null it writes, but replaying it is not a no-op: it clears
any non-null stamp on a Tensorlake host, including one current delivery wrote.

enforced_by:
test:crates/farhelm-helm/src/credentials_tests.rs::schema_107_drops_subscription_logins_and_preserves_everything_else,
test:crates/farhelm-helm/src/store.rs::schema_109_refreshes_a_container_once_and_leaves_its_ssh_place_alone, review

### R-P98PP: The checkout-config CLI keeps FULL

That opener does not migrate and is not part of the WAL/NORMAL policy.

enforced_by: test:crates/farhelm-helm/src/store.rs::open_selects_durability_by_ownership_and_preserves_the_cli_exception

### R-CEPQG: The journal size limit

Both programs take the limit from one shared constant (`JOURNAL_SIZE_LIMIT` in `crates/farhelm-common/src/db.rs`), so it
cannot drift between them.

enforced_by: review

### R-68XSY: Statistics and size logging at open

enforced_by: review

### R-GBCK3: The checkpoint on an orderly stop

The macOS app normally exits before the helm reaches that checkpoint, so it usually does not run there.

enforced_by: review

### R-4VQPH: History records the explicit selection

Beyond R-0S4WZ (only explicit GUI selections shape GUI defaults and suggestions): the field recorded from is
`CreateAcceptance::explicit_selection`.

enforced_by: test:crates/farhelm-helm/src/store.rs::only_an_explicit_selection_shapes_history_and_remembered_defaults

### R-TKV17: Finality state on disk

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_89_remembers_only_the_first_seal_attempt_until_host_removal

### R-J8BDP: Writing the seal timestamp

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_89_remembers_only_the_first_seal_attempt_until_host_removal,
review

### R-PKYN7: The failure reason and clearing the seal

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_89_remembers_only_the_first_seal_attempt_until_host_removal,
review

### R-SQ5AE: The store requires a deletion proof

`remove_host_row` refuses a Tensorlake or Podman environment row without an `environment::Destroyed` proof for that
host. Teardown constructs the proof, as does registration rollback before a create request. A retarget of such a row is
refused at the store as well (`DestinationManaged`); no proof permits one, since an environment's destination cannot be
corrected.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::the_store_refuses_to_lose_a_sandbox, review
