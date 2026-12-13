+++
summary = "helm.db: where it lives and what it holds, WAL/NORMAL with FULL for trust revocations, the macOS fsync limit, backup sidecars, provider columns; INTERNALS: journal conversion, migration durability, the stop checkpoint, the environment seal and deletion proof; session and viewer-state tables are session_list's."
# The supervisor store stays a dependency for its rules, not its code: the helm's durability rules are stated against
# it (R-0MBZD shares its macOS limit, R-GTAAP relies on the identity it keeps durable), and both stores open through
# the same shared SQLite plumbing.
depends = ["crates/farhelm-common","crates/farhelm-helm/src/client","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/tensorlake","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/store"]
wire_depends = ["crates/farhelm-supervisor"]
implements = ["durability-and-upgrades","environments-credentials","harness-claude","settings-and-preferences","session-list","sessions-restart","destructive-consent","terminal-links","open-url-and-tunnels","file-links","hosts-provisioning","terminal-core","app-updates","feedback-announcements-help","desktop-chrome-and-ui","agent-integration","launch-agent-options","templates-quick-launch","session-view","hosts-connection","templates","launcher-flow","harness-grok","agent-cli-approvals","agent-cli-launch","session-status-row","session-identity","environments-sandbox-sessions","environments-containers","tensorlake-hosts","harness-cursor","checkouts","notifications-notices","notifications-alerts"]
mixed = ["crates/farhelm-helm/src/store"]

[[owns]]
path = "crates/farhelm-helm/src/store.rs"
tag = "permanent"
reason = "module file beside its directory"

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
- R-7D4YH: Trust-revoking writes, including every save of an ordinary SSH host's credential choices, and the environment
  seal run at FULL (EXTRA under a rollback journal) before acknowledgement and then restore the prior sync. Unrelated
  preference patches stay NORMAL in WAL mode (list in detail).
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
- R-KYHFQ: `hosts.credentials_json` holds an ordinary SSH host's credential choices by name, appended without rebuilding
  `hosts` and allowed only on ordinary SSH rows and as valid JSON; a value that does not decode lists as nothing
  selected and delivery reports it unreadable and keeps the files it last delivered. Those hosts keep their delivery
  record in `hosts.tensorlake_credential_delivery`, and identity adoption, in the same transaction that adopts the new
  identity, clears the choices and removes the state-file stamps from any host's existing delivery record (a NULL record
  stays NULL; one that is not valid JSON becomes NULL).

## Rules

### R-WK3VG: Where helm state lives and what it holds

The database holds the host registry (SSH destinations, host identities and optional aliases), the last-known session
cache (which survives helm restarts), the `web_token` and `device_sessions` sign-in tables (never read), and the one
client preference row every client shares (list order, last-selected session, compact rows, host setup and removal
confirmation choices, and more fields: `farhelm_proto::ui_channel::Preferences` lists them). It also holds composer,
launch, folder and environment history, launch templates, checkout configuration, credentials, ordinary SSH hosts'
credential choices, ntfy alerts, the viewer-state tables (seen stamps, notification marks, pins, mutes, blocked marks,
groups), and the Tensorlake account and recipes.

enforced_by: review

### R-ZVRRD: WAL with NORMAL sync

This weakens no database consistency; a process crash preserves commits.

Accepted gap: the last commits may be lost on an OS crash or power loss.

enforced_by: test:crates/farhelm-helm/src/store.rs::open_selects_durability_by_ownership_and_preserves_the_cli_exception

### R-7D4YH: Trust revocations are written at FULL

The writes are host removal, every save of an ordinary SSH host's credential choices (including clearing them), all five
host permission setters (host commands, managing sessions on the agent's own host, YOLO and both browser-link
permissions), preference patches that set or clear tunnel consent, saving an agent's hook-setup consent
(`set_agent_hook_setup`), and, though it revokes no trust, recording an environment seal (`remember_environment_seal`).

Why: so a power loss cannot restore acknowledged trust revocations, and so a saved seal survives a power loss and a
restarted helm can still finish the destruction (R-J8BDP), subject to the macOS limit in R-0MBZD.

enforced_by: test:crates/farhelm-helm/src/store.rs::trust_revocations_commit_with_full_sync, review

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
