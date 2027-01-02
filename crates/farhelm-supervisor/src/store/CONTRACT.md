+++
summary = "supervisor.db: schema ladder and downgrade fence, durability policy, host identity, conversation report pins, create/checkout reservations and their frozen fingerprint encodings, over the SQLite plumbing in farhelm-common."
depends = ["crates/farhelm-common","crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/checkouts","crates/farhelm-supervisor/src/checkouts/trash"]
implements = ["durability-and-upgrades","session-creation","sessions-lifecycle","agent-cli-core","environments-sandbox-sessions","sessions-restart","notifications-notices","session-status-row","sessions-delete","agent-cli-launch","checkouts","harness-custom","harness-grok","hosts-connection","agent-integration","direct-agents"]
implements_rules = ["R-9BG71","R-SJSYW","R-H7VBZ","R-9V221","R-SHFRY","R-DJSKB","R-KG3RV","R-BT2N4","R-37YHE","R-YQAYC","R-1DHJ0","R-C34JG","R-RXSFZ","R-2RKBE","R-QQ90R"]

[[owns]]
path = "crates/farhelm-supervisor/src/store.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/supervisor-v17.sql"
tag = "permanent"
reason = "frozen schema-17 golden for migration tests (used by service/core.rs tests); crate test fixture dir"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/supervisor-v23.sql"
tag = "permanent"
reason = "frozen schema-23 golden for migration tests (store.rs tests); crate test fixture dir"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "consumer rules on durability, the schema ladder, conversation pins and the create reservations' frozen encodings, retention and refusal proof; splitting the store needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "the store rule summaries exceed the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Supervisor store: contract

What the supervisor's lifecycle code and startup, and through the supervisor the helm, may rely on from the supervisor's
database: where its state lives and how durable a commit is, the one-way schema ladder, how a conversation and its
report pin are written together, and the create reservations that make a keyed create idempotent across lost replies,
crashes and upgrades. The product promises behind these are in the durability-and-upgrades, session-creation and harness
parts. The rules for changing the store itself are in this module's `INTERNALS.md`.

## Summary

**The database and its durability**

- R-PWQWX: Supervisor state lives in SQLite, by default at ~/.local/state/farhelm/supervisor.db: sessions and their
  metadata, spawn idempotency keys, captured conversation identities, the host identity and the last boot id seen.
- R-9071Z: A reboot is detected by comparing the stored boot id with the current one (the kernel's boot id on Linux,
  `kern.bootsessionuuid` on macOS).
- R-0DVA3: Accepted: under WAL with `synchronous=NORMAL`, committed state survives a process crash, but an OS crash or
  power loss can lose the last commits.
- R-EA7E2: The host identity is generated once, at first run, and committed with a temporary FULL sync (EXTRA under a
  rollback journal) before it can reach a helm; the previous sync setting is restored before the identity is returned.
- R-W5NN8: Before showing a fresh Codex or Claude (Farhelm) root, including on `/clear` or adoption, require its
  checkpoint and withdraw any capture and provenance together for that session and launch generation at FULL sync (EXTRA
  under rollback). Leave no saved ID until a checkpoint confirms the agent took the first user turn or a Codex cold read
  proved persistence.
- R-7E0PW: Accepted: on macOS, FULL and EXTRA make a write durable only up to the drive's cache.
- R-ST22X: Schema migrations are atomic, database-only operations: a lost migration leaves a complete earlier schema to
  migrate again.
- R-RW091: Older builds' SQLite can open a WAL database; each database's `-wal` and `-shm` files sit beside it, so
  copying only the database file while Farhelm runs can omit committed changes.

**The schema ladder**

- R-BPV4V: Every supervisor schema step is one-way: a build at the previous schema refuses the upgraded database.
- R-2BAZZ: The environment seal is stored as `supervisor_meta.sealed` through a schema step, so a build from before the
  seal refuses a sealed database.
- R-BP4V9: `SessionInfo`'s `invocation` (the launch's display command) and `agent_kind` (its integration kind) are
  derived from the stored launch; no column of their own stores them.
- R-1WTF6: Schema 46 stores the ID of a dropped Claude conversation or a replaced agent's conversation, or unconfirmed
  Podman container IDs, in the same statement as the session notification's text, so they always match it. Existing rows
  get SQL `NULL`, without backfill from their text.

**Session launches**

- R-6F34G: Schema 48 stores the ID of the session's current agent, none for its first. A launch is that agent's only if
  its host's tag carries the same ID or both have none (R-30NDZ). An in-place Replace assigns a new random ID. Its undo
  restores the previous one.
- R-ZDDVD: Schema 49 keeps the last known event and rest state of up to 16 conversations in the pinned Grok Build
  process (initialization, eviction and lost reports in detail). Opening a generation clears the record. An abort leaves
  it cleared.
