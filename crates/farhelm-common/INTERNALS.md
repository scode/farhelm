# farhelm-common: internals

Rules for changing what the shared crate holds, and for its SQLite plumbing (`src/db.rs`), whose connection and journal
settings both databases use: the supervisor's and the helm's.

## Summary

**What the crate holds**

- R-27A42: Helper modules the helm needs move here whole; out of supervisor runtime code only the needed item moves;
  nothing supervisor-only comes here on its own, except a new private-file tier.

**Connections and the journal**

- R-N3DE3: An owning open tries WAL before schema work; a failure warns and continues, and the next one retries.
- R-4J8YK: Read-write connections set `synchronous=NORMAL` only after reading back WAL, else keep FULL.
- R-A0A44: Shared read-write opens cap the WAL journal at 6 MiB; owning opens run planner maintenance and log sizes;
  orderly stop tries a truncating checkpoint.

## Rules

### R-27A42: What moves here

What moves depends on where the code sat in the supervisor. A self-contained helper module (the SQLite plumbing, the
private-file tiers, the credential and token files) moves whole rather than being split along what the helm calls, so a
module here can hold parts only the supervisor uses: the credential and token readers and injectors serve the
supervisor's spawn path, and most of the private-file tiers serve its launch files. Where the helm needs only a name, a
constant or a dial out of supervisor runtime code, only that item moves and the runtime stays behind: the
state-directory functions from the supervisor's crate root, the socket's name and `connect` from its service, and the
terminal hosts' directory name and stop-command bound from its hosts module.

The supervisor re-exports each moved module, or each moved item, at its old path, so its own code, the `farhelm` binary
and the end-to-end tests keep one spelling and a move here changes no call site outside the helm.

The helm must not start using the supervisor-only parts of a moved module for its own purposes (reading a host's
credentials back, say) without a decision that they are shared. New code that only the supervisor uses is never added
here on its own. A new private-file tier is the exception because every tier shares that module's one staged-write path.
Wire vocabulary, meaning anything the two programs exchange or name in their messages, belongs in the proto crate
instead, and a helper the helm's tests need only to drive a real supervisor stays in the supervisor: those tests reach
it through the helm's dev-dependency.

Why: the crate exists to break one link (R-8F135). Without a boundary it would turn into a second copy of the
supervisor's internals that both sides grow into.

enforced_by: review

### R-N3DE3: Converting to WAL

The conversion is attempted before schema work, only by an open holding the state-directory claim.

enforced_by: test:crates/farhelm-common/src/db.rs::owning_open_uses_wal_normal_and_preserves_existing_rows,
test:crates/farhelm-common/src/db.rs::busy_wal_conversion_warns_and_keeps_rollback_full,
test:crates/farhelm-common/src/db.rs::unchanged_journal_mode_warns_and_keeps_full,
test:crates/farhelm-supervisor/src/store.rs::open_selects_durability_without_converting_for_a_non_owner

### R-4J8YK: Sync follows the actual journal mode

enforced_by: test:crates/farhelm-common/src/db.rs::owning_open_uses_wal_normal_and_preserves_existing_rows,
test:crates/farhelm-common/src/db.rs::non_owning_open_keeps_rollback_full,
test:crates/farhelm-common/src/db.rs::unchanged_journal_mode_warns_and_keeps_full

### R-A0A44: Journal size, maintenance and the stop checkpoint

SQLite applies the 6 MiB journal size limit when it rewinds the WAL. Owning opens run `PRAGMA optimize` after schema
setup and log page, free-page and WAL sizes. On orderly stop the supervisor attempts a truncating WAL checkpoint after
its writers drain, with a 250 ms wait for SQLite locks. The numbers bound disk use and stop time.

enforced_by: test:crates/farhelm-common/src/db.rs::shared_read_write_opens_set_the_journal_limit,
test:crates/farhelm-common/src/db.rs::owning_maintenance_analyzes_an_unseen_table_and_logs_sizes,
test:crates/farhelm-common/src/db.rs::stop_checkpoint_tolerates_a_reader_and_truncates_after_it_leaves
