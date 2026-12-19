# P0 trial override launch races the updater startup log because the reused supervisor satisfies wait_running immediately

Reviewed commit: 9236782a9d43bff28bef935e336314d2cd6887aa

## TLDR

Running `~/trial/override` during a stable P0 trial rehearsal (`p0-updater-upgrade`) can spuriously fail with
`STOP - override failed (missing override startup announcement)` and abort the pair, because the reused detached
supervisor lets `wait_running()` return before the newly launched desktop app finishes `login_path::lookup` and logs the
override startup line.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### trial override launch races updater startup log because reused supervisor satisfies wait_running immediately

Reviewer record `mac-vm-test-p0-and-brick/f1` (finding, log line 8); location:
`releasing/mac-vm-test/trial_guest.py:124-132`.

- Reviewed commit: `9236782a9d43bff28bef935e336314d2cd6887aa`
- Suggested bucket: other (harm is confined to maintainer P0 trial rehearsal tooling, though it directly aborts
  `p0-updater-upgrade` runs; would move to `high` only if maintainer tooling breakage is bucketed as high).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In `releasing/mac-vm-test/trial_guest.py:124-132`, `observe()` for `action == 'override'` calls
`ops.perform('launch_override')` and immediately calls `ops.perform('update_logs')` once with no polling or wait:

- `ops.perform('launch_override')` (`releasing/mac-vm-test/guest_operations.py:734-777`) launches `Farhelm.app` with
  `/usr/bin/open -n --stdout launch-2.stdout --stderr launch-2.stderr --env FARHELM_DESKTOP_UPDATE_LATEST=...` and then
  calls `wait_running(self, previous, label='launch')` (`guest_ui.py:22-41`).
- `wait_running()` checks only `observed['desktop_running'] and observed['running_versions'] == [expected]`. By
  `R-SY6RS`, quitting Farhelm before `~/trial/override` left the previous detached local supervisor running with its
  `desktop-supervisor.json` record still intact. `Operations.version()` (`guest_operations.py:507-550`, with
  `recorded_supervisor()`/`started_at()` at `604-631`) reads that existing supervisor record as soon as
  `farhelm-desktop` appears in `ps`.
- As a result, `wait_running()` returns as soon as the new `farhelm-desktop` PID appears in `ps`, while
  `farhelm-desktop` is still executing `login_path::lookup` (which runs an interactive login shell, up to 5 s) and
  `DesktopBootstrap::start()` in `crates/farhelm-desktop/src/lib.rs:195-242` — well before `updater::start()` runs at
  `crates/farhelm-desktop/src/lib.rs:292` and emits `updater: FARHELM_DESKTOP_UPDATE_LATEST override is active`
  (`crates/farhelm-desktop/src/updater.rs:390`).
- Because `observe('override')` reads `update_logs` once immediately and `trial_commands.py:gate()` (`lines 170-183`)
  only retries `action == 'remote'`, reading an empty or partial stderr file immediately raises
  `RuntimeError('missing override startup announcement')`, records `ok: False` in `sequence.json`, and permanently stops
  the pair (no retry is allowed by `advance()`).

How to verify: Inspect `crates/farhelm-desktop/src/lib.rs:195-292`, `crates/farhelm-desktop/src/updater.rs:390`,
`guest_operations.py:507-550,604-631,734-777`, `guest_ui.py:22-41`, and `trial_guest.py:124-132`; or run
`~/trial/override` in a Mac VM where `login_path::lookup` takes longer than one 250ms `wait_running` poll.

Fix: Poll `ops.perform('update_logs')` with a bounded deadline (e.g., 15–30s) inside `observe('override')` (or inside
`gate()` for `override`) until the override startup announcement appears or the launched desktop PID exits.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `mac-vm-test-p0-and-brick/f1` (finding), group `mac-vm-test-p0-and-brick`, findings log line 8