- R-HSF8C: For a `host` or `agent_host` row the address is that host's socket name, and an empty address means "launch
  not confirmed" for every kind, except on a row schema 42 rewrote from `tmux`, where it means no recorded terminal
  (R-4XKDA).
- R-D2PVJ: A relaunch writes the new launch's kind as it opens the generation and saves the previous kind. An in-place
  Replace can change the kind. An abort restores the kind and address, except that the address stays empty when the
  relaunch kept a later launch's host (R-N0C8H).
- R-ZRWZT: Schema 43 stores a direct agent's confirmed model and effort choice IDs separately from its launch. Writes
  check the generation and report order. Plain Restart keeps the pair. Restart with, an in-place Replace and moving a
  row to a later running launch (R-HQJ57, R-BQ832, R-WQRM7) clear it, and only a definitive abort restores it. Existing
  rows get SQL `NULL`, distinct from a pair with both choices absent. For Codex (Farhelm), a mid-session pick needs both
  an accepted turn start carrying it and confirmation by a root settings update or metadata-only read. Use the
  confirming report or reply's position even if the update came first.
- R-N0C8H: Schema 44 records in `sessions.failed_before_host` that a launch failed and left no host. It is set only when
  a refused create is retained, cleared when Restart or an in-place Replace opens a generation or the row moves to a
  later launch (R-PJ6RK, R-HQJ57, R-BQ832, R-WQRM7), and restored only by a definitive abort. Existing rows get 0, which
  proves nothing.

**Conversation pins**

- R-9KS5Z: The shared `ReportPin` lives in the nullable JSON column `codex_report_pin`, apart from the locator; its
  historical name and shape serve every pinned kind.
- R-DAA2M: Schema 31 adds the pin column with NULL for existing rows and no backfill.
- R-ARM0G: Under the capture claim, admission reads the pin and `SessionStore::admit_pinned_conversation` writes pin,
  conversation and caller-supplied ownership version (1 for Codex and Grok, 0 for the other pinned kinds including
  Claude transcript locators) in one CAS fencing generation, complete prior binding, exact prior pin and prior version.
- R-7YANS: Relaunch clears the Muse pin and an aborted relaunch does not restore it; no Muse-specific store column or
  pin migration exists.

**Create fingerprints and what a reservation keeps**

- R-MD34X: An ordinary create fingerprints as `("session_launch_v1", null, cwd, title, launch)`, with the resolved
  launch whole; named starts, prompts and fresh checkouts have encodings of their own (detail).
- R-W1XCE: Every existing request fingerprint encoding stays frozen, including the legacy tombstone digest decoders and
  matchers.
- R-J3J0B: A key matches by plain string equality of the stored and retried fingerprints, so a retry whose shape changed
  across an upgrade is refused as key reuse and never runs a second launch (exceptions: R-QYFNR, R-K205G).
- R-C5NQ2: A fresh-checkout fingerprint includes the original client identity and the resolved configuration, and
  reconciliation looks up a retained original request before consulting mutable settings.
- R-G2DD6: A fresh-checkout reservation stores the serialized create mode, so recovery can relaunch the accepted request
  after a lost reply. For old Grok, recover an existing result but refuse any new start.
- R-ZQ2KZ: The pending create row records hook-setup consent, so a keyed retry finishes the accepted create with the
  same choice.
- R-3DX2F: The fresh-checkout snapshot is `github_checkout_v4`, carrying the resolved launch; a `github_checkout_v3` row
  does not decode and is refused explicitly.
- R-TWG51: A stored create mode that fails to decode is refused explicitly, never treated as an unknown key (which would
  allocate a second checkout).
- R-QT869: The identity-only refusal uses a versioned fresh-checkout fingerprint variant and the ordinary create-field
  cap; existing fingerprints are unchanged.
- R-3374B: A create without a one-time prompt fingerprints byte for byte as it did before prompts existed.
- R-NCDCD: Prompt-bearing ordinary and named creates bind the prompt separately from the launch; fresh-checkout recovery
  keeps its accepted prompt in its versioned reservation snapshot.
- R-KF45V: An agent's prompt-bearing create reserves `agent_prompt_request_v1` (request digest plus prompt hash):
  completed replay compares request digests, and pending recovery also compares prompt hashes.

**Retention and Delete**

- R-AGESK: A refusal with no surviving session keeps its fingerprint and `error_detail` as written for at most 24 hours
  from its `created_at`.
- R-YHZGJ: Expired refusals are pruned before each keyed create or reconciliation lookup and on writable open, with no
  timer; an expired row never answers a retry.
- R-09180: A retained error session is not a refusal and is never pruned for age.
- R-XAD6J: New refusals keep their fingerprint and error detail as written, legacy tombstone fingerprints stay readable,
  and Delete removes the reservation.
- R-7YWEQ: Legacy tombstone identity digests stay decodable for both fresh-checkout encodings, without extending their
  retention.
