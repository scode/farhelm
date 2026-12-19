# Stale conversation report files on terminal-less sessions cause a permanent 10 Hz supervisor spin loop and block bulk Replace

Reviewed commit: b520b5f0d805032a909bb2e4e4febeae990cfaae

## TLDR

If a session whose terminal is permanently gone (such as an interrupted or exited session after a reboot, a killed
terminal host, or an old tmux session migrated by schema 42) has an un-drained conversation report file on disk, the
supervisor enters a permanent ~10 Hz background loop renaming, reading, hard-linking, and unlinking that file and
querying SQLite forever, and bulk Restart/Replace permanently refuses to replace that session.

## Details

Bucket: `high`. Borderline `high`/`other` — placed in `high` under the unattended bucketing rule because, once triggered
(a stale report file left on disk across a reboot, terminal-host death, or schema-42 tmux migration), a long-lived
background supervisor spins at ~10 Hz renaming/reading/SQLite-querying/re-linking forever and permanently refuses bulk
Replace for that session. Triage can move it to `other` if it judges the trigger rare enough relative to single-session
Replace remaining a workaround. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Stale conversation report files on terminal-less Interrupted/Exited sessions (including schema-42 migrated tmux rows) cause a permanent 10 Hz supervisor spin loop and permanently block bulk Replace

Reviewer record `tmux-startup-and-process-cleanup/l3` (finding, log line 9); location:
`crates/farhelm-supervisor/src/service/core.rs:17454-17471`.

- Reviewed commit:
  `9236782a9d43bff28bef935e336314d2cd6887aa (regressed for migrated tmux rows in b520b5f0d805032a909bb2e4e4febeae990cfaae)`
- Suggested bucket: high (borderline high vs other; a rare trigger — stale report file left on disk across reboot, host
  death, or schema-42 upgrade — causes a persistent 10 Hz filesystem-mutation + SQLite spin loop in a long-lived
  background daemon on an otherwise idle machine plus a permanent bulk-Replace refusal on that session; no data loss or
  security impact, so not highest).
- Confidence: confirmed (source analysis).
- `proposed_drop`: none
- `possible_cover`: none

- Before commit b520b5f0d805032a909bb2e4e4febeae990cfaae (#5694), `Supervisor::owned_terminal_anchor`
  (`crates/farhelm-supervisor/src/service/core.rs:17425-17439`) returned `ErrorKind::Conflict` for `TerminalKind::Tmux`,
  which caused `Supervisor::judge_report_file` (`crates/farhelm-supervisor/src/service/report_files.rs:287-299`) to
  return `Disposition::Settled` and delete any leftover report file on disk.
- After #5694, schema 42 (`crates/farhelm-supervisor/src/store.rs:2885-2920`) rewrites every `tmux` row to
  `TerminalKind::Host` with an empty `terminal_address` and `LastOutcome::Interrupted` (or keeps `Exited`) without
  removing `<state_dir>/hook-reports/<id>/`, and `owned_terminal_anchor` delegates all `TerminalKind::Host` rows to
  `host_agent_anchor` (`core.rs:17454-17471`). The same state also arises for any ordinary `TerminalKind::Host` session
  whose hook dropped a report file while the supervisor was stopped (`R-D1NGW`) before a host reboot or terminal host
  death.
- In `host_agent_anchor` (`core.rs:17454-17471`), when `entry` is published at `entry.generation == row.generation` with
  `entry.terminal == None` (the permanent terminal-less state — unreadable hosts instead hold `Some(HostTerminal)` with
  `anchor() == None`), line 17470 returns `Err(not_yet())` with `ErrorKind::Internal`.
- In `Supervisor::judge_report_file` (`report_files.rs:287-299`), `ErrorKind::Internal` returns `Disposition::Retry`
  (whereas `ErrorKind::Conflict` and `ErrorKind::InvalidRequest` return `Disposition::Settled` and delete the taken
  file). `drain_session_dir` (`report_files.rs:540-547`) then calls `put_back` (`report_files.rs:582-592`), which
  hard-links the `.taken-*` file back into the slot and unlinks the `.taken-*` file.
- Verified consequences at `9236782a9d43bff28bef935e336314d2cd6887aa` (source analysis):
  1. **Permanent 10 Hz disk/SQLite spin loop in `report_watch`**:
     `crates/farhelm-supervisor/src/service/report_watch.rs:117-134` wakes `pending.notify_one()` on every non-Access
     filesystem event inside `<state_dir>/hook-reports/` (specifically noting at lines 18-20: "Retried reports are
     linked back into place, producing another event. This floor prevents an unavailable store or terminal from creating
     a tight retry loop", with `DRAIN_GAP = Duration::from_millis(100)`). Because `drain_session_dir` renames,
     hard-links, and unlinks the file on every `Disposition::Retry` pass, it re-arms `pending` on every iteration,
     causing `report_watch` (lines 238-246) to spin at ~10 Hz indefinitely (listing `hook-reports/`, renaming the file,
     spawning a blocking JSON read, querying SQLite `store.session(id)`, failing with `Internal`, hard-linking back,
     unlinking) until the session is deleted or restarted.
  2. **Permanent refusal of bulk Replace for the affected session**: `Supervisor::check_bulk_replace`
     (`core.rs:14525-14540`, called from create at `core.rs:9522` and delete at `handlers.rs:1417`) calls
     `self.drain_before_bulk_replace(entry)` (`report_files.rs:114-129`), which refuses with `ErrorKind::Conflict`
     whenever `drain_session_dir` returns `Disposition::Retry`. Bulk Restart/Replace thus permanently fails for that
     session (other sessions in a batch still proceed per `R-87FAP`, and single-session Replace from the row menu
     remains a workaround).
- Spec check: `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` (`R-ARERC`) describes the current mechanism
  ("a missing or unavailable terminal or child anchor gives the retryable `Internal` result") without accepting an
  infinite 10 Hz spin or permanent bulk-Replace block, while `R-TN3Y6` specifies waiting only while the session's entry
  is not yet published.
- How to verify: Plant a valid hook report file in `<state_dir>/hook-reports/<id>/latest.json` for a published
  `TerminalKind::Host` session with `entry.terminal == None` and `outcome == LastOutcome::Interrupted` or
  `LastOutcome::Exited` (with no pending create reservation), start `report_watch` or run `apply_report_files` /
  `check_bulk_replace`, and observe the report file continuously renamed/re-linked every 100 ms and `check_bulk_replace`
  returning `ErrorKind::Conflict`.
- Fix: In `host_agent_anchor` (or `owned_terminal_anchor`), distinguish a permanently terminal-less published entry
  (`entry.generation == row.generation && entry.terminal.is_none()` when no pending create can still launch this
  generation, e.g., `LastOutcome::Exited`, or `Interrupted`/`Error` with no pending reservation) from the
  pre-publication gap (`entry.is_none()`, `entry.generation != row.generation`, or a pending create retry) and
  unreadable hosts (`Some(host)` with `host.anchor().is_none()`). Return `ErrorKind::Conflict` for permanently
  terminal-less entries so stale reports are settled and deleted cleanly, and update `R-ARERC` accordingly.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tmux-startup-and-process-cleanup/l3` (finding), group `tmux-startup-and-process-cleanup`, findings log line 9
