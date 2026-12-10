# Supervisor store: internals

Rules for changing the supervisor's database code: the migration steps that still run when an old database is opened,
how a session row records its agent terminal, and what a pending create row keeps. The schema, its migrations and the
rows are in `crates/farhelm-supervisor/src/store.rs`. The connection and journal settings are the SQLite plumbing in
`crates/farhelm-common/src/db.rs`, which serves the helm's store too; their rules are in
`crates/farhelm-common/INTERNALS.md`.

## Summary

**Migration steps that still run**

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

- R-SCDD0: Each session row records its agent terminal's kind (`terminal_kind`: `tmux`, `host` or `agent_host`) and
  where it is (`terminal_address`: a tmux pane id, a terminal host's socket name or an agent host's).
- R-VMF9S: A `CHECK` holds `terminal_kind` to `tmux`, `host` or `agent_host`, so a restarted supervisor looks for the
  agent terminal or agent host in the right place.
- R-BB46B: No session row stores a tmux concept for a terminal that is not a tmux one.
- R-AK4Y0: One `terminal_address` column serves every kind and no row has a tmux name, so code reading a host row reads
  no tmux field.
- R-HSF8C: For a `host` or `agent_host` row the address is that host's socket name, and an empty address means "launch
  not confirmed" for every kind.
- R-FBJMY: A session row's insert writes the terminal kind but never the confirmation; a create retry whose kind differs
  from the crashed attempt's replays instead of taking the row over.
- R-D2PVJ: A relaunch writes its new launch's kind as it opens the generation and saves the previous kind; an abort
  restores the kind together with the address.

**The pending create row**

- R-ZQ2KZ: The pending create row records hook-setup consent, so a keyed retry finishes the accepted create with the
  same choice.

## Rules

### R-401EN: Schema 34 refuses a tmux name it would not derive

Beyond R-4AQ0Y (the upgrade refuses, naming the session or pending create, rather than guess): every stored tmux name
was `fh-` plus the session's id, as the tmux code derived it, and had been since sessions were first persisted; only a
hand edit makes one that is not. The step checks that before it drops the column. Pending reservations are the only ones
whose name was ever read again.

Why: deriving a name the row never had would lose an old tmux session.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::schema_34_refuses_a_stored_tmux_name_it_would_not_derive

### R-E86XX: Schema 34 rebuilds `sessions` in one transaction

`sessions` is rebuilt because SQLite's `DROP COLUMN` refuses a `UNIQUE` column. The notification trigger is dropped
before the copy and recreated on the new table.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::schema_34_drops_tmux_names_and_keeps_every_session_and_reservation,
test:crates/farhelm-supervisor/src/store.rs::migrated_and_fresh_schemas_agree, review

### R-AC917: No default terminal kind

Every writer names the kind, so a default would change nothing for a correct writer.

Why: a writer that forgot the kind fails at its insert instead of quietly writing a tmux row.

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

Beyond R-AY60M (the database fences supervisor downgrades across host terminals): the kind is `tmux` for a row an
earlier release wrote and `host` once a create or a Restart wrote it, or `agent_host` when that launch was a directly
integrated agent's. A tmux pane id in the address is never looked up again. An agent host's socket lives in the agent
socket directory (`<state>/agents/`), not the terminal hosts', and the kind is the only thing that says which directory
the name is in.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::a_host_terminal_kind_round_trips_and_survives_an_aborted_relaunch,
test:crates/farhelm-supervisor/src/store.rs::terminal_kind_migration_marks_existing_sessions_tmux,
test:crates/farhelm-supervisor/src/store.rs::the_agent_host_kind_migration_rebuilds_sessions_and_keeps_every_row

### R-VMF9S: The kind is held to three values

`terminal_kind` is text. SQLite cannot change a column's `CHECK` in place, so schema 41 added `agent_host` by rebuilding
`sessions` with every row kept; a build at schema 40 refuses that database, which is what stops it reading an agent
host's socket name as a terminal host's (R-BPV4V).

enforced_by: test:crates/farhelm-supervisor/src/store.rs::an_unknown_terminal_kind_is_refused_on_write_and_on_read,
test:crates/farhelm-supervisor/src/store.rs::the_agent_host_kind_migration_rebuilds_sessions_and_keeps_every_row, review

### R-BB46B: No tmux concepts on rows that are not tmux

No row stores a tmux session name, and the address that holds a host's socket name has a column name of its own
(`terminal_address`).

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::schema_34_drops_tmux_names_and_keeps_every_session_and_reservation

### R-AK4Y0: One address column for both kinds

Beyond R-HSF8C: neither `sessions` nor `create_reservations` has a tmux name column.

Why: every rule about the address is the same for every kind: written with the confirmation, emptied by a relaunch,
restored by an abort together with the kind, and empty meaning "launch not confirmed".

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::schema_34_drops_tmux_names_and_keeps_every_session_and_reservation, review

### R-HSF8C: An empty address means not confirmed

enforced_by: test:crates/farhelm-supervisor/src/store.rs::confirming_a_launch_fills_in_the_pane_and_moves_the_outcome,
test:crates/farhelm-supervisor/src/store.rs::a_host_terminal_kind_round_trips_and_survives_an_aborted_relaunch

### R-FBJMY: The kind is written before the confirmation

Writing the kind at insert means a crash before the confirmation is reconciled against the right kind.

Why: the evidence that the crashed attempt started nothing covers its own kind only.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::the_relaunch_takeover_refuses_a_retry_in_another_terminal_kind, review

### R-D2PVJ: A relaunch and its abort carry the kind

A Restart that moves an old tmux session into a terminal host writes `host` when it opens the generation, and a directly
integrated agent's Restart writes `agent_host`. The previous kind is saved with the rest of the relaunch's prior state,
so a restored address is read the way it was written.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::a_relaunch_into_a_host_writes_the_kind_and_an_abort_restores_tmux,
test:crates/farhelm-supervisor/src/store.rs::a_host_terminal_kind_round_trips_and_survives_an_aborted_relaunch

### R-ZQ2KZ: Consent survives a keyed retry

The consent is the create request's opt-in to writing the agent's persistent hook files (the Grok and Antigravity hook
setup).

enforced_by: review