- R-GYT7W: Delete removes every reservation of the session, `Pending` ones included, in the session row's transaction,
  settling none and writing no digest; a retry after Delete gets a fresh session identity.
- R-W5AQ1: Delete removes a session's reservation whatever its fingerprint encoding, so a retry after Delete is a fresh
  request (open-time cleanup: R-3D9K1).
- R-4KTPD: Delete removes prompt reservations too and writes no prompt tombstone; legacy tombstones stay readable.
- R-3D9K1: Writable open removes legacy `Created` reservations whose sessions are gone and converts live permanent
  reservations to session lifetime, with no schema change.
- R-E4DAG: Accepted: that open-time cleanup is one-way; a downgrade cannot restore the deleted-session answers it
  removed.

**The create-refusal proof**

- R-FVQNC: A keyed create's `Error` reply sets `create_unaccepted` only for an ordinary create whose reservation matches
  the full request and key lifetime, has settled `Failed`, has no surviving session and is inside the 24-hour window.
- R-TCFSK: `create_unaccepted` is reply metadata only: the stored refusal and its replay do not change, and missing
  proof, including a failed proof lookup, stays inconclusive.
- R-DS43B: Rollback settles a reservation `Failed` only after confirming the session's terminal is gone, and never for a
  session kept as a launching record; a failed session that is kept gives no refusal proof (R-FVQNC). A refused retry
  removes the earlier attempt's session only while it has none of the signs of a launch listed in the detail.
- R-C927G: Accepted gap: the refusal proof (R-FVQNC) does not mean nothing of the failed launch survived: a process that
  left its scope, or that Farhelm cannot identify on an unscoped launch, can run on beside the fresh attempt.

**Reconciliation**

- R-90Q75: Reconciling an unknown key only looks it up: it allocates no session and records no refusal (admission still
  expires old refusals).
- R-7PX5P: To refuse an unknown request, the supervisor settles an identity-bound 24-hour refusal under intent and
  directory admission and reads the stored row back, so a concurrent winner stays authoritative.
- R-C9BZJ: A known pending attempt reconciles from its recorded recovery state, so reconciliation is not generally
  read-only.
- R-BCP5M: A storage or authority failure, an identity mismatch or an unverified installation never establishes a
  definite refusal.

**Reservations across upgrades**

- R-ZR9C0: Create reservations written before profile removal are kept as they are, with no compatibility added for
  them.
- R-FBGS0: Reservations in an old encoding follow the ordinary retention rules; a live claim is never removed because
  its encoding is old.
- R-E1GAQ: A key stored before launch kinds is refused as key reuse on a retry across the upgrade, never replayed or run
  twice; a pending claim from before it stays pending, not launched, until its session is deleted (one whose session an
  earlier release ran in tmux was settled by the schema 42 upgrade instead).
- R-78B0E: Supervisor schema 39 records YOLO as the permission of each stored agent launch that omitted one, while the
  saved start and resume argv keep their original words.
- R-QYFNR: An ordinary create retry still matches a reservation made before that classification, by reversing only the
  YOLO stamp and then comparing the complete fingerprint.
- R-K205G: A pending keyed agent request compares the old and new launch representations symmetrically, so its source
  and destination supervisors may upgrade in either order.
- R-DC0AK: Create admission leaves the YOLO classification's two extra JSON bytes out of its size check, so a saved
  launch at the old size limit can still be copied.

## Rules

### R-PWQWX: Where supervisor state lives

The state is kept with rusqlite. The path is the default state directory's; the session metadata is what the supervisor
is the authority for (title, stop annotations, captured conversation identity and the rest).

enforced_by: review

### R-9071Z: Detecting a reboot

Beyond R-RATX7 (after a boot, sessions last known running show as Interrupted): Linux reads
/proc/sys/kernel/random/boot_id; macOS reads `kern.bootsessionuuid`, a per-boot UUID. The database upgrade to schema 42
also records a live row an earlier release ran in tmux as interrupted.

Why: `kern.boottime` is rewritten by the kernel on clock steps, and a boot id must never change mid-boot.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_respects_read_only_boot_classification,
test:crates/farhelm/tests/e2e/boot_id_durable_outcome.rs::a_reboot_interrupts_live_sessions_and_preserves_ended_ones,
test:crates/farhelm-supervisor/src/store.rs::record_boot_interrupts_live_sessions_and_spares_ended_ones, review

### R-0DVA3: What WAL with NORMAL sync loses

WAL with `synchronous=NORMAL` preserves database consistency and committed state across process crashes. An OS crash or
power loss can lose the last commits. R-EA7E2 and R-W5NN8 require stronger writes.

enforced_by: review

### R-EA7E2: The host identity's durable first write

