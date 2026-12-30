+++
summary = "helm.db: where it lives and what it holds, WAL/NORMAL with FULL for trust revocations, the macOS fsync limit, backup sidecars, provider columns; INTERNALS: journal conversion, migration durability, the stop checkpoint, the environment seal and deletion proof; session and viewer-state tables are session_list's."
# The supervisor store stays a dependency for its rules, not its code: the helm's durability rules are stated against
# it (R-0MBZD shares its macOS limit, R-GTAAP relies on the identity it keeps durable), and both stores open through
# the same shared SQLite plumbing.
# The manager, preferences, approvals, agent_requests, provisioning and sessions modules are dependencies for their
# rules, not their code. Each states something this module's schema and writes keep: the manager the reserved local row
# and the host names and destinations (R-FMHRZ, R-4V6T5, R-S6C8B), preferences how the preference row is written
# (R-ZV6NH, R-183AG), approvals the per-host grants and the install a card's grant is bound to (R-KVKSP, R-JH9EB),
# agent_requests the durable registry namespace (R-AAMCS), provisioning what registering a probed host checks and
# writes in one transaction (R-NDRWS, R-9W7KC), and sessions the nullable tunnel consent (R-6VNWV).
depends = ["crates/farhelm-common","crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/approvals","crates/farhelm-helm/src/client","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/ntfy","crates/farhelm-supervisor/src/store"]
wire_depends = ["crates/farhelm-supervisor"]
implements = ["durability-and-upgrades","environments-credentials","harness-claude","settings-and-preferences","session-list","sessions-restart","destructive-consent","terminal-links","open-url-and-tunnels","file-links","hosts-provisioning","terminal-core","app-updates","feedback-announcements-help","desktop-chrome-and-ui","agent-integration","launch-agent-options","templates-quick-launch","session-view","hosts-connection","templates","launcher-flow","harness-grok","agent-cli-approvals","agent-cli-launch","session-status-row","session-identity","environments-sandbox-sessions","environments-containers","tensorlake-hosts","harness-cursor","checkouts","notifications-notices","notifications-alerts"]
implements_rules = ["R-2CQ24", "R-XYM7C", "R-GTD84", "R-AM5N4", "R-CTAZT", "R-PPJJJ", "R-BDE4P", "R-3PHWN", "R-NEGBF", "R-8TTK1", "R-ZKT83"]
mixed = ["crates/farhelm-helm/src/store"]

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the configuration bundle rules (R-YDKKK, R-XQSR9, R-YQD2C) and the SSH host settings they govern take the file past 15.0 KB"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "the SSH host tunnel rule (R-GRY51) adds distinct failure and adoption guarantees alongside the credential and bundle rules"

[[owns]]
path = "crates/farhelm-helm/src/store.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-helm/src/store/config_bundle.rs"
tag = "permanent"
reason = "configuration bundle export, validation and import over helm.db (R-YDKKK, R-XQSR9, R-YQD2C)"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/helm-v26.sql"
tag = "permanent"
reason = "frozen schema dump used by the checkout-config CLI schema-refusal test"

[[owns]]
path = "crates/farhelm/tests/fixtures/helm-v26.db"
tag = "permanent"
reason = "frozen helm.db at schema 26 for the checkout-config CLI test; a test fixture of the helm store's schema"
+++

# The helm store

What the rest of the helm, and anyone who backs up or restores Farhelm's state, may rely on from `helm.db`: where it is,
what it holds, and how durable a write is once it returns.

## Summary

- R-WK3VG: Helm state lives in SQLite at ~/.local/state/farhelm/helm.db: host registry, session cache, unread legacy
  sign-in tables, the shared preference row and more (list in detail).
- R-ZVRRD: Ordinary read-write connections use `synchronous=NORMAL` only after reading back an actual WAL mode, else
  keep FULL (exceptions: R-7D4YH, R-P98PP); losing the last commits on an OS crash or power loss is accepted.
- R-7D4YH: Trust-revoking writes, including identity adoption, every save of an ordinary SSH host's credential choices
  or outbound tunnels, Claude (Farhelm) consent and every configuration bundle import, and the environment seal run at
  FULL (EXTRA under a rollback journal) before acknowledgement and then restore the prior sync. Unrelated preference
  patches stay NORMAL in WAL mode (list in detail).
