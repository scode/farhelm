# Supervisor store: internals

Rules for changing the supervisor's database code: the migration steps that still run when an old database is opened,
how a session row records its agent terminal, and what a pending create row keeps. The schema, its migrations and the
rows are in `crates/farhelm-supervisor/src/store.rs`. The connection and journal settings are the SQLite plumbing in
`crates/farhelm-common/src/db.rs`, which serves the helm's store too; their rules are in
`crates/farhelm-common/INTERNALS.md`.

## Summary

**Migration steps that still run**

- R-4XKDA: The schema 42 step rewrites every `tmux` session row to `host` with an empty address (a live one becomes
  interrupted), first settling the pending creates of those rows, and narrows the kind's `CHECK`, in one transaction;
  notifications stay.
- R-401EN: The schema 34 step refuses the upgrade, naming the row, when a stored tmux name is not `fh-<session id>`; of
  the reservations it checks only pending ones.
- R-E86XX: The schema 34 step rebuilds `sessions` (renamed aside, copied by column name, its notification trigger
  dropped and recreated) in one transaction with the version bump.
- R-AC917: `terminal_kind` has no default, so a writer that leaves out the kind fails at its insert.
- R-W4NAV: The schema 26 step converts each session row in one transaction: a row with a stored structured selection
  becomes an agent launch whose stored start and resume commands gain `{farhelm_args}` at the end; every other row, and
  a structured row that would not make a valid agent launch, becomes legacy.
- R-0FPGP: The schema 26 step fails the upgrade on a row whose old launch columns do not decode, rather than guessing a
  launch.

**How a session row records its terminal**

- R-SCDD0: Each session row records its agent terminal's kind (`terminal_kind`: `host` or `agent_host`) and where it is
  (`terminal_address`: a terminal host's socket name or an agent host's).
- R-VMF9S: A `CHECK` holds `terminal_kind` to `host` or `agent_host`, so a restarted supervisor looks for the agent
  terminal or agent host in the right place.
- R-AK4Y0: One `terminal_address` column serves every kind and no row has a tmux name, so code reading a host row reads
  no tmux field.
- R-FBJMY: A session row's insert writes the terminal kind but never the confirmation; a create retry whose kind differs
  from the crashed attempt's replays instead of taking the row over.

## Rules

### R-4XKDA: Schema 42 retires the tmux kind

In one transaction:

- every pending create (`create_reservations`) of a `tmux` session is settled first, because the settlement reads the
  address the next step clears: `Created` when the row has a non-empty `terminal_address` or a conversation source,
  otherwise `Failed` with an error kind and detail, so no retry after the upgrade can take over an agent that was
  already launched or launch a second one (R-FBJMY);
- every `tmux` row becomes `host` with an empty `terminal_address`, which reads as "no recorded terminal", and one still
  live (launching, running or with a stop requested) becomes interrupted;
- `sessions` is rebuilt with `CHECK (terminal_kind IN ('host', 'agent_host'))` the way schema 41 rebuilt it.

`session_notifications` rows, the `old_terminal` and `old_terminal_ended` ones included, are left as they are and keep
showing their stored text. The earlier steps, 1 to 41, stay in the upgrade path unchanged.

Why: every update now starts from v0.39.0 or later, whose start ended the old private tmux server and converted what ran
in it, so the kind describes nothing an updated installation still runs; a host that skipped those releases through the
below-floor remedy keeps whatever its server still runs (R-KFY6N).

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::schema_42_settles_and_rewrites_the_tmux_rows_and_keeps_the_rest

### R-401EN: Schema 34 refuses a tmux name it would not derive

Beyond R-4AQ0Y (the upgrade refuses, naming the session or pending create, rather than guess): every stored tmux name
was `fh-` plus the session's id, as the tmux code derived it, and had been since sessions were first persisted; only a
hand edit makes one that is not. The step checks that before it drops the column. Pending reservations are the only ones
whose name was ever read again.

Why: deriving a name the row never had would have lost an old tmux session.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_34_refuses_a_stored_tmux_name_it_would_not_derive

### R-E86XX: Schema 34 rebuilds `sessions` in one transaction

`sessions` is rebuilt because SQLite's `DROP COLUMN` refuses a `UNIQUE` column. The notification trigger is dropped
before the copy and recreated on the new table.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::schema_34_drops_tmux_names_and_keeps_every_session_and_reservation,
test:crates/farhelm-supervisor/src/store.rs::migrated_and_fresh_schemas_agree, review

### R-AC917: No default terminal kind

Every writer names the kind, so a default would change nothing for a correct writer.

Why: a writer that forgot the kind fails at its insert instead of quietly writing a row of the wrong kind.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::a_row_written_without_a_terminal_kind_is_refused

### R-W4NAV: Schema 26 converts each row

Beyond R-XAK2B (pre-existing sessions not created from structured choices stay legacy): the conversion is
`SessionLaunch::from_pre_launch_kinds`.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_26_converts_structured_rows_and_keeps_the_rest_legacy,
review

### R-0FPGP: Schema 26 does not guess

Why: the load path already refused such a row, so failing the upgrade strands no row that opened before it.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_26_refuses_a_row_it_cannot_decode_and_changes_nothing

### R-SCDD0: The terminal kind and address

Beyond R-AY60M (the database fences supervisor downgrades across host terminals): the kind is `host` once a create or a
Restart wrote it, or `agent_host` when that launch was a directly integrated agent's. A row an earlier release recorded
as `tmux` was rewritten to `host` with an empty address by schema 42 (R-4XKDA). An agent host's socket lives in the
agent socket directory (`<state>/agents/`), not the terminal hosts', and the kind is the only thing that says which
directory the name is in.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::a_host_terminal_kind_round_trips_and_survives_an_aborted_relaunch,
test:crates/farhelm-supervisor/src/store.rs::terminal_kind_migration_marks_existing_sessions_tmux,
test:crates/farhelm-supervisor/src/store.rs::the_agent_host_kind_migration_rebuilds_sessions_and_keeps_every_row

### R-VMF9S: The kind is held to two values

`terminal_kind` is text. SQLite cannot change a column's `CHECK` in place, so schema 41 added `agent_host` and schema 42
dropped `tmux`, each by rebuilding `sessions` with every row kept; a build at schema 40 refuses a database at 41 or
later, which is what stops it reading an agent host's socket name as a terminal host's (R-BPV4V).

enforced_by: test:crates/farhelm-supervisor/src/store.rs::an_unknown_terminal_kind_is_refused_on_write_and_on_read,
test:crates/farhelm-supervisor/src/store.rs::the_agent_host_kind_migration_rebuilds_sessions_and_keeps_every_row, review

### R-AK4Y0: One address column for both kinds

Beyond R-HSF8C: neither `sessions` nor `create_reservations` has a tmux name column.

Why: every rule about the address is the same for every kind: written with the confirmation, emptied by a relaunch,
restored by an abort together with the kind unless Restart kept a later launch's host (R-N0C8H), and empty meaning
"launch not confirmed" (on a row schema 42 rewrote from `tmux`, no recorded terminal: R-4XKDA).

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::schema_34_drops_tmux_names_and_keeps_every_session_and_reservation, review

### R-FBJMY: The kind is written before the confirmation

Writing the kind at insert means a crash before the confirmation is reconciled against the right kind.

Why: the evidence that the crashed attempt started nothing covers its own kind only.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::the_relaunch_takeover_refuses_a_retry_in_another_terminal_kind, review