Host-identity creation temporarily uses `synchronous=FULL` and commits before the identity can be reported to a helm,
then returns the connection to its previous sync setting before the identity is returned. If WAL conversion left a
rollback journal, this critical write uses EXTRA instead, which also synchronizes journal removal. The identity is
stored in the supervisor database.

Why: losing that source identity after a helm recorded it would leave an installation refusing to start.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::host_identity_mint_is_full_sync_and_restores_normal,
test:crates/farhelm-supervisor/src/store.rs::host_identity_failed_mint_restores_normal_without_publishing,
test:crates/farhelm-supervisor/src/store.rs::host_identity_refuses_mint_when_full_sync_is_unavailable,
test:crates/farhelm-supervisor/src/store.rs::host_identity_is_minted_once_and_stable_across_reopen,
test:crates/farhelm-common/src/db.rs::full_sync_uses_extra_for_rollback_and_restores_previous_mode

### R-W5NN8: A new root withdraws the old Restart target

Codex and Claude (Farhelm) can name a fresh root before saving anything Restart could load. Until confirmation, keep the
ID in the agent host's checkpoint. In `supervisor.db` the agent host's session has NULL for both `captured_conversation`
and `conversation_source` and zero for `capture_ownership_version`.

After the host accepts the opening checkpoint, commit that withdrawal before publishing the new conversation. Match the
session and its current launch generation. A failed write or a missed match cannot authorize publication. An adopter of
an unconfirmed checkpoint must make the same withdrawal, since the previous supervisor could have stopped between the
checkpoint and the database commit. Use R-EA7E2's temporary sync policy so a reboot cannot bring back the conversation
the user cleared (R-7E0PW).

Once the host has checkpointed confirmation, ordinary capture applies (R-K32D7). Losing that write can cost the new
Restart offer (R-0DVA3). It cannot restore the old one.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconfirmed_root_withdraws_only_its_own_generations_capture,
review

### R-7E0PW: macOS stops at the drive cache

SQLite does not request `F_FULLFSYNC`, so on macOS the FULL and EXTRA writes of R-EA7E2 and R-W5NN8 are durable only up
to the drive's cache.

Why: the maintainer judged the additional protection marginal and expects most Macs running Farhelm to have batteries.

enforced_by: review

### R-ST22X: Migrations are atomic

enforced_by: test:crates/farhelm-supervisor/src/store.rs::a_failed_migration_leaves_the_database_at_its_old_version

### R-RW091: WAL files and copies

The `-wal` journal and the `-shm` index live beside each database (the supervisor's and the helm's, which share this
plumbing). That older builds' SQLite can still open a WAL database is what keeps a downgrade possible.

enforced_by: review

### R-BPV4V: Schema steps are one-way

This is the store's half of R-K25S1 (supervisor database upgrades are one-way). A build refuses a schema version it does
not know.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::open_refuses_an_unrecognized_schema_version,
test:crates/farhelm-supervisor/src/store.rs::opening_a_newer_database_without_the_right_to_migrate_says_it_is_newer

### R-2BAZZ: The seal is a schema step

`supervisor_meta.sealed` is an integer, 0 or 1, default 0: the environment seal. It is a schema step rather than a file
beside the database.

Why: a build from before the seal would accept creates on a sealed supervisor.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::the_seal_counts_every_other_row_and_is_written_only_when_none_remain,
review

### R-BP4V9: Derived `SessionInfo` fields

The `invocation`, `agent_kind`, `resume_template` and `launch` columns are gone; `SessionInfo` keeps `invocation` and
`agent_kind` as derived conveniences for its readers.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::reload_reports_the_stored_agent_kind, review

### R-1WTF6: Schema 46: copyable notification IDs

Schema 46 adds the nullable TEXT columns `dropped_conversation_id` and `podman_container_ids` (a JSON list) to
`session_notifications`. The first also holds the conversation ID of an agent replaced in place. A warning updated for
different containers (R-XWYAY) replaces text and IDs together.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_46_keeps_older_notifications_text_only,
test:crates/farhelm-supervisor/src/store.rs::replacement_undo_recovers_the_whole_notification_history,
test:crates/farhelm-supervisor/src/store.rs::notification_ids_follow_the_warning_across_refresh_and_reopen

### R-6F34G: The current agent across launches

Schema 48 stores the ID of the session's current agent in `sessions.agent_instance` (nullable TEXT). NULL means the
session's first agent. Create stores NULL, and existing rows get NULL since no earlier release could change a session's
agent. Restart, its undo and moving the row to a later launch keep the value. An in-place Replace stores a new random ID
in the transaction that opens its launch. Its undo restores the previous ID.

