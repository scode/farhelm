+++
summary = "helm.db: where it lives and what it holds, WAL/NORMAL with FULL for trust revocations, the macOS fsync limit, backup sidecars, provider columns; INTERNALS: journal conversion, migration durability, the stop checkpoint, the environment seal and deletion proof; session and viewer-state tables are session_list's."
# The supervisor store stays a dependency for its rules, not its code: the helm's durability rules are stated against
# it (R-0MBZD shares its macOS limit, R-GTAAP relies on the identity it keeps durable), and both stores open through
# the same shared SQLite plumbing.
depends = ["crates/farhelm-common","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/session_list","crates/farhelm-supervisor/src/store"]
wire_depends = ["crates/farhelm-supervisor"]
implements = ["durability-and-upgrades","settings-and-preferences","session-list","sessions-restart","destructive-consent","terminal-links","open-url-and-tunnels","file-links","hosts-provisioning","terminal-core","app-updates","feedback-announcements-help","desktop-chrome-and-ui","agent-integration","launch-agent-options","templates-quick-launch","session-view","hosts-connection","templates","launcher-flow"]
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

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "a small file of one-line durability rules whose details are short"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "11 one-line rule summaries put the summary at 31% of the file, over the 15% share"
+++

# The helm store

What the rest of the helm, and anyone who backs up or restores Farhelm's state, may rely on from `helm.db`: where it is,
what it holds, and how durable a write is once it returns.

## Summary

- R-WK3VG: Helm state lives in SQLite at ~/.local/state/farhelm/helm.db: host registry, session cache, unread legacy
  sign-in tables, the shared preference row and more (list in detail).
- R-ZVRRD: Ordinary read-write connections use `synchronous=NORMAL` only after reading back an actual WAL mode, else
  keep FULL (exceptions: R-7D4YH, R-P98PP); losing the last commits on an OS crash or power loss is accepted.
- R-7D4YH: Trust-revoking writes run at FULL (EXTRA under a rollback journal) and then restore the prior sync; unrelated
  preference patches stay NORMAL (list in detail).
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

## Rules

### R-WK3VG: Where helm state lives and what it holds

The database holds the host registry (SSH destinations, host identities and optional aliases), the last-known session
cache (which survives helm restarts), the `web_token` and `device_sessions` sign-in tables (never read), and the one
client preference row every client shares (list order, last-selected session, compact rows, host setup and removal
confirmation choices, and more fields: `farhelm_proto::ui_channel::Preferences` lists them). It also holds composer,
launch, folder and environment history, launch templates, checkout configuration, credentials, ntfy alerts, the
viewer-state tables (seen stamps, notification marks, pins, mutes, blocked marks, groups), the Tensorlake account and
recipes, and agent create bindings.

enforced_by: review

### R-ZVRRD: WAL with NORMAL sync

This weakens no database consistency; a process crash preserves commits.

Accepted gap: the last commits may be lost on an OS crash or power loss.

enforced_by: test:crates/farhelm-helm/src/store.rs::open_selects_durability_by_ownership_and_preserves_the_cli_exception

### R-7D4YH: Trust revocations are written at FULL

The writes are host removal, the host command permission, the YOLO setter, both browser-link permission setters, and
preference patches that set or clear tunnel consent.

Why: so a power loss cannot restore acknowledged trust revocations.

enforced_by: test:crates/farhelm-helm/src/store.rs::trust_revocations_commit_with_full_sync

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
