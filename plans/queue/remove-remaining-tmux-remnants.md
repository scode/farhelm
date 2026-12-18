# Remove remaining legacy tmux remnants

## Goal

Remove all remaining remnants of Farhelm's old tmux-based terminal support across the codebase, provisioning, supervisor
startup/database, test tooling, specs, and comments — combining the two Near-term tmux cleanup `TODO.md` entries, the
Mid-term "phase 3" startup-shutdown entry, and the newly found remnants from the audit — while preserving everything
that legitimately stays (`TerminalKind` for `Host`/`AgentHost`, outer user `TMUX`/`TMUX_PANE`/`TMUX_TMPDIR` stripping,
the single user-owned stock-tmux e2e test and `tmux` apt install it needs, `xterm`/`xterm.js` license notices and
protocol docs, and `lib_dir`).

### Acceptance criteria

- `UPGRADE_FLOOR` in `crates/farhelm-proto/src/version.rs` is raised from `"0.23.0"` to `"0.39.0"` in its own PR
  (`R-FT86W`), with `docs/install_uninstall.md`, `releasing/mac-vm-test/brick_test.py`, `R-Q1FGJ`, `R-4R937`, `R-X13TX`,
  pinning tests, and its changelog fragment updated together.
- `ProvisioningAction::RemoveBundledTmux`, `BUNDLED_TMUX_MAY_REMAIN`, `ProvisioningBackend::remove_file`, their tests,
  and `"Remove the bundled tmux"` GUI test/golden fixtures (regenerating affected golden PNGs) are removed; `lib_dir`
  stays.
- `crates/farhelm-supervisor/src/service/core/old_terminals.rs`, `crates/farhelm/tests/e2e/old_terminals.rs`,
  `Transition::TerminalEnded`, `NotificationKind::OldTerminal`, `NotificationKind::OldTerminalEnded`,
  `OLD_TERMINAL_ENDED_TEXT`, `resolve_notifications_of_kind`, `names_tmux_server_socket`, `refuse_retried_tmux_launch`,
  and the `FARHELM_TMUX` scrub are removed.