A launch is the current agent's only if its host's tag (R-30NDZ) carries the same ID, or none where the session has
none. The launch at which an agent began can't stand in for the ID. Once an older database and its launch files are
restored, two agents can begin at the same generation.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_48_keeps_a_restarted_session_on_its_first_agent,
test:crates/farhelm-supervisor/src/store.rs::replacement_and_undo_account_for_every_session_column,
test:crates/farhelm-supervisor/src/store.rs::only_the_latest_replacement_can_restore_an_agent,
test:crates/farhelm-supervisor/src/store.rs::the_agent_id_survives_restart_undo_and_adoption, review

### R-ZDDVD: Grok conversations at rest

Schema 49 adds `sessions.grok_at_rest`, a nullable TEXT column holding JSON (R-J5WYD uses it). It has at most 16
conversation IDs, each with the time of its newest event and whether that left it at rest or busy. The entry with the
oldest event goes first. Beside them it stores the time up to which it may have missed or dropped something. An event no
newer than that never puts an unlisted conversation at rest. An event without a time makes its own conversation busy as
of its arrival. SQL `NULL`, the default on upgrade, means that none is known to be at rest and no prompt may select. The
pinned process's `SessionStart` starts the record. It commits in the same statement as the pin and the selection, and a
report that changes neither writes it alone. Both check the generation.

Why: the record has to survive a supervisor restart. Otherwise the first prompt after `/resume` would not count. It
keeps busy conversations too, because reports can arrive out of order, and a late `Stop` must not hide the prompt after
it.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_49_keeps_grok_conversations_at_rest_for_one_launch,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::a_dropped_conversation_needs_a_newer_stop,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_a_new_pin_never_keeps_the_old_processes_rest

### R-HSF8C: An empty address means not confirmed

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::confirming_a_launch_fills_in_the_terminal_address_and_moves_the_outcome,
test:crates/farhelm-supervisor/src/store.rs::a_host_terminal_kind_round_trips_and_survives_an_aborted_relaunch

### R-D2PVJ: A relaunch and its abort carry the kind

A Restart writes `host` when it opens the generation for a terminal host, and a directly integrated agent's Restart
writes `agent_host`. An in-place Replace can switch between the two. The previous kind is saved with the rest of the
relaunch's prior state, so a restored address is read the way it was written.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::a_relaunch_into_another_kind_writes_it_and_an_abort_restores_the_old_one,
test:crates/farhelm-supervisor/src/store.rs::replacement_and_undo_account_for_every_session_column,
test:crates/farhelm-supervisor/src/store.rs::a_host_terminal_kind_round_trips_and_survives_an_aborted_relaunch

### R-ZRWZT: A direct agent's choices belong to the session

Schema 43 adds `sessions.direct_config_overrides`, a nullable TEXT column holding the choice IDs (`model`, `effort`) and
a report position (`accepted_at`) as JSON. SQL `NULL`, the default on upgrade, means to use the launch settings. A pair
with both IDs null leaves both settings to the agent. Keeping the pair separate leaves `session_launch` unchanged
outside Restart with and an in-place Replace (R-E8RX5). Replace, Replace with, Clone, `--inherit-agent` and launcher
defaults never inherit a mid-session switch.

Recording a pair checks both session ID and generation in the write. Within that transaction, replace an existing pair
only for a strictly later report, even if the IDs are unchanged. Use the host's combined output offset when the runtime
finishes reading the report that established the pair. A runtime that caught up across a gap may have missed that
report.

For Codex (Farhelm), a mid-session pick needs acceptance of the start carrying it and confirmation by a root settings
update or the metadata-only `thread/read` for that switch (R-H7VBZ, R-A6JEC). Use the confirming reply's position or
that of the update, even if it preceded acceptance. Never backfill an older session from stored thread metadata. A
pending pick, an unconfirmed start, a rejected choice and a reroute for one turn all leave the stored pair alone.

In the transaction that opens the generation, `claim_relaunch` keeps and returns the pair for plain Restart, resetting
its position to zero for the fresh host. Restart with and an in-place Replace clear the column even if the launch
compares equal. Only on definitive failure does `abort_relaunch_generation` restore the previous host's JSON from
`PriorRun`, including its position (R-C0AHZ).

Moving a row to a later running launch clears the pair to SQL `NULL`. That launch's host may run with a pair the row
never saw, and a carried pair reports position zero, which could not replace a stored one.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_43_keeps_direct_choices_until_restart_with,
test:crates/farhelm-supervisor/src/store.rs::replacement_and_undo_account_for_every_session_column,
test:crates/farhelm-supervisor/src/store.rs::a_row_moves_to_a_later_launch_only_from_the_one_that_was_read,
test:crates/farhelm-supervisor/src/store.rs::direct_choices_follow_reply_order_within_one_host

### R-N0C8H: A launch known to have left no host

Schema 44 adds `sessions.failed_before_host`, an integer that is 0 or 1 and defaults to 0. A 1 says that the row's
launch failed and that no host of it is left: it never started one, or the supervisor confirmed that the one it started
has ended. It does not say that every process the agent started is gone; Delete still sweeps for those. A 0 says only
that this is not known, so a reader needs other proof before it treats the launch's agent as ended. The upgrade leaves
every existing row at 0, including an Error with no address, because a launch whose host still runs can be recorded in
that shape too.