- R-0MBZD: On macOS, FULL and EXTRA writes are durable only to the drive's cache because SQLite does not request
  `F_FULLFSYNC` (accepted gap).
- R-GTAAP: First-contact identity recording may stay at NORMAL sync, since a lost copy is relearned from the
  supervisor's durable identity.
- R-KH4NV: Backup and restore keep each database with its own `-wal` and `-shm` files and remove current sidecars absent
  from the backup before restoring.
- R-92SCR: Provider and place host are nullable `hosts` columns added without rebuilding the table; a NULL provider
  means Tensorlake.
- R-VDPNA: The on-disk `tensorlake_sandbox` column keeps its name and serves as the environment-name column; it is
  renamed only in code.
- R-KYHFQ: `hosts.credentials_json` stores ordinary SSH host credential choices by name (valid JSON, appended without
  rebuilding `hosts`; unreadable values list empty and keep last delivered files); identity adoption clears choices and
  state-file stamps in the same transaction (detail).
- R-GRY51: Append `hosts.tunnels_json` without rebuilding `hosts`. Require NULL (no tunnels) except for valid JSON on
  ordinary SSH hosts. Unreadable lists appear empty in Hosts. On connection they report an error and open no ports.
  Saves check the identity at commit and adoption clears the list atomically (detail).
- R-F3K7T: One nullable `hosts` column records what this helm knows about who manages the host: nothing (NULL), this
  helm since it connected, or another helm's tag. Writes match the dialed configuration; a change of the connection
  settings (see detail for paths that Update fills in), adoption and import clear it; exports leave it out.
- R-3Y1Y9: `hosts.provisioning_warning_json`, appended without rebuilding `hosts`, holds a host's setup or Update
  warnings and whether they were dismissed, as valid JSON or NULL. An unreadable value lists as absent, adoption clears
  it, and exports and imports never carry it. Dismiss applies only if the stored list still matches the one shown.
  Saving the same list keeps dismissal. A changed list resets it. See detail for clean runs, connection edits, sync
  levels and allowed warning text.

**Configuration bundles**

- R-YDKKK: An export is a `.tar.gz` of `manifest.json` and a scrubbed, compacted `helm.db` copy without installation
  identity, Claude (Farhelm) consent, runtime state or environment hosts. Secrets and ordinary SSH host outbound tunnels
  each need their own opt-in (detail).
- R-XQSR9: Loading a bundle unpacks and decodes it under caps (including 32 MiB for everything it would push to the app,
  measured as sent), migrates and decodes it only in a private temporary copy, refuses schema 0 or newer, and refuses
  with fixed text that names no bundle value but the manifest's validated version (detail).
- R-YQD2C: An import replaces portable configuration, including validated ordinary SSH host outbound tunnels, in one
  transaction, keeping this installation's identity, own host and its grants, and per-install state except tunnel
  consent, which it resets; an imported SSH host matching this machine's identity arrives unpinned with its permission
  grants, credential choices and outbound tunnels cleared and container templates pointing at it disabled; environment
  hosts, recipe artifacts, live work, or this machine's own identity not being recorded or having an unresolved conflict
  seen in this helm run on the same protocol version (changed or duplicate, failed Retries included) block it (detail).
  Remote session organization and recent folders are lost even for returning SSH hosts. Local sessions keep theirs.

## Rules

### R-WK3VG: Where helm state lives and what it holds

The database holds the host registry (SSH destinations, host identities and optional aliases), the last-known session
cache (which survives helm restarts), the `web_token` and `device_sessions` sign-in tables (never read), and the one
client preference row every client shares (list order, last-selected session, compact rows, host setup and removal
confirmation choices, and more fields: `farhelm_proto::ui_channel::Preferences` lists them). It also holds composer,
launch, folder and environment history, launch templates, checkout configuration, credentials, ordinary SSH hosts'
credential choices and outbound tunnels, persisted host setup and Update warnings, ntfy alerts, the viewer-state tables
(seen stamps, notification marks, pins, mutes, blocked marks, groups), and the Tensorlake account and recipes.