- `SUPERVISOR_SCHEMA_VERSION` is bumped from `41` to `42` (no `PROTOCOL_VERSION` bump; stays `107`).
  `TerminalKind::Tmux` is removed while `TerminalKind::Host` and `TerminalKind::AgentHost` remain. Schema 42 settles any
  `Pending` `create_reservations` referencing a `'tmux'` session inside the same transaction (before clearing
  `terminal_address`), rewrites existing `'tmux'` rows to `'host'` with `terminal_address = ''` (marking any
  somehow-still-live row `Interrupted`), narrows the `CHECK` constraint to `('host', 'agent_host')`, leaves existing
  `old_terminal*` notification rows intact, and keeps historical migrations 1–41 intact (updating schema 41's
  rewound-fixture guard to recognize schema 42's `CHECK`).
- `crates/farhelm-teststate/src/tmux.rs`, `src/tmux/diagnostics.rs`, `src/tmux/guard.rs`,
  `crates/farhelm/tests/e2e/harness/tmux_guard.rs`, and the tmux socket helpers/tests in
  `crates/farhelm-teststate/src/lib.rs` are deleted (~3,100+ lines). The one kept stock-tmux test
  (`crates/farhelm/tests/e2e/session_lifecycle.rs::a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`,
  `R-WYGMZ`) replaces `TmuxServerGuard` with a tiny local `Drop` guard reusing
  `farhelm_teststate::process::run_bounded`.
- `submits_a_line` (`crates/farhelm-supervisor/src/service/capture.rs`) drops its bracketed-paste-marker scan (`R-SQ4MM`
  `enforced_by:` points to `grid_stream`'s paste test). Delete drops `&& entry.generation == 0` (and
  `session_tabs_including_dead`'s dead `complete: bool` return) while keeping `entry.terminal.is_some()` (`R-V41AF`,
  `R-GVF5A`). The 0.5 s pause and Attach-racing-Delete extra `ErrorKind::Internal` error in `session_lifecycle.rs` are
  checked against terminal-host/attach code (removed only if unreachable; otherwise comments updated to drop tmux
  rationale).
- `PRIVATE_TMUX_ENV_VARS` is renamed to `OUTER_TMUX_ENV_VARS` (keeping `"TMUX"`/`"TMUX_PANE"` stripping), the 2
  tmux-named tests (`a_supervisor_with_only_new_terminals_runs_no_tmux`,
  `a_terminal_less_host_row_restarts_in_a_host_never_in_tmux`) are renamed, and stray/CI/bootstrap comments are updated
  (including `.github/dist-build-setup.yml` + regenerating `.github/workflows/release.yml` via `dist generate` per
  `releasing/AGENTS.md`, without touching `dist-workspace.toml:180`).
- In a dedicated final PR, all supervisor `pane` vocabulary (production identifiers, `procs.rs:372`, comments, and test
  names + their ~22 `enforced_by:` spec lines) is mechanically renamed while leaving legitimate hits untouched
  (`TMUX_PANE`, `R-WYGMZ`, GUI `session_pane`).
- One final grep sweep across non-frozen files verifies no actionable legacy tmux remnants remain. A brief factual
  pointer note is added in `website/docs-notes.d/` noting `website/src/content/docs/docs/using/session-list.mdx:40`
  still mentions an update ending the old terminal (without editing `website/src/content/docs/`).
- All 3 source `TODO.md` entries are removed in the last PR.

## Original request and decisions already made

### Source TODO entries (verbatim)

1. Near term (`Remove the "Remove the bundled tmux" step from Add and Update.`):
   > **Remove the "Remove the bundled tmux" step from Add and Update.** Since tmux-drop-from-install (#3371 to #3374),
   > every Add and Update plan for a remote Linux host includes a step that deletes the tmux copy earlier releases
   > installed beside Farhelm. It is needed while Update can reach a host still carrying that copy: any release from
   > 0.23.0 (the current upgrade floor) up to the one before tmux was dropped may have installed it. Remove the step,
   > its explanation, docs and tests once the upgrade floor passes the release that dropped tmux, or together with
   > "phase 3" (Mid term), whichever comes first; a host updated after the step is gone keeps an unused copy, which is
   > harmless. Decide the timing when this is picked up. Recorded by the maintainer on 2026-11-18 from the plan's
   > review.

2. Near term (`Finish the tmux cleanup: the known leftovers and one final sweep.`):
   > **Finish the tmux cleanup: the known leftovers and one final sweep.** tmux-drop-from-docs (#3381 to #3385) audited
   > every remaining tmux and xterm.js mention and left these, each with the plan's recommendation:
   >
   > - The 65-second "agent has not reported its identity" notice skips Enters inside a paste by scanning typed input
   >   for xterm.js-style paste markers. The desktop app sends pastes as separate messages, so the scan probably never
   >   matches now; confirm and remove it.
   > - Delete runs an extra scan of every process on the host for every session that was ever restarted, because an
   >   earlier release's Restart could leave tmux tabs nothing lists; its cost was never measured. Goes with "phase 3".
   > - The per-session terminal-kind tracking and the paths that read it, test fixtures that still create old-kind rows
   >   by default, and about 3,000 lines of test tooling for real tmux servers that now serves only the startup step's
   >   four tests. Goes with "phase 3".
   > - Test-only: a half-second pause before an agent exits in the session lifecycle tests, and an extra error an
   >   Attach-racing-Delete test still accepts; both existed for tmux, and nobody has checked whether terminal hosts
   >   need them. Check and remove with "phase 3".
   > - Renames when the code is next touched: the "pane" vocabulary across the supervisor and tests,
   >   `PRIVATE_TMUX_ENV_VARS` (now about the user's own tmux), and test names saying "new terminals" or "never in
   >   tmux".
   > - Left as they are by the plan: status detection's 16-screen read budget per round and the 10-second prompt
   >   delivery timeout, both sized for tmux; revisit only if a better value appears.
   >
   > Then sweep the repository once more for tmux, xterm.js, pane and old-terminal mentions and remove or reword
   > whatever is left that does not belong to "phase 3". Recorded by the maintainer on 2026-11-18 from the plan's
   > review.

3. Mid term (`Remove the startup shutdown of the old private tmux server ("phase 3").`):
   > **Remove the startup shutdown of the old private tmux server ("phase 3").** The tmux removal plans
   > (`tmux-end-old-terminals` and its followers) keep one piece of tmux on purpose: a supervisor that finds the private
   > tmux server an older release left running turns it off at startup, marks the sessions that ran in it as interrupted
   > and tells the user. Once no installation can still hold such a server, remove that step and what exists only for
   > it: the startup code and its tests, the stored terminal-kind column and its reads (a schema change), the
   > old-terminal notification kinds, the scrub of `FARHELM_TMUX` from session environments, and the test fixtures that
   > build a server in the old layout. Asked for by the maintainer on 2026-11-11 while planning the removal. When that
   > is safe (a release count, or the upgrade floor passing the release that ended old terminals) is to be decided when
   > this is picked up.

### Maintainer note (verbatim)

> Regarding the tmux stuff, the intent here is to completely nuke all remaining remnants of the old support for
> tmux-based terminals. Besides the two specific to-do items, please help assess if there are any other tmux remnants
> that we should be removing that exist in the codebase.

### Settled decisions (from planning questions page)

1. **Merge & scope:** Merge all 3 `TODO.md` entries + newly found remnants into one plan.
2. **Upgrade floor (`R-Q1FGJ` / `R-52R0D`):** Approve raising `UPGRADE_FLOOR` from `v0.23.0` to `v0.39.0` (own PR 1, per
   `R-FT86W`).
3. **Existing `terminal_kind = 'tmux'` rows in schema 42:** Rewrite `'tmux'` -> `'host'` (settle `Pending`
   `create_reservations` first inside the same transaction, clear `terminal_address` to `''`, mark any live row
   `Interrupted`).
4. **Old notification rows & historical migrations:** Leave existing `old_terminal` / `old_terminal_ended` notification
   rows untouched (decode-safe plain text) and keep historical database migrations 1–41 intact.
5. **Delete process scan (`R-V41AF`):** Approve dropping the restarted-session scan (`&& entry.generation == 0`),
   keeping the missing-terminal check (`entry.terminal.is_some()`).
6. **Full `pane` rename:** Yes — do the full mechanical rename across `crates/farhelm-supervisor/` (and update
   `enforced_by:` spec lines) in its own dedicated PR at the top of the stack.
7. **Review gate:** Single fresh-context `gpt-6.3-astra` agent at `medium` effort with the general review charter.
8. **Release note:** Settled verbatim (see `## Release note` below; no tmux mention, inline `curl` commands).

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled decisions:** Merge all 3 TODO entries, raise `UPGRADE_FLOOR` to `0.39.0`, rewrite `'tmux'` ->
  `'host'` (preserving history), leave `old_terminal*` notification rows untouched, keep migrations 1–41, drop
  `generation == 0` scan, full mechanical `pane` rename in a dedicated PR, `gpt-6.3-astra` `medium` review gate,
  verbatim release note.
- **Binding repository constraints:** `CONTRACT/durability-and-upgrades.md` (`R-Q1FGJ`, `R-JPMV3`, `R-H8QAW`, `R-52R0D`,
  `R-FT86W`, `R-DCB7K`, `R-GYJQN`, `R-50DKM`–`R-9CVRV`), `CONTRACT/hosts-provisioning.md` (`R-5E7BP`, `R-01CAY`,
  `R-NBRP6`, `R-YWC78`), `CONTRACT/process-cleanup.md` (`R-V41AF`, `R-WYGMZ`), `CONTRACT/install-local.md` (`R-CMWTJ`,
  `R-GD5AH`), `CONTRACT/global.md` (`R-3EAYV`), `INTERNALS.md` (`R-7NVTN`, `R-973H7`, `R-F64VS`, `R-SMCM7`),
  `crates/farhelm-supervisor/src/store/CONTRACT.md` & `INTERNALS.md` (`R-HSF8C`, `R-FBJMY`, `R-BPV4V`, `R-ST22X`),
  `website/AGENTS.md` (no edits to `website/src/content/docs/`), `releasing/AGENTS.md` (never hand-edit
  `.github/workflows/release.yml`).
- **Planner-proposed implementation choices:** Combine `old_terminals.rs` removal and `TerminalKind::Tmux` / schema 42
  removal into one PR (`03-remove-old-terminals-and-tmux-kind`) so there are no throwaway `TerminalKind::Tmux` bridging
  arms or unsafe intermediate state between PRs; extract a small private `replace_sessions_terminal_kind_check` helper
  in `store.rs` shared only by schema 40->41 and 41->42 (updating schema 41's rewound-fixture guard for
  `TERMINAL_KIND_CHECK_42`); replace `TmuxServerGuard` in `session_lifecycle.rs:4423` with a tiny local `Drop` guard
  reusing `farhelm_teststate::process::run_bounded`; drop the dead `complete: bool` return from
  `session_tabs_including_dead`; keep `terminate_process_within` simplification in `hosts/process.rs` optional; put the
  full `pane` rename in its own final PR (`06-rename-pane-vocabulary`) so PR 5's behavior changes stay readable; leave
  `dist-workspace.toml:180` untouched (it does not mention old terminals).

### What explicitly stays

- Stripping user's outer `TMUX` / `TMUX_PANE` / `TMUX_TMPDIR` (`R-3EAYV`, `R-D454N`, `R-SQK2W`, `R-YSYHS`, `R-0QARV`,
  `R-2CNX9`).
- User-run tmux under a session scope (`R-WYGMZ`) and
  `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server` + `tmux` package installation in
  CI/bootstrap/deflake/test workers.
- All `xterm` / `xterm.js` MIT notices (`R-973H7`, `R-DB6QY`), `TERM=xterm-256color`, and xterm encoding/palette/query
  protocol docs.
- `TerminalKind` enum and `sessions.terminal_kind` column (`Host` and `AgentHost`).
- `lib_dir` in provisioning (still used by `EnsureDirectories` and uninstall).
- `crates/farhelm-proto/src/lib.rs::a_session_cached_with_terminal_kinds_still_decodes`.
- `ForwarderEnd::TerminalEnded` (unrelated grid-stream end variant).
- Status detection's 16-screen read budget and 10-second prompt delivery timeout.
- Historical/frozen files (`lore/`, `spec-lore/frozen/`, `spec-lore/ledger/`, `CHANGELOG.md`,
  `scripts/fixtures/install-v0.27.0.sh`, `test_run_summary.py` legacy field ignore, `website/astro.config.mjs` redirect,
  `BUGS_BURNDOWN.md`, `docs/codex-*-investigation.md`, `docs/watch-items.md`).
- `website/src/content/docs/` and `scripts/docs-shots/`.

### PR stack (6 PRs)

1. **`plan/remove-remaining-tmux-remnants/01-raise-upgrade-floor-0-39-0`** _(own PR per `R-FT86W`)_
   - Raise `UPGRADE_FLOOR` in `crates/farhelm-proto/src/version.rs` from `"0.23.0"` to `"0.39.0"`.
   - Update `releasing/mac-vm-test/brick_test.py` (`UPGRADE_FLOOR = 'v0.39.0'`), `releasing/mac-vm-test/BRING-UP.md`
     (stale `v0.23.0` wording), `docs/install_uninstall.md:38` (`R-GD5AH`), and any tests pinning `"0.23.0"` as the
     floor.
   - Update `CONTRACT/durability-and-upgrades.md` (`R-Q1FGJ`), `crates/farhelm-proto/CONTRACT.md` (`R-4R937`), and
     `CONTRACT/security.md` (`R-X13TX`), and record the maintainer's confirmation in `spec-lore/HISTORY.md` (`R-SMCM7`).
   - Add a `kind: breaking` changelog fragment under `releasing/changelog.d/` naming the floor raise to `v0.39.0` and
     the required user action (update to `v0.39.0` first or uninstall and reinstall).

2. **`plan/remove-remaining-tmux-remnants/02-drop-bundled-tmux-step`**
   - Remove `ProvisioningAction::RemoveBundledTmux`, step id `"remove-bundled-tmux"`, display name
     `"Remove the bundled tmux"`, and `build_plan` push in `crates/farhelm-helm/src/provisioning/plan.rs` (keep
     `lib_dir`, update its comment).
   - Remove `BUNDLED_TMUX_MAY_REMAIN` and `RemoveBundledTmux` match arms in `service.rs` and `snapshot_preparer.rs`, and
     the stale comment in `installation.rs`.
   - Remove `ProvisioningBackend::remove_file` trait method, impls, test doubles, and unit tests (`backend.rs`,
     `e2e.rs`, `provisioning.rs`).
   - Remove bundled-tmux provisioning tests and update plan-step assertions in `provisioning.rs`.
   - Remove `"Remove the bundled tmux"` from `crates/gui/farhelm-gui/src/hosts/progress/tests.rs`,
     `hosts/setup/tests.rs`, and `src/goldens/hosts.rs` (regenerating affected golden PNGs).
   - Apply PR 2 spec edits/retirements in `CONTRACT/hosts-provisioning.md` (`R-01CAY`, `R-NBRP6`, lines 3/9/97),
     `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-XSPRK`, `R-TP5QY`, `R-ZD5TB` citation), and
     `crates/farhelm-helm/src/provisioning/INTERNALS.md` (`R-J9J9M`, `R-3MZ0B`), with `retired:` entries in the owning
     `spec-lore/` `HISTORY.md` files (noting the `PATH`-shadowing caveat on `R-01CAY` when an earlier `0.39.0`+ removal
     warned or was skipped). Run `python3 -B scripts/check-agents-md.py` for the heading edit.
   - Add changelog fragment (`kind: changed` or `none` with reason per `AGENTS.md`).

3. **`plan/remove-remaining-tmux-remnants/03-remove-old-terminals-and-tmux-kind`**
   - Delete `crates/farhelm-supervisor/src/service/core/old_terminals.rs` and
     `crates/farhelm/tests/e2e/old_terminals.rs` (remove `mod old_terminals;` from `crates/farhelm/tests/e2e/main.rs`).
   - Remove `OldTerminals` startup hook and `converted` tracking from `core.rs`, `Transition::TerminalEnded` from
     `store.rs`, `NotificationKind::OldTerminal` / `OldTerminalEnded` / `OLD_TERMINAL_ENDED_TEXT` from
     `service/notifications.rs`, `resolve_notifications_of_kind` from `store.rs`, `names_tmux_server_socket` (and its
     unit test) from `hosts/process.rs`, `refuse_retried_tmux_launch` (and its unit/e2e tests in `core.rs` and
     `e2e/host_creates.rs`), and the `FARHELM_TMUX` scrub from `core/host_launch.rs` (plus stale comments in
     `crates/farhelm-helm/src/units.rs` and `e2e/host_processes.rs`).
   - Bump `SUPERVISOR_SCHEMA_VERSION` from `41` to `42` in `crates/farhelm-proto/src/lib.rs` (leave `PROTOCOL_VERSION`
     at `107`).
   - Remove `TerminalKind::Tmux` from `crates/farhelm-supervisor/src/store.rs` (keep `Host` and `AgentHost`). Update
     `read_session_columns` placeholder and remove `TerminalKind::Tmux` match arms in `core.rs`,
     `core/host_handover.rs`, and `service/terminals.rs` (updating `missing_terminal_message` wording to drop "or an
     update that ended an old terminal").
   - Implement the atomic, DB-only, one-way schema 42 migration (extracting `replace_sessions_terminal_kind_check`
     shared only by schema 40->41 and 41->42, and updating schema 41's rewound-fixture guard for
     `TERMINAL_KIND_CHECK_42`):
     - Inside the same transaction, before clearing `terminal_address`, settle every `Pending` `create_reservations` row
       referencing a `'tmux'` session (`Created` if non-empty `terminal_address` or non-NULL `conversation_source`, else
       `Failed` with non-NULL `error_kind` and `error_detail` as required by `ReservationOutcome::from_columns`).
     - Rewrite every `'tmux'` session row to `'host'`, clear `terminal_address` to `''`, and mark any somehow-still-live
       row `Interrupted`.
     - Rebuild `sessions` with `CHECK (terminal_kind IN ('host', 'agent_host'))`.
     - Leave `session_notifications` rows and historical migrations 1–41 untouched.
     - Add a schema 42 migration test covering confirmed/unconfirmed `Pending` reservations, exited `'tmux'` rows,
       `'host'` and `'agent_host'` rows, and preserved `old_terminal*` notification rows.
   - Switch remaining test fixtures defaulting to `TerminalKind::Tmux` to `TerminalKind::Host` (or remove tmux-only
     tests); adapt `the_relaunch_takeover_refuses_a_retry_in_another_terminal_kind` (`R-FBJMY`) and
     `a_relaunch_into_a_host_writes_the_kind_and_an_abort_restores_tmux` (`R-D2PVJ`) to `Host` <-> `AgentHost` instead
     of deleting them.
   - Apply PR 3 spec edits/retirements listed in `## Spec compliance` (including `CONTRACT/durability-and-upgrades.md`
     and its intro line 10, `CONTRACT/index.md:237-244` allowance update, `CONTRACT/hosts-provisioning.md` `R-YWC78`,
     `host_handover/CONTRACT.md` `[[owns]]` + `[[allowance]]` + `summary` + line 51, `host_handover/INTERNALS.md` lines
     5–6, `session_pane/CONTRACT.md` `R-A8JR4` & `card.rs:595`, `sweep/INTERNALS.md` `R-78MJ0`,
     `releasing/mac-vm-test/RECIPE.md:361-364`, `crates/INTERNALS.md:18`, new schema 42 rule in `store/INTERNALS.md`,
     `R-E1GAQ` in `store/CONTRACT.md`, and `retired:` entries in `spec-lore/`).
   - Add changelog fragment (`kind: none` or `changed` per `AGENTS.md`).

4. **`plan/remove-remaining-tmux-remnants/04-remove-tmux-test-tooling`**
   - In `crates/farhelm/tests/e2e/session_lifecycle.rs`
     (`a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`), replace `TmuxServerGuard::with_program` with
     a tiny local `Drop` guard reusing `farhelm_teststate::process::run_bounded` to invoke
     `<stock_tmux> -S <socket> kill-server` with a bounded `CommandRunLimits` (keeping `PidKillGuard` and
     `MarkerCleanupGuard`).
   - Delete `crates/farhelm-teststate/src/tmux.rs`, `crates/farhelm-teststate/src/tmux/diagnostics.rs`,
     `crates/farhelm-teststate/src/tmux/guard.rs`, and `crates/farhelm/tests/e2e/harness/tmux_guard.rs` (remove
     re-export in `harness.rs` and comment in `host_connection.rs`).
   - Trim `pub mod tmux`, `kill_tmux_server`, `collect_tmux_sockets`, its `reap` call, and the 5 tmux-socket unit tests
     from `crates/farhelm-teststate/src/lib.rs` (keeping `farhelm-teststate` itself intact).

5. **`plan/remove-remaining-tmux-remnants/05-leftovers-comments-and-docs-notes`**
   - Remove the bracketed-paste-marker scan (`ESC [200~`/`ESC [201~`) from `submits_a_line` in
     `crates/farhelm-supervisor/src/service/capture.rs`, update `only_a_real_enter_submits_a_line`, keep
     `only_a_real_enter_submits_a_line` alongside
     `crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_bracketed_paste_is_wrapped_once` on `R-SQ4MM`
     `enforced_by:`, and add `a_bracketed_paste_is_wrapped_once` to `R-C7QWK` `enforced_by:`.
   - Drop `&& entry.generation == 0` in `session_tabs_including_dead` (`core.rs`) and its dead `complete: bool` return
     (keeping `teardown.rs`'s `else { units.require_sweep(); }` branch for `entry.terminal.is_none()`). Replace
     `a_later_host_generation_keeps_tab_discovery_incomplete` with a test proving a `generation > 0` session with a
     terminal reports complete tab discovery. Update `R-V41AF` (`CONTRACT/process-cleanup.md`) and `R-GVF5A`
     (`sweep/INTERNALS.md`) and record the confirmation in `spec-lore/HISTORY.md`.
   - Inspect terminal-host and attach code for the two race-guard items in `session_lifecycle.rs` (the 0.5 s pause and
     the extra `ErrorKind::Internal` acceptance in `attach_during_delete_race_ends_in_a_consistent_state`); remove each
     only if confirmed unreachable in code (otherwise keep it and update the comment to drop the tmux rationale).
   - Rename `PRIVATE_TMUX_ENV_VARS` -> `OUTER_TMUX_ENV_VARS` in `launch.rs` and `container.rs` (keeping
     `"TMUX"`/`"TMUX_PANE"` stripping), update `R-78MJ0`'s "private tmux variables" wording, and rename
     `a_supervisor_with_only_new_terminals_runs_no_tmux` and `a_terminal_less_host_row_restarts_in_a_host_never_in_tmux`
     (updating their `enforced_by:` lines).
   - Clean up stray legacy tmux/old-terminal comments and test fixtures (`farhelm-proto/src/lib.rs:981`,
     `notices_bell/tests.rs` retired `new-terminals` URL, `farhelm-helm/src/terminal.rs:78`, `launch_artifacts.rs:1185`,
     `screen_reader.rs:809-812`, `scope.rs`, `hosts/terminal.rs`, `host_restart.rs`, `scripts/record-test-run.py:1597`,
     `scripts/test-record-test-run.py:1298`, `docs/test-run-evidence.md:321`, and check `goldens/other_dialogs.rs:209`).
   - Update CI/bootstrap/worker comments so they state `tmux` is installed solely for
     `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server` (`.github/dist-build-setup.yml` + regenerate
     `.github/workflows/release.yml` via `python3 releasing/generate-workflow.py` per `.github/dist-build-setup.yml:8`
     and `releasing/AGENTS.md`, `.agents/validation.md`, `.agents/run-all-tests.md`, `.agents/tensorlake.md`,
     `.agents/boat.md`, `.agents/test-worker.md`, `scripts/boat/`, `scripts/tensorlake/`, `scripts/test-worker/`,
     `deflake/bin/deflake`). Do not touch `dist-workspace.toml:180`.
   - Add a brief factual pointer note in `website/docs-notes.d/` noting
     `website/src/content/docs/docs/using/session-list.mdx:40` still mentions an update ending the old terminal.
   - Run `python3 -B scripts/check-agents-md.py`.

6. **`plan/remove-remaining-tmux-remnants/06-rename-pane-vocabulary`**
   - Mechanically rename the remaining legacy `pane` vocabulary across `crates/farhelm-supervisor/` (production
     identifiers `track_pending_pane`, `PendingPane`, `pane_dead`, `crates/farhelm-supervisor/src/procs/omp.rs`
     `pane_index`/`pane`, `procs.rs:372` `"foreground pane"` string along with any test asserting it, plus comments and
     test names) and update all ~22 `enforced_by:` spec lines referencing renamed tests.
   - Do **not** rename legitimate hits (`TMUX_PANE` env var, user-owned tmux references such as `R-WYGMZ`, or GUI
     `session_pane`).
   - Run one final grep sweep across non-frozen files for `tmux`, `old_terminal`, `old-terminal`, `terminal_kind`, and
     `pane` (outside `session_pane`) to verify nothing actionable remains, and run `python3 -B scripts/spec-for check`.
   - Remove all 3 source `TODO.md` entries.

## Scope reassessment

Before implementing a substantial departure from the outline, use a fresh-context review at the executing agent's own
model and effort with the charter below. Supply the request, decisions, outline, current diff, and proposed departure:
what changed, why it is necessary, and which simpler alternative was ruled out. A close reuse-versus-duplication call
that planning did not foresee is a routine fork when every option stays within the agreed scope: decide it after the
reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its
necessity before another repair round.

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

## The checkout

This goal runs inside a checkout of `scode/farhelm` — the nearest Git worktree or jj workspace containing the executing
session's working directory (never an enclosing checkout). Before writing anything (including the working log), confirm
that the nearest checkout has a remote pointing at `scode/farhelm` (comparing host, owner, and name). If not, stop
immediately and tell the caller. Every repository path in this goal file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log directory using
`cargo xtask records path plan/remove-remaining-tmux-remnants` (per `plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill with that directory's `log.md`. If `log.md` already exists, read it
in full and cross-check it against GitHub PRs and jj state before resuming rather than starting over; if it does not
exist, this is a fresh start.

## Execution mode

**Explicit no-workhorse mode.** Do not send any unit of the executing agent's own decomposition to a weaker model or
lower effort than the executing session's own. Do not invoke, load, or follow `scode-galaxy-brain` or
`scode-model-routing` at any point (if either is already active, stop it as the user's express instruction). Same-model,
same-effort sub-agents are allowed when likely to finish sooner without costing quality; concurrent writers may use
separate worktrees or jj workspaces, with the executing agent owning the `jjstack` stack and every PR.

The mandatory sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of
Blocked questions and reports, the spec-compliance review, and the final holistic user-facing text review) are exempt
from any delegation restriction and run as specified there. The per-PR review gate keeps the exact model and effort
demanded under `## Review gate`.

## PR discipline

- Follow `jjstack` and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, and 9): build a linear stack of
  draft PRs on `main@origin` (or the plan's own open PRs when resuming), never another plan's PRs. Do not rebase onto
  `main@origin` mid-stack or before delivery; the landing monitor owns the serialized careful rebase at landing.
- Keep all PRs as drafts; never mark a PR ready and never merge. Restructure an existing PR rather than stacking a
  correction on top.
- Never edit anything under `plans/`.
- Follow `AGENTS.md` for Conventional Commits, changelog fragments, code rules, test authoring
  (`.agents/test-authoring.md` and `scripts/check-test-sleeps.py`), and validation (`.agents/test-evidence.md` and
  `.agents/validation.md`). Read `releasing/AGENTS.md` before touching `.github/dist-build-setup.yml` or running
  `dist generate`.

## Review gate

Before finishing any PR in this stack, run a fresh-context review of its changes as an **explicit demand** for:

- **Model:** `gpt-6.3-astra`
- **Effort:** `medium`
- **Launch:** native sub-agent if available in the executing harness, otherwise via `scode-harness-shellout` (do not
  hard-code a CLI command here).

Supply the reviewer with only: the repo root of the executing checkout, the commit range or bookmark to review, the path
to the scratch findings file, and the full charter below (plus `.agents/test-authoring.md` verbatim when the PR changes
tests or fixtures):

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all findings before moving on (and finish the ordinary code-review gate before launching the step-8
spec-compliance review on qualifying PRs).

## Resource watchdog

Follow `scode-build-goal`, "Resource watchdog", resolving the `scripts/watchdog` path inside the `scode-build-goal`
skill directory with `realpath`. Place the status file at `farhelm-plan-remove-remaining-tmux-remnants-watchdog.json` in
the parent directory of the executing checkout — **never** inside the `plan/remove-remaining-tmux-remnants` record
directory. Watch the executing checkout root, the user's home directory, `/tmp`, the status file's parent directory, and
the executing session's scratch directory at the 60-second default interval.

## Decision logging

Log major design decisions in the working log as they happen with a scannable `DECISION` label and the alternatives
considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — not even an optional question, a harness
question-tool prompt, or a menu of next steps (`plans/AGENTS.md`, "Unattended means no questions"). Resolve routine
implementation forks within the agreed scope and log them as `DECISION`. If a decision requires the maintainer (a
material scope change, an unlisted maintainer-gated rule change, or an irreconcilable conflict), block per
`plans/.agents/executing.md`, "Executing one plan" (step 10), writing a cold-read-verified Blocked question. Put things
the maintainer should know and optional follow-ups into the final report as statements.

## Done criterion

Every PR in the stack exists as a draft on GitHub, has passed its `gpt-6.3-astra` `medium` review gate (and required
spec-compliance / user-facing text reviews per `plans/.agents/executing.md` steps 8 and 11), passes applicable
validation, and satisfies the latest `## Decisions` entry, if any. Delivering the report is the executor's closing step,
not part of this goal.

## Spec compliance

Execution-time spec-compliance reviews run per `plans/.agents/executing.md`, "Executing one plan" (steps 8 and 11), and
follow-up passes follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-FT86W`, `R-DCB7K`, `R-52R0D` (`CONTRACT/durability-and-upgrades.md`): Upgrade floor raise in its own PR naming it
  in PR and changelog fragment; release procedure confirms with maintainer before release.
- `R-JPMV3`, `R-H8QAW` (`CONTRACT/durability-and-upgrades.md`): Keep historical migrations 1–41 intact.
- `R-2Q321` (`crates/farhelm-supervisor/src/service/status/INTERNALS.md`): Leave existing `old_terminal*` notification
  rows intact as history.
- `R-BPV4V`, `R-ST22X` (`crates/farhelm-supervisor/src/store/CONTRACT.md`): Schema 42 is atomic, DB-only, and one-way.
- `R-HECB1`, `R-JS9B1`, `R-5V0X2` (`CONTRACT/durability-and-upgrades.md`), `R-GHG95`, `R-BHMV9`, `R-62WE3`
  (`crates/farhelm-proto/CONTRACT.md`): No protocol version bump (`PROTOCOL_VERSION` stays `107`).
- `R-HSF8C`, `R-FBJMY`, `R-VQ08N`, `R-FBGS0`, `R-J3J0B`: Empty `terminal_address` means unconfirmed; pending keyed
  create retries must never take over an already-launched `'tmux'` session or launch a duplicate agent after schema 42.
- `R-SQ4MM`, `R-JWRWJ`, `R-C7QWK`: Bracketed pastes and Shift+Enter never start the silent-hook timer.
- `R-D454N`, `R-SQK2W`, `R-YSYHS`, `R-0QARV`, `R-KEMQY`, `R-3EAYV`, `R-2CNX9`: Strip outer `TMUX` / `TMUX_PANE` /
  `TMUX_TMPDIR`; never require or look for tmux.
- `R-WYGMZ`, `R-TC54G`, `R-XEDC6`, `R-XV11R` (`CONTRACT/process-cleanup.md`): Preserve user-run stock tmux behavior and
  its e2e test.
- `R-VYRDE`, `R-A2BX8`, `R-V6CP2`, `R-6W088`, `R-AY60M`, `crates/terminal-host/SPEC.md`: Keep running-sessions and
  terminal-host compatibility surfaces intact.
- `R-5E7BP`, `R-KFY6N`, `R-T6BVF`, `R-F5RFS`, `R-XFK4F`, `R-DKVDX`, `R-7CJSB`, `R-K532M`, `R-G5B1P`, `R-2S9FC`,
  `R-JG3W4`, `R-GR876`, `R-FPR86`, `R-KTTYS`, `R-QS055`, `R-D9RM5`, `R-69HF6`, `R-VFTYR`: Keep provisioning below-floor,
  schema-fence, and uninstall contracts intact.
- `R-B2P89`, `R-DPG2Z`, `R-E48FV`, `R-CMWTJ`, `R-MC7MN`, `R-755GB`, `R-KDMAC`, `R-GD5AH` (`CONTRACT/install-local.md`):
  Keep dynamic floor enforcement, exit-76 refusal, `HANDOFF_FLOOR` (`0.31.1`), user-data preservation on `>= 0.39.0`
  updates, and update `docs/install_uninstall.md` in PR 1.
- `R-EZ49S`, `R-F6CA5`, `R-2MV73`, `R-3BARK`, `R-E5MAA`, `R-2ASCV`, `R-2DFP2` (leave `R-2DFP2` unchanged), `R-QX8WX`,
  `R-AXW72`, `R-A47QM`.
- `R-DV5XJ`, `R-B7SE2`, `R-973H7`, `R-DB6QY`, `R-7NVTN`, `R-F64VS`, `R-SMCM7`, `R-4DGJ9`, `R-AXJCJ`, `R-H8H0A`,
  `R-DRWQE`, `R-9066H`, `R-N9F0B`, `R-N3SAM`, `R-C0QKK`, `R-KH73H`, `R-KPMHA`, `R-2VW0Z`, `R-W8FW7`, `R-EEYW6`.

### Must change

_(Joined from all 3 planning spec-compliance review shards; every retired ID gets a `retired: <ID>` line in its owning
`spec-lore/**/HISTORY.md`.)_

1. **`R-Q1FGJ` (`CONTRACT/durability-and-upgrades.md`, PR 1)** — _Confirmed with maintainer_: update current floor from
   `v0.23.0` to `v0.39.0` (initially `v0.23.0`); record confirmation in `spec-lore/HISTORY.md`.
2. **`R-4R937` (`crates/farhelm-proto/CONTRACT.md`, PR 1)** — _Follows directly_: update `initially 0.23.0` / `v0.23.0`
   -> `currently 0.39.0` / `v0.39.0`.
3. **`R-X13TX` (`CONTRACT/security.md`, PR 1)** — _Follows directly_: update
   `before the v0.23.0 upgrade floor (R-Q1FGJ)` -> `before the upgrade floor (R-Q1FGJ)`.
4. **Retire `R-01CAY`, `R-NBRP6` (`CONTRACT/hosts-provisioning.md`, PR 2)** — _Follows directly_: remove bundled-tmux
   removal and shared-folder tmux rules (update lines 3, 9, 97; retire in `spec-lore/HISTORY.md`, noting the
   `PATH`-shadowing caveat on `R-01CAY`).
5. **Retire `R-XSPRK`, `R-TP5QY` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 2) and `R-J9J9M`, `R-3MZ0B`
   (`crates/farhelm-helm/src/provisioning/INTERNALS.md`, PR 2)** — _Follows directly_: retire in
   `spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md`.
6. **`R-ZD5TB` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 2)** — _Follows directly_: replace
   `Beyond R-NBRP6 (...)` with `Beyond R-5E7BP (...)`.
7. **`R-YWC78` (`CONTRACT/hosts-provisioning.md`, PR 3)** — _Follows directly_: keep summary; tighten detail to drop
   live-startup-ending phrasing.
8. **Retire `R-6A0P2`, `R-07M6A`, `R-50DKM`, `R-8B666`, `R-5CZA6`, `R-CXH62`, `R-7DM9B`, `R-XF4C5`, `R-E26TS`,
   `R-D9GZB`, `R-FHRGM`, `R-9CVRV` (`CONTRACT/durability-and-upgrades.md`, PR 3)** — _Follows directly_: retire in
   `spec-lore/HISTORY.md`; update `scope` line 3, remove/rename old-terminals heading, and update/drop
   `CONTRACT/index.md:237-244` allowances.
9. **`R-K25S1`, `R-GYJQN`, `R-4AQ0Y` (`CONTRACT/durability-and-upgrades.md`, PR 3)** — _Follows directly_: drop tmux
   from `R-GYJQN` (`host` / `agent_host`), update `R-K25S1` wording, narrow `R-4AQ0Y` to historical pre-schema-34
   migration guard (since migrations 1–41 stay).
10. **Retire `R-VBZGK` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 3)** — _Follows directly_.
11. **Retire `R-X6Y2C`, `R-P7ADY`, `R-YWV5Y`, `R-V5RB2`, `R-VVMEA` (`host_handover/CONTRACT.md`, PR 3) and `R-ABT0Q`,
    `R-MZK4K`, `R-FJ0RX`, `R-VCHS6` (`host_handover/INTERNALS.md`, PR 3)** — _Follows directly_: remove `[[owns]]` for
    `old_terminals.rs` and `e2e/old_terminals.rs`, update `summary`/`[[allowance]]`, verify `depends`.
12. **Retire `R-DJRXS`, `R-VAM0C`, `R-72YG4` (`host_launch/INTERNALS.md`, PR 3)** — _Follows directly_.
13. **Retire `R-JP0N2`, `R-9Q1JR` (`status/INTERNALS.md`, PR 3)** — _Follows directly_.
14. **Update `R-NDD3T` (`CONTRACT/session-status-row.md`), `R-WTDKM` (`CONTRACT/process-cleanup.md`), `R-12JQZ`
    (`hosts/CONTRACT.md`), `R-8570K` (`hosts/terminal/CONTRACT.md`), `R-A91E5` (`service/core/INTERNALS.md`), `R-A9FF3`
    (`farhelm-supervisor/INTERNALS.md`), `R-9071Z`, `R-D2PVJ` (`store/CONTRACT.md`), `R-E1GAQ` (`store/CONTRACT.md` —
    add qualifying parenthetical noting schema 42 settles pre-launch-kinds `Pending` reservations referencing `'tmux'`
    rows), `R-401EN`, `R-E86XX`, `R-SCDD0`, `R-VMF9S`, `R-AC917` (`store/INTERNALS.md`); retire `R-BB46B`
    (`store/INTERNALS.md` + `retired: R-BB46B` in `spec-lore/`); update non-rule intro prose in `crates/INTERNALS.md:18`
    (drop `, ending the old terminals at startup`), `CONTRACT/durability-and-upgrades.md:10`,
    `host_handover/CONTRACT.md:51`, and `host_handover/INTERNALS.md:5-6` (PR 3)** — _Follows directly_.
15. **New schema 42 migration rule (`crates/farhelm-supervisor/src/store/INTERNALS.md`, no ID minted here, PR 3)** —
    _Confirmed with maintainer_: documents `'tmux'` -> `'host'` conversion, `Pending` `create_reservations` settlement
    inside the same transaction, clearing `terminal_address`, marking live rows `Interrupted`, and preserving
    `old_terminal*` notification rows.
16. **`R-A8JR4` (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`, PR 3)** — _Follows directly_: remove the
    legacy-terminal failed-cleanup exception clause and retired citations (`R-7DM9B`, `R-XF4C5`) from summary and detail
    (and update `card.rs:595`).
17. **`R-78MJ0` (`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, PR 3 & PR 5)** — _Follows directly_: change
    `shared across old terminals` -> `shared across pending restart scope cleanups` (PR 3) and `private tmux variables`
    -> `outer tmux variables` (PR 5).
18. **`R-V41AF` (`CONTRACT/process-cleanup.md`, PR 5)** — _Confirmed with maintainer_ (2026-11-08 rule update): Current:
    `Delete also keeps the sweep when tab discovery is incomplete, including a session with no terminal and one that has been restarted at least once... Why: a restarted session keeps the sweep on Delete because an earlier release's Restart could have moved it from an old tmux terminal, leaving tabs nothing lists any more.`
    Planned: remove `and one that has been restarted at least once` and the tmux `Why:` sentence; keep
    `including a session with no terminal.`; update `enforced_by:` and record confirmation in `spec-lore/HISTORY.md`.
19. **`R-GVF5A` (`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, PR 5)** — _Follows directly_: remove the
    `agent terminal host past generation zero` clause and tmux rationale from summary and detail, keeping
    `(no agent terminal)`, and update `enforced_by:`.
20. **`R-SQ4MM` (`service/capture/CONTRACT.md`, PR 5), `R-C7QWK` (`CONTRACT/notifications-notices.md`, PR 5) &
    `enforced_by:` citations (PR 5 & PR 6)** — _Follows directly_: keep `only_a_real_enter_submits_a_line` alongside
    `grid_stream/tests.rs::a_bracketed_paste_is_wrapped_once` on `R-SQ4MM`; add `a_bracketed_paste_is_wrapped_once` to
    `R-C7QWK`; and update `enforced_by:` lines for every renamed test (`R-YSYHS`, `R-0QARV`, `R-12JQZ`, `R-VYRDE`,
    `R-8570K`, `R-FBJMY`, `R-D2PVJ`, `R-SCDD0`, `R-V41AF`, `R-HSF8C`, `R-0EVB8` in
    `crates/farhelm-supervisor/src/service/core/vendor/INTERNALS.md`, `R-T2GB1`, and all ~22 `pane` test citations in PR
    6; note `R-VWAAM` cites a `pane`-named e2e test under `crates/farhelm/` outside `crates/farhelm-supervisor/`, rename
    it too if in scope).

### Concern answers

- `R-3BX7G` (supervisor wire): No — `PROTOCOL_VERSION` stays `107`; no wire messages or framing change.
- `R-6D400` (terminal/agent host wire): No.
- `R-RDJKN` (release site/web): No (`SHARED/release-site.md` historical `SHA256SUMS` note stays).
- `R-ZM4W8` (persisted state): Yes — `SUPERVISOR_SCHEMA_VERSION` 41 -> 42 narrows `sessions.terminal_kind` `CHECK` and
  rewrites `'tmux'` -> `'host'` (after settling `Pending` reservations). Opened `CONTRACT/durability-and-upgrades.md`
  and `crates/farhelm-supervisor/src/store/{CONTRACT,INTERNALS}.md`.
- `R-QMPWJ` (running sessions): Yes — `UPGRADE_FLOOR` moves to `0.39.0` and `old_terminals` startup shutdown is removed;
  `>= 0.39.0` sessions already run in terminal hosts or agent hosts. Opened `CONTRACT/durability-and-upgrades.md` and
  `SHARED/running-sessions.md`.
- `R-C5698` (installer/updater layout): Yes — `UPGRADE_FLOOR` is enforced by installer/updater (`R-JJ8B8`, `R-G8EEG`),
  and `RemoveBundledTmux` leaves Linux Add/Update plans. Opened `CONTRACT/hosts-provisioning.md`,
  `CONTRACT/install-local.md`, and `CONTRACT/durability-and-upgrades.md`.
- Older/newer wire/persisted format or snapshot fixtures: Yes (DB schema 41 -> 42; no wire change).
- Restart survival: Yes (sessions from `< 0.39.0` in tmux are no longer migrated; `>= 0.39.0` unchanged).
- Installer/updater/Mac bundle/release site: Yes (floor enforcement, Linux Add/Update step removed,
  `.github/dist-build-setup.yml` comment + `dist generate`).
- CLI surface / agent terminal: No.
- Outbound connection, credential flow, trust decision, or destructive action: Yes — Delete's extra process scan for
  restarted sessions (`generation > 0`) is removed (`R-V41AF`, confirmed with maintainer); schema 42 preserves session
  history by rewriting `'tmux'` -> `'host'` (non-destructive). Opened `CONTRACT/process-cleanup.md`.
- Per-harness or per-provider branch outside `AGENTS.md` maps: No.

## Release note

**Updating now requires Farhelm v0.39.0 or later.** If you are on an older release, step through v0.39.0 first with
`curl -fsSL https://get.farhelm.io/install.sh | FARHELM_VERSION=0.39.0 sh` and then update normally, or stop your local
sessions, quit Farhelm, run `farhelm uninstall`, and reinstall with `curl -fsSL https://get.farhelm.io/install.sh | sh`
(your data stays on disk).