Only `settle_create_refusal_retaining_session` writes a 1, in the transaction that records the Error, so its caller must
know that no host is left. `claim_relaunch` saves the value in `PriorRun` and writes 0 in the transaction that opens the
generation, since the value describes one launch. Only on definitive failure does `abort_relaunch_generation` restore
it, together with the outcome and the address (R-C0AHZ), so a Restart or an in-place Replace that fails without leaving
a host keeps a retained refusal's 1. Moving a row to a later launch at reload (R-PJ6RK, R-HQJ57), when a refused Restart
reconnects it (R-BQ832), or when the launch folder can be read again (R-WQRM7) writes 0 too and saves nothing. When a
failed relaunch kept a host from a launch later than the row's, undo leaves the row launching with no address and a 0 so
startup still looks for that launch (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX).

Every kind of session records it. Only a directly integrated agent's evidence reads it (R-CF6Z6, R-1PMHJ).

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_44_does_not_guess_that_an_older_error_left_no_host,
test:crates/farhelm-supervisor/src/store.rs::replacement_undo_restores_only_the_retained_launchs_finality,
test:crates/farhelm-supervisor/src/store.rs::undo_with_a_later_host_clears_both_finality_marks,
test:crates/farhelm-supervisor/src/store.rs::a_retained_refusals_no_host_mark_follows_its_launch,
test:crates/farhelm-supervisor/src/store.rs::a_row_moves_to_a_later_launch_only_from_the_one_that_was_read

### R-9KS5Z: Where the pin is stored

The column on the session row holds the launch authority separately from the conversation locator. The historical SQL
name and JSON shape are kept for the shared `ReportPin` used by Claude, Codex, Muse, Grok, Antigravity and custom
agents.

Opening a launch clears the column and an undo doesn't restore it. It only ever holds the current launch's pin, and a
launch has one agent kind. No migration or vendor tag is needed.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::report_pin_cas_reload_and_relaunch_share_the_launch_contract,
test:crates/farhelm-supervisor/src/store.rs::replacement_and_undo_account_for_every_session_column, review

### R-DAA2M: The pin column's migration

enforced_by: test:crates/farhelm-supervisor/src/store.rs::codex_pin_migration_preserves_old_capture_without_backfill

### R-ARM0G: One compare-and-swap for pin and conversation

Admission reads the pin under the capture claim and writes it in the same CAS as the conversation, fencing the complete
prior binding and the exact previous pin. The writer takes the replacement ownership version explicitly: Codex and Grok
pass 1, plain-ID positional integrations pass 0. The previous version remains an independent CAS precondition. No
in-memory pin mirror is needed.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::report_pin_replacement_version_is_independent_of_the_prior_cas_version,
test:crates/farhelm-supervisor/src/store.rs::report_pin_cas_reload_and_relaunch_share_the_launch_contract

### R-7YANS: Relaunch clears the Muse pin

Beyond R-9V221.

enforced_by: review

### R-MD34X: The ordinary create fingerprint

Named starts add their own `named_session_launch_v1` form, and a create without a selector keeps these bytes. Prompts
bind as R-NCDCD and R-KF45V say, and fresh checkouts use the encoding of R-3DX2F. The null is the position of a spawn's
parent, which creates no longer carry; `named_session_launch_v1` has the same null. It stays because the encodings are
frozen (R-W1XCE), so a reservation made without a parent still matches. One made with a parent does not (R-J3J0B).

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::the_persisted_fingerprint_encoding_is_pinned

### R-W1XCE: Frozen fingerprint encodings

Beyond R-XAD6J (legacy tombstone fingerprints stay readable): the encodings themselves, and the decoders and matchers of
the legacy tombstone digests, do not change.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::the_persisted_fingerprint_encoding_is_pinned,
test:crates/farhelm-supervisor/src/service/core.rs::legacy_deleted_key_reconciliation_still_checks_identity

### R-J3J0B: Plain equality, and key reuse across an upgrade

A retry that crosses an upgrade with an old key whose shape changed is refused as key reuse (`Conflict`).

Accepted gap: this includes a keyed `farhelm spawn --parent` first run before Farhelm stopped recording parents, even
when the retry repeats the same command. The stored fingerprint, or the request digest in it, was made with the parent,
and the retry's is made with null.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::a_pre_launch_kinds_reservation_refuses_its_retry,
test:crates/farhelm/tests/e2e/create_idempotency.rs::a_key_reused_for_a_different_request_is_refused

