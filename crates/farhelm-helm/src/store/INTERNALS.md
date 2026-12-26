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
- R-D550Q: Schemas 107, 109, 111, 115 and 119 rewrite stored JSON under `json_valid` guards. Their paths never follow
  later renames and current code must accept what they write. Only 107 is safe to replay unchanged. Schema 111
  invalidates tokenless Claude launch stamps on all hosts, including ordinary SSH hosts. Schemas 115 and 119 invalidate
  the Claude launch and GitHub stamps of every environment host and every ordinary SSH host.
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
- R-PKYN7: The seal record keeps the destruction failure reason only in memory. Removing the host clears the seal in the
  same transaction. A late session Delete that ran the failed destruction also saves the reason as a notice (R-MGMZY). A
  late whole-environment Delete saves it only if the helm did not know of the seal when that Delete began (R-3575J).
- R-SQ5AE: The store forgets a Tensorlake or Podman environment host row only when handed an `environment::Destroyed`
  proof for that row or the user's choice to forget a Tensorlake sandbox that no saved key can confirm (R-ZSN74), or in
  the transaction that forgets a gone container host with everything recorded there (R-S6JK2), and refuses to retarget
  such a row.
- R-3F6RH: The configuration bundle's classification of every table, column and stored Rust type is the one place an
  export's contents are decided; a new table or column, or a new field of a stored type it lists, does not build or test
  until it is classified, and a carried column the import does not write fails a test.
- R-JVDBW: Configuration export holds the live connection only for `VACUUM INTO`; bundle copies live in private scratch
  directories beside `helm.db`, removed when the operation ends or on ordinary Quit (which refuses new ones), and never
  swept at start-up.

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
`json_valid` guard, and its `credentials` delete matches the serde-encoded kinds `'"claude_login"'` and
`'"codex_login"'`. The step's paths name schema-106 keys and must not follow later renames: a rename needs its own later
step. Current decoding must accept what the step writes (such as `"Absent"` at `$.claude`), and replaying it over
current rows must stay a no-op. Schema 109's recipe-host refresh sets `$.claude_environment` to null in the same column
under the same kind of guard. Its path names the schema-108 key and current decoding must accept the null it writes, but
replaying it is not a no-op: it clears any non-null Claude launch stamp on a recipe host (Tensorlake sandbox or Podman
container), including one current delivery wrote.

Schema 111 sets `$.claude_environment` to null in every valid delivery record where
`$.claude_environment.Endpoint.credential` is JSON null. The `json_valid` guard leaves malformed records alone. Recipe
hosts and ordinary SSH hosts reconcile the shared file on reconnect (R-FZTH7), receiving the placeholder if the current
selection still calls for it. Keep the schema-110 paths and accept the null on read. Replaying this step would also
invalidate current tokenless Claude stamps.

Schema 115 sets `$.claude_environment` and `$.github` to null in every valid delivery record of an environment host
(R-FZTH7). Its paths name the schema-114 keys and current decoding must accept the nulls. Replaying it would clear
stamps that current delivery wrote.

Schema 119 does what schema 115 does, for every ordinary SSH host (R-FZTH7). Its paths name the schema-118 keys and
current decoding must accept the nulls. Replaying it would clear stamps that current delivery wrote.

enforced_by:
test:crates/farhelm-helm/src/credentials_tests.rs::schema_107_drops_subscription_logins_and_preserves_everything_else,
test:crates/farhelm-helm/src/store.rs::schema_109_refreshes_a_container_once_and_leaves_its_ssh_place_alone,
test:crates/farhelm-helm/src/store.rs::schema_111_invalidates_only_explicitly_tokenless_claude_stamps,
test:crates/farhelm-helm/src/store.rs::schema_115_forgets_every_environment_hosts_deliveries_once,
test:crates/farhelm-helm/src/store.rs::schema_119_forgets_every_ordinary_ssh_hosts_deliveries_once, review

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

`remove_host_row` refuses a Tensorlake or Podman environment row without an `environment::Destroyed` proof for that host
or the user's choice to forget a Tensorlake sandbox that no saved key can confirm (R-ZSN74). That choice is a separate
value and is never turned into a proof. Teardown constructs the proof, as does registration rollback before a create
request. A retarget of such a row is refused at the store as well (`DestinationManaged`); no proof permits one, since an
environment's destination cannot be corrected.

The transaction that forgets a container host is a separate function and builds no proof either.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::the_store_refuses_to_lose_a_sandbox,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::the_choice_to_forget_holds_for_one_tensorlake_host,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_failed_write_drops_nothing,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_confirmed_forget_leaves_nothing_of_the_host, review

### R-3F6RH: One classification decides what travels

`store::config_bundle` lists every table as portable, installation-bound or SQLite bookkeeping, and every column of a
portable table as carried (the import writes the bundle's value), reset (the export writes a fixed value and the import
keeps or mints its own), or handled specially (a secret, an identity, a host reference, an order the import renumbers,
an ordinary SSH host's separately opted-in outbound tunnels, or a host permission grant, which travels only on SSH
rows). Export refuses a database holding a table the list does not name, and a test compares the list with a fresh
database's `sqlite_master` and `pragma_table_info`. The import's statements are written by hand, so a second test checks
that every carried column is named in the statements the import runs for its table. The stored Rust shapes an export or
import rewrites (`Preferences`, the ntfy and Tensorlake settings, `StoredHostCredentials`, `StoredEndpoint`, `Recipe`,
`RecipeState`) are destructured without `..`, and host kinds and container places are decided only through
`HostKind::config_bundle_role`, `HostKind::removal_deletes_machine` and `Place::remap_host_id` (R-48XTJ), so a new
field, kind or place fails to compile until someone decides whether it travels. Template fields and custom agent
definitions travel as whole JSON values and are not destructured.

Why: a column added for one feature must not start leaving the machine, or stop arriving, without anyone deciding so.

enforced_by: test:crates/farhelm-helm/src/store/config_bundle.rs::every_table_and_column_is_classified,
test:crates/farhelm-helm/src/store/config_bundle.rs::every_carried_column_is_written_by_an_import, review

### R-JVDBW: Bundle work stays off the live connection

`VACUUM INTO` copies a consistent snapshot, committed WAL content included, under the connection lock; scrubbing,
compaction and packing run on the copy afterwards, and loading never touches the live database. Copies go in a fresh
mode-0700 directory beside `helm.db`, on the state directory's private filesystem rather than a shared temporary
directory, and are removed when the operation ends. Ordinary Quit can skip destructors, so the app's quit path removes
the active ones, for an export, an import or an import's inspection, and refuses new ones (R-NVVVC). A crash or
force-quit can still leave one behind; only an explicit export or import creates them, so no start-up sweep or lock is
added (R-CH45P, R-7NVTN). A state directory path that is not valid UTF-8 is refused before an export's copy or a load's
scratch database is opened (R-039HR).

enforced_by:
test:crates/farhelm-helm/src/store/config_bundle.rs::quit_removes_active_bundle_directories_and_refuses_new_ones,
test:crates/farhelm-desktop/src/lib.rs::desktop_quit_closes_configuration_bundle_scratch,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_export_holds_exactly_a_manifest_and_a_scrubbed_database,
test:crates/farhelm-helm/src/store/config_bundle.rs::the_exported_copys_connection_keeps_temporary_data_in_memory,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_state_folder_that_is_not_utf8_is_refused_by_name, review