enforced_by: review

### R-ZVRRD: WAL with NORMAL sync

This weakens no database consistency; a process crash preserves commits.

Accepted gap: the last commits may be lost on an OS crash or power loss.

enforced_by: test:crates/farhelm-helm/src/store.rs::open_selects_durability_by_ownership_and_preserves_the_cli_exception

### R-7D4YH: Trust revocations are written at FULL

The writes are host removal, forgetting a gone container host with everything recorded there (R-S6JK2), identity
adoption, a container host check that finds another machine or user account than the one recorded, at the saved address
of an SSH host without a recorded Farhelm identity, and so replaces or releases its unused Podman place claim (which
disables its container templates and clears its recent container setups, R-43XN2, R-9E7MH), every save of an ordinary
SSH host's credential choices or outbound tunnels (`save_host_tunnels`, including clearing them), all five host
permission setters (host commands, managing sessions on the agent's own host, YOLO and both browser-link permissions),
preference patches that set or clear tunnel or Claude (Farhelm) consent, saving an agent's hook-setup consent
(`set_agent_hook_setup`) or its automatic folder trust (`set_agent_trust`), the transaction that replaces the
configuration from a bundle (`apply_config_bundle`, which can revoke every SSH host's grants and outbound tunnels, every
credential and tunnel consent at once, R-YQD2C), and, though it revokes no trust, recording an environment seal
(`remember_environment_seal`).

Why: so a power loss cannot restore acknowledged trust revocations, and so a saved seal survives a power loss and a
restarted helm can still finish the destruction (R-J8BDP), subject to the macOS limit in R-0MBZD.

enforced_by: test:crates/farhelm-helm/src/store.rs::trust_revocations_commit_with_full_sync,
test:crates/farhelm-helm/src/store.rs::moved_container_claims_disable_choices_at_full_sync,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_import_commits_at_full_sync, review

### R-0MBZD: The macOS durability limit

Accepted gap: the maintainer accepted this limit, which the supervisor's durability policy shares.

Why: the additional protection is marginal, and most Macs running Farhelm are expected to have batteries.

enforced_by: review

### R-GTAAP: First contact may use NORMAL

Why: a forgotten consumer copy of the identity is learned again from the supervisor's durable source identity.

enforced_by: review

### R-KH4NV: Backups keep their journal files

Why: so unrelated journal data is not replayed.

enforced_by: review

### R-92SCR: Provider columns on `hosts`

A NULL provider is how existing rows read as Tensorlake.

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::schema_83_appends_columns_without_rebuilding_hosts

### R-VDPNA: The environment-name column

enforced_by: review

### R-KYHFQ: Host credential choices and delivery records

A NULL `credentials_json` selects nothing, which is how every host reads after the schema 108 upgrade. The column is
appended rather than rebuilding `hosts`, which would cascade the table's dependent rows. Its CHECK admits a value only
on an ordinary SSH row: the local host's sign-ins are its own machine's and an environment's credentials come from its
recipe, so neither may carry host choices, whichever writer tries. The CHECK also admits only well-formed JSON, because
the credential catalog reads the column with SQLite's JSON functions, which raise on anything else; the host listing
still treats a malformed value as nothing selected, since a row edited with CHECKs off never passed it. A stored value
that does not decode shows as nothing selected in the host listing, while delivery reports it as unreadable and keeps
the files it last delivered; the host's next save replaces it.

Adoption clears the choices because they judged the install being replaced (R-NQMYN). From any kind of host's delivery
record it removes only the stamps of the files in the supervisor's state directory: `claude_environment` and
`codex_environment` (the agent-credentials file) and `github` (the GitHub token file), because they describe files
written to the install being replaced. The legacy settings stamps (`claude`, `codex`), the known home and the Claude
onboarding flag stay, because they describe the login's home and its agent files, not the replaced install. A NULL
record stays NULL: an ordinary SSH host's next connection treats it as never reconciled and runs a full delivery pass
anyway (R-HK5RP). A record that is not valid JSON becomes NULL rather than failing the adoption; delivery could not read
it anyway.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_108_adds_host_credential_choices_with_nothing_selected,
test:crates/farhelm-helm/src/store.rs::adoption_clears_host_credential_choices_and_delivery_records,
test:crates/farhelm-helm/src/store.rs::adoption_drops_a_malformed_delivery_record_instead_of_failing

### R-GRY51: Outbound tunnels belong to one SSH installation

NULL means no mappings, including on upgrade. The column CHECK admits a non-NULL value only for valid JSON on an SSH row
with neither an environment name nor a provider. Listing hosts treats an unreadable list as empty so the rest of the
registry stays usable. A connection must instead report the error and claim no ports, even if only one mapping is bad.

The entry can survive a change of installation. A save must still match the identity the user saw (R-1Z8ZE), and
adoption clears the column to NULL in the same immediate transaction that resets permissions and credential choices
(R-NQMYN).

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_112_adds_empty_ssh_host_tunnels,
test:crates/farhelm-helm/src/store.rs::host_tunnels_are_bound_to_the_recorded_identity,
test:crates/farhelm-helm/src/store.rs::unreadable_host_tunnels_fail_closed_but_do_not_break_the_listing, review

### R-F3K7T: Who manages a host

R-39HEM and R-QPEP8 say what the record decides. The column is appended without rebuilding `hosts`. A write is refused
if the row does not match the configuration that was dialed, as for identity (R-S5F87). A change to that configuration
(destination, remote program, remote state directory or Tailscale mode) clears it in the same write, whichever route
makes the change. When an Update starts and the host's supervisor answers through the entry's own settings, storing a
program or state directory that the entry left out is no such change: it names the supervisor that the entry already
reached, and clearing the record there would end automatic updates (R-39HEM) once the first one fails. If nothing
answers then, storing the plan's paths clears the record like any other change. Adoption clears it in its own
transaction (R-NQMYN). An import writes NULL itself, also for a bundle from an older version. Ordinary writes use NORMAL
sync: ownership is not a security boundary (R-QEC6R).

The schema step marks a row as connected to only where it holds signs of an earlier connection: an identity, and on an
ordinary SSH host also a credential delivery record, which a first connection writes and no import carries (R-HK5RP). An
identity alone is no sign, because imports carry identities (R-YQD2C), except in a database that was below schema 108
when the upgrade began: it recorded no delivery for ordinary SSH hosts and predates imports.

enforced_by: test:crates/farhelm-helm/src/store.rs::who_manages_a_host_survives_reopen_and_goes_with_a_connection_edit,
test:crates/farhelm-helm/src/store.rs::a_sandboxs_new_install_paths_clear_who_manages_it,
test:crates/farhelm-helm/src/store/podman.rs::a_containers_new_install_paths_clear_who_manages_it,
test:crates/farhelm-helm/src/store.rs::schema_116_marks_the_hosts_this_helm_has_connected_to,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_older_bundle_is_migrated_on_a_temporary_copy,
test:crates/farhelm-helm/src/provisioning.rs::a_failed_first_update_keeps_who_manages_the_host,
test:crates/farhelm-helm/src/manager.rs::a_skewed_host_keeps_who_manages_it, review

### R-3Y1Y9: Setup and Update warnings

Upgrade leaves the column NULL on every row. Saving the same list of warnings keeps `dismissed`. Different warnings
reset it. A clean setup or Update clears the column (R-ADE27). Editing the host's connection settings keeps it. A
dismissal applies only while the stored warnings are the ones the user saw. Ordinary writes use NORMAL sync in WAL mode
(R-ZVRRD). Adoption clears the column in its FULL-sync transaction (R-7D4YH, R-NQMYN). It holds only Farhelm's own
warning text, never SSH error output (R-9AFPY).

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_118_keeps_hosts_and_their_dependents,
test:crates/farhelm-helm/src/store.rs::provisioning_warnings_survive_reopen_and_clear_on_adoption,
test:crates/farhelm-helm/src/store/config_bundle.rs::provisioning_warnings_never_travel, review

### R-YDKKK: What a configuration bundle holds

The manifest names the format (`farhelm-config-bundle`, layout version 1), the exporting build's version, the schema
version of the database beside it, whether credentials are included, and the launch templates that were bound to the
exporting machine's own host. Both members are regular files at mode 0600.

Never exported: the registry namespace, the creation build, entry UUIDs, the exporting machine's own host identity and
permission grants, credential incarnations, sign-in, session, viewer-state, launch, folder and environment history,
Podman claim, notice and announcement rows, environment hosts, recipe state, provider and delivery columns, what this
helm knows about who manages each host, persisted host setup and Update warnings, and the per-install preferences (last
selection, visit history, last container host, What's new baseline, welcome, the retired workspace-trust memory, pinned
voice input device, Claude (Farhelm) consent and tunnel consent). SSH hosts keep their identities, so the importing helm
verifies each and offers Take over. A template bound to an environment host is bound to the unmatchable
`host-not-exported`. App-level files and the Tensorlake SSH key are never part of a bundle. An export this version could
not import again is refused: one over the import caps, or one whose scrubbed copy fails the import's own checks
(R-XQSR9).

Unless the user opts into exporting ordinary SSH host outbound tunnels, the scrub sets `hosts.tunnels_json` to NULL.
This leaves the mappings in recipes alone.

Without credentials, the named credential catalog is deleted, recipes and SSH hosts keep their API endpoint base URLs
but name no token, the ntfy token and topic are removed with alerts off (keeping the blocked-agent choice, R-8FHWR), and
the Tensorlake API key is removed. With credentials, secrets stay and each credential's incarnation is replaced by a
placeholder. The scrub deletes under `secure_delete` and the copy is then compacted, so no removed value survives in
free pages or statistics.

Why: a moved configuration must not make two installations look alike, and the file may leave the user's control.

enforced_by:
test:crates/farhelm-helm/src/store/config_bundle.rs::an_export_holds_exactly_a_manifest_and_a_scrubbed_database,
test:crates/farhelm-helm/src/store/config_bundle.rs::claude_direct_consent_never_travels,
test:crates/farhelm-helm/src/store/config_bundle.rs::provisioning_warnings_never_travel,
test:crates/farhelm-helm/src/store/config_bundle.rs::ssh_host_tunnels_travel_only_on_their_own_opt_in,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_bundle_without_credentials_carries_no_secret_or_identity_bytes,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_bundle_with_credentials_carries_secrets_but_no_identity,
test:crates/farhelm-helm/src/store/config_bundle.rs::exporting_without_credentials_keeps_the_legacy_blocked_instruction,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_export_the_import_would_refuse_is_refused,
test:crates/farhelm-helm/src/store/config_bundle.rs::every_table_and_column_is_classified,
test:crates/farhelm-helm/src/store/config_bundle.rs::every_carried_column_is_written_by_an_import

### R-XQSR9: Loading an untrusted bundle

A bundle is input from another machine. Loading (shared by inspection and import) accepts at most 64 MiB of bundle, 256
KiB of manifest, 128 MiB of database, and a bounded decompressed tar stream (member caps plus framing overhead) with
exactly the two members as regular files by exact name and no PAX or GNU extended headers. The database is opened from a
private temporary directory, without create, in defensive mode with untrusted schema functions off; it must pass a quick
check and hold no trigger or view. Its schema version must match the manifest; 0 or newer is refused before any
confirmation, an older one is migrated on the temporary copy only, and the result must equal a freshly created schema.

The collections a configuration would push to the app are capped at 32 MiB in aggregate, on import and export alike,
measured as the JSON the app is sent for them (keys, order, helm-added fields and one recipe place per recipe at each
place that can run it) and not as raw text, so an imported configuration cannot exceed the UI channel snapshot frame cap
(R-5CAC5). Records are checked with the live write paths' validators — including 4 KiB caps on SSH host `destination`,
`remote_farhelm`, and `remote_state_dir`, and 16 KiB / 256-word caps on `wrapper_prefix` — and templates and custom
agents as stored rows load: templates pass the non-grandfathered field invariants (`TEMPLATE_FIELDS_CAP`, placement
exclusivity including `manifest.local_host_templates`, prompt/permission/wrapper/effort/container checks, custom-agent
ID shape, and the session name kind rules of R-E1FN4) while grandfathered save-only checks (R-WQSFF, R-SN1KA, R-7K330,
R-GAE06, R-ZKT83, R-HBESS, and R-MDN9D's legacy command-agent and placeholder checks) stay loadable. An SSH destination
written as `host:port` loads too, because earlier versions could save one (R-X2H20). Refused: an environment host, a
host ID below 1, anything but one row for the exporting machine, two hosts under one name, an override for a host the
bundle lacks, a `manifest.local_host_templates` entry that is missing or already carries a host or launch target, and a
manifest claiming no credentials over a database holding any secret or reference to one. With a confirmed digest, any
other bundle is refused before unpacking (R-MSEN9, R-D49ES). Refusals are fixed sentences that name no bundle value but
the manifest's `farhelm_version` (validated as printable ASCII of at most 64 bytes) and no decoder or SQLite diagnostic
(R-TD045); a state folder that is not valid UTF-8 is refused by name (R-039HR).

enforced_by: test:crates/farhelm-helm/src/store/config_bundle.rs::hostile_archives_and_databases_are_refused,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_oversized_extended_header_is_refused_unread,
test:crates/farhelm-helm/src/store/config_bundle.rs::the_unpacking_limit_fails_the_read_past_it,
test:crates/farhelm-helm/src/store/config_bundle.rs::bundles_with_inconsistent_hosts_or_references_are_refused,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_manifest_without_credentials_must_match_its_database,
test:crates/farhelm-helm/src/store/config_bundle.rs::refusals_never_echo_bundle_values,
test:crates/farhelm-helm/src/store/config_bundle.rs::newer_and_zero_schemas_are_refused_before_confirmation,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_older_bundle_is_migrated_on_a_temporary_copy,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_import_refuses_a_bundle_other_than_the_confirmed_one,
test:crates/farhelm-helm/src/store/config_bundle.rs::template_name_kinds_are_checked_as_writers_check_them,
test:crates/farhelm-helm/src/store/config_bundle.rs::invalid_ssh_host_tunnels_refuse_the_bundle_without_echoing_values,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_bundle_that_would_push_too_much_to_the_app_is_refused,
test:crates/farhelm-helm/src/store/config_bundle.rs::bundle_values_are_held_to_the_live_size_limits,
test:crates/farhelm-helm/src/store/config_bundle.rs::templates_no_release_could_save_are_refused,
test:crates/farhelm-helm/src/store/config_bundle.rs::every_grandfathered_template_shape_survives_a_move,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_export_the_import_would_refuse_is_refused,
test:crates/farhelm-helm/src/config_routes_tests.rs::the_measured_configuration_size_covers_the_real_snapshot, review

### R-YQD2C: Importing replaces the configuration

One immediate transaction at FULL sync (R-7D4YH) replaces preferences other than the per-install ones R-YDKKK lists
(those keep this installation's values, except that tunnel consent is reset), every ordinary SSH host, checkout settings
and overrides, launch templates, custom agents, credentials, recipes, ntfy and Tensorlake settings and recent GitHub
repositories. This machine's own row keeps its ID, entry UUID, identity and permission grants (they judged another
install, R-SFYZQ) and takes the bundle's alias and appearance. An automatic remote update choice the bundle leaves unset
keeps the destination's (R-6V7AK).

Replaced SSH hosts take their dependent rows with them, including session group membership, pins and pin order, mutes,
read marks and recent folders. Retire groups this empties (R-C17C9). Even hosts present in the bundle start fresh for
these records. Local session organization stays.

Imported SSH hosts get new entry UUIDs and keep their identities, except one whose identity equals this machine's, which
arrives without its identity and with all five permission grants, its saved credential choices (NULL, R-KYHFQ), and its
outbound tunnels (NULL, R-GRY51) cleared. Host references move to the destination's IDs: checkout overrides follow their
host, templates bound to the exporting machine's own host are bound to this machine's identity, and a container place
whose host did not travel, or whose SSH host had its identity stripped for matching this machine's, points at host 0,
which no registry row ever has, so it stays inapplicable (R-RHA5A, R-43XN2). Every other imported host's container
templates follow it, including a host that never had a recorded identity. Credentials get new incarnations at revision
1; a bundle without credentials clears the destination's. Recipe state starts empty, the checkout revision moves past
the destination's, tunnel consent is reset, and the waiting-alert cache is updated in the same database call.

Imported SSH hosts arrive with no persisted setup or Update warning, even if a bundle carried one (R-3Y1Y9).

Imported ordinary SSH hosts that do not collide with this machine's identity take the bundle's validated tunnel lists
(R-GTD84); a colliding row installs none. A bundle with no installable SSH host tunnels clears the destination's
ordinary SSH host tunnels. The counts for inspection and import come from the lists that will actually be installed,
excluding any cleared on a colliding row (R-1Z8ZE).

Import refuses while the destination has an environment host or a recipe whose state needs cleanup, when the caller
reports live work, and as busy unless the SSH hosts it would delete are exactly those the caller locked; unused Podman
probe claims do not block. It also refuses while this machine's own row has no recorded identity, or once this helm run
has frozen its host as an identity mismatch or a duplicate (R-NEN0F, R-K156Q), until that host connects again or its new
identity is adopted, because an SSH host in the bundle that is this same machine could then not be recognized and would
keep its trust (R-CC2S1). A failed Retry, a revived actor or removing the other entry of a duplicate does not lift that
refusal. On another protocol version the reported identity is unconfirmed and refuses nothing (R-NEN0F). The conflict is
remembered in memory only, so a helm restarted while the host stays unreachable allows an import, as in any ordinary
outage. Another Farhelm version's bundle needs the user's explicit acceptance. The result names what the running helm
must reconcile (module docs).

enforced_by:
test:crates/farhelm-helm/src/store/config_bundle.rs::import_keeps_this_machine_and_replaces_its_remote_hosts,
test:crates/farhelm-helm/src/store/config_bundle.rs::provisioning_warnings_never_travel,
test:crates/farhelm-helm/src/store/config_bundle.rs::ssh_host_tunnels_travel_only_on_their_own_opt_in,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_unset_remote_update_choice_keeps_the_destinations_saved_one,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_keeps_per_install_preferences_and_resets_tunnel_consent,
test:crates/farhelm-helm/src/store/config_bundle.rs::claude_direct_consent_never_travels,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_moves_host_references_onto_the_destination,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_import_waits_until_this_machine_has_an_identity,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_imported_host_claiming_this_machine_arrives_without_its_identity,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_imported_host_claiming_this_machine_arrives_without_its_trust,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_parks_only_the_colliding_hosts_container_templates,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_neither_announces_nor_keeps_tunnels_on_a_host_that_is_this_machine,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_import_without_credentials_clears_them_on_the_destination,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_import_with_credentials_mints_fresh_incarnations,
test:crates/farhelm-helm/src/store/config_bundle.rs::grandfathered_templates_and_custom_agents_survive_a_move,
test:crates/farhelm-helm/src/store/config_bundle.rs::import_prunes_groups_emptied_by_replaced_hosts,
test:crates/farhelm-helm/src/store/config_bundle.rs::environment_hosts_and_recipe_artifacts_block_an_import_but_probe_claims_do_not,
test:crates/farhelm-helm/src/store/config_bundle.rs::an_import_refuses_when_the_remote_hosts_changed_since_they_were_locked,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_version_mismatch_needs_explicit_acceptance,
test:crates/farhelm-helm/src/store/config_bundle.rs::every_setting_arrives_in_its_own_column,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_is_refused_while_this_machine_reports_another_identity,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_is_refused_while_this_machine_is_a_duplicate_of_an_ssh_host,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_failed_retry_keeps_an_import_blocked_after_a_local_mismatch,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_skewed_retry_keeps_an_import_blocked_after_a_local_mismatch,
test:crates/farhelm-helm/src/config_routes_tests.rs::adopting_the_local_identity_allows_an_import_before_reconnection,
test:crates/farhelm-helm/src/config_routes_tests.rs::reviving_the_local_actor_keeps_an_import_blocked_after_a_mismatch,
test:crates/farhelm-helm/src/manager.rs::a_retry_after_failed_setup_sends_the_newly_recorded_identity,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_skewed_local_identity_does_not_block_import