### R-C5NQ2: What a fresh-checkout fingerprint binds

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/fingerprints.rs::fresh_fingerprint_binds_and_recovers_the_resolved_launch,
test:crates/farhelm-helm/src/sessions_tests.rs::fresh_rest_reconciliation_precedes_mutable_resolution_and_binds_installation

### R-G2DD6: Fresh-checkout recovery

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::old_grok_checkout_retries_keep_the_original_allocation,
test:crates/farhelm/tests/e2e/github_checkouts.rs::a_completed_old_grok_checkout_replays_without_another_launch,
test:crates/farhelm-supervisor/src/service/core/tests/fingerprints.rs::fresh_fingerprint_binds_and_recovers_the_resolved_launch

### R-ZQ2KZ: Consent survives a keyed retry

The consent is the create request's opt-in to writing the agent's persistent hook files (the Grok and Antigravity hook
setup).

enforced_by: review

### R-3DX2F: The fresh-checkout snapshot version

A `github_checkout_v3` row is refused as R-TWG51 says.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/fingerprints.rs::fresh_fingerprint_rejects_other_versions

### R-TWG51: An undecodable create mode is refused

The refusal says "this intent key has no compatible managed-checkout recovery snapshot".

Why: treating it as an unknown key would allocate a second checkout.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/fingerprints.rs::fresh_fingerprint_rejects_other_versions, review

### R-QT869: The identity-only refusal's encoding

The cap is the ordinary serialized create-field cap.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::fresh_refusal_rejects_invalid_outcomes_and_oversized_identity,
review

### R-3374B: Prompt-free encodings are unchanged

The optional one-time create prompt came with protocol 52.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::the_persisted_fingerprint_encoding_is_pinned

### R-NCDCD: How a prompt is bound

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::initial_prompt_retry_keeps_request_identity_and_refuses_changed_pending_text,
review

### R-KF45V: Agent prompt reservations

Beyond R-452P4 (a completed keyed create replays when its template's prompt changed; an interrupted ordinary agent
create refuses a changed prompt): an agent's frozen request digest includes explicit prompt edits through template-field
serialization, and the `agent_prompt_request_v1` reservation holds that digest plus the resolved prompt's hash.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::initial_prompt_retry_keeps_request_identity_and_refuses_changed_pending_text,
test:crates/farhelm-supervisor/src/service/core.rs::an_agent_create_is_matched_by_its_request_fingerprint_not_its_launch

### R-AGESK: The 24-hour refusal window

Beyond R-J2SY6 (a refusal with no surviving session is kept 24 hours): the window is measured from the reservation's
existing `created_at`, and the fingerprint and `error_detail` are kept as written for that retry protection.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::refusal_retention_uses_the_claim_age_and_requires_session_absence

### R-YHZGJ: Pruning expired refusals

An idle store can therefore keep expired rows until its next writable open or keyed request, but an expired row cannot
answer a retry.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::ordinary_and_spawn_refusals_replay_until_their_window_expires,
test:crates/farhelm-supervisor/src/store.rs::opening_the_store_adopts_session_lifetime_without_changing_the_schema,
review

### R-09180: Error sessions are not refusals

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::refusal_retention_uses_the_claim_age_and_requires_session_absence

### R-XAD6J: Tombstones, refusals and Delete

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::legacy_deleted_key_reconciliation_still_checks_identity,
test:crates/farhelm-supervisor/src/service/core.rs::ordinary_create_refusal_proof_requires_the_matching_failed_reservation,
test:crates/farhelm-supervisor/src/store.rs::deleting_a_session_prunes_its_reservations_in_every_scope

### R-7YWEQ: Legacy identity digests

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::tombstones_keep_the_identity_of_either_fresh_checkout_encoding, review

### R-GYT7W: Delete frees every key of its session

Beyond R-Z4PSC (Delete removes the session's retry record, including an unfinished create's): the removal happens in the
same transaction as the session row's, covers `Pending` claims, and neither settles them `Created` nor writes a digest.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::deleting_a_session_prunes_its_reservations_in_every_scope,
test:crates/farhelm-supervisor/src/store.rs::a_failed_delete_leaves_both_the_session_and_its_reservation

### R-W5AQ1: Old encodings do not survive their session

enforced_by: test:crates/farhelm-supervisor/src/store.rs::deleting_a_session_prunes_its_reservations_in_every_scope

### R-4KTPD: Delete and prompt reservations

enforced_by: test:crates/farhelm-supervisor/src/store.rs::deleting_a_session_prunes_its_reservations_in_every_scope,
review

### R-3D9K1: Writable open adopts session lifetime

No schema change is needed: older supervisors already understand session-lifetime rows.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::opening_the_store_adopts_session_lifetime_without_changing_the_schema

### R-E4DAG: The cleanup is one-way

enforced_by: review

### R-FVQNC: When `create_unaccepted` is set

`create_unaccepted` is a field of the existing `Error` reply (protocol 53). Managed-checkout and agent-request recovery
encodings never produce it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::ordinary_create_refusal_proof_requires_the_matching_failed_reservation

### R-TCFSK: The proof is metadata

Missing proof is inconclusive: it does not say the create was definitely unaccepted.

enforced_by: test:crates/farhelm-proto/src/lib.rs::create_refusal_proof_defaults_false_and_round_trips_true, review

### R-DS43B: Only a confirmed-gone terminal settles `Failed`

This applies to the ordinary rollback paths. A launching record stays pending. A kept failed session settles `Failed`,
but does not qualify for the refusal proof while it exists.

For a refused retry, the signs of a launch are a recorded address, a conversation report, a later generation, an outcome
other than launching, interrupted or error, or a launch record of a later launch, readable or not. Launch records that
can't all be listed count as such a sign. With any of them the session and its pending reservation stay, and the reply
says that the refusal was not recorded. Activity times are not among the signs. Known gap: a session that ran can show
none of them, for example when a reboot interrupted it before its launch was confirmed, and is then removed.

Why: a reboot also marks a create that never started as interrupted. The row alone cannot distinguish the two. Removing
an untouched entry lets Farhelm record the refusal and settle the retry reservation instead of leaving it pending.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::a_refused_retry_rollback_spares_a_session_that_shows_a_launch,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_retry_keeps_a_session_with_a_later_or_unlisted_launch,
test:crates/farhelm-supervisor/src/store.rs::a_refused_retry_rollback_spares_a_restarted_session,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_create_whose_host_cannot_be_ended_stays_an_unconfirmed_launch,
review

### R-C927G: The refusal proof and surviving descendants

When a failed create's rollback cannot confirm its process cleanup, the session is kept as a failed one, and R-FVQNC
gives no proof while it exists. Confirmed follows R-TMNM3, so it does not cover a process outside the scope that
scope-only cleanup trusts (R-YQ043), or one Farhelm has no way to identify on a launch without a scope (R-M2CHK). A
create interrupted by a supervisor crash and refused on its retry is settled without a sweep, once no evidence of a
launch is found (R-3MGAF, R-XJFA6).

enforced_by: review

### R-90Q75: Reconciliation defaults to lookup

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::fresh_reconciliation_preserves_unknown_and_failed_reservations,
test:crates/farhelm-proto/src/lib.rs::fresh_reconciliation_defaults_to_lookup_without_refusal

### R-7PX5P: Settling a refusal for an unknown request

Beyond R-RAZTM (reconciliation returns the accepted result or a refusal that blocks the key for 24 hours): the helm asks
the supervisor to settle the refusal, bound to the request's identity, with the same 24-hour window, and the supervisor
reads back the stored row before returning proof.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::fresh_refusal_is_durable_without_allocating,
test:crates/farhelm-supervisor/src/service/core.rs::fresh_refusal_serializes_with_competing_create_in_both_orders,
test:crates/farhelm-supervisor/src/service/core.rs::fresh_refusal_requires_the_actual_stored_outcome

### R-C9BZJ: Known pending attempts

enforced_by: review

### R-BCP5M: What cannot prove a refusal

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::fresh_refusal_requires_the_actual_stored_outcome,
test:crates/farhelm-supervisor/src/service/core.rs::fresh_refusal_rejects_invalid_outcomes_and_oversized_identity,
review

### R-ZR9C0: Reservations from before profile removal

Profile removal (protocol 38, supervisor schema 25, helm schema 36) changed what a create request can be, and the
reservations already on disk were written for the old shapes.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::a_pre_launch_kinds_reservation_refuses_its_retry,
review

### R-FBGS0: Old encodings follow ordinary retention

Why: removing a live claim merely because its encoding is old would let one intended create start two sessions, which
the product forbids.

enforced_by: review

### R-E1GAQ: Keys from before launch kinds

Launch kinds came with protocol 39 and supervisor schema 26. Every such key is refused, raw ones included. A pending
claim whose session an earlier release recorded as running in tmux does not stay pending: the schema 42 upgrade settles
it, as created when its row shows the launch happened and as failed otherwise.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::a_pre_launch_kinds_reservation_refuses_its_retry

### R-78B0E: The stored YOLO classification

The schema 39 step classifies the launches already stored when it runs. The classification is stored metadata; the saved
start and resume argv are not rewritten.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::schema_38_classifies_old_agent_permissions_without_changing_argv

### R-QYFNR: Matching a reservation from before the classification

Only the YOLO-classification metadata change is reversed; every other field keeps its equality check.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::saved_launch_identity_survives_the_permission_migration

### R-K205G: Agent requests across the classification

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::saved_launch_identity_survives_the_permission_migration

### R-DC0AK: The size check across the classification

Copied means Clone or Replace: a saved launch that was exactly at the previous size limit stays copyable.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::saved_launch_identity_survives_the_permission_migration
