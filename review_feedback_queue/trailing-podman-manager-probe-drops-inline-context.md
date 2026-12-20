# Podman user-manager probe timeout or spawn failure drops prerequisite context in GUI inline reason

Reviewed commit: 051df9f14cd93d81de3fdc26bc7ea609834e357d

## TLDR

When a Podman host probe times out, overflows a pipe, or fails to spawn while reading the systemd user manager
environment, the compact reason shown in Settings / Recipes drops "could not read the systemd user manager environment"
and displays only a bare command or timeout error with no indication of which probe step failed.

## Details

Bucket: `other` (missing step context in GUI inline probe reason; no security or data-loss impact). From the trailing
review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `manager_read_failure` leaves `CommandFailure.inline` untouched

Reviewer record `diagnostics-ssh-and-podman/f2` (finding, log line 5); location:
`crates/farhelm-helm/src/environment/podman_probe.rs:1917-1955`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `051df9f14cd93d81de3fdc26bc7ea609834e357d`,
  `#5762`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `crates/farhelm-helm/src/environment/podman_probe.rs`:

- Every other probe prerequisite runs through `run()` (lines 1733–1760), which catches `commands.observe(...)` failures,
  reads `command.inline()`, and replaces it with `format!("{reason} — {}", shown_failure(&cause).replace('\n', " "))`
  via `.with_inline(inline)`.
- `read_manager()` (lines 1934–1962), called by `read_proxy()` during `probe_inner()`, calls
  `commands.observe(route, argv, timeout, Check::Probe, None)` directly and maps errors through `manager_read_failure`
  (lines 1917–1927).
- When `SystemPlaceCommands::execute()` (lines 696–711, 734–737, 765–780) fails on spawn, timeout, or drain error,
  `failed(...)` sets `CommandFailure.inline` to the bare transport/spawn string (such as
  `"container host command timed out"` or `"could not start the container host command: ..."`).
- `manager_read_failure()` calls `check_failure(reason, error.downcast_ref::<CommandFailure>().cloned())`, which updates
  `public` and appends `reason` to `detail`, but leaves `CommandFailure.inline` unchanged.
- `PodmanPlaces::view_for(row, ProbeAudience::Desktop)` (lines 1053–1057) then returns that raw `inline` string verbatim
  instead of prefixing `MANAGER_UNREADABLE`, hiding which check failed (and if any non-`SystemPlaceCommands` error ever
  attached an unredacted `inline` on a `CommandFailure`, `manager_read_failure` would preserve it rather than resetting
  it).

Fix: in `manager_read_failure` (or `read_manager` when `identity.is_none()`), clear `inline` on `SessionLimitRefusal` /
`CONTAINER_PLACE_UNVERIFIED` and format `format!("{MANAGER_UNREADABLE} — ...", ...)` from the safe `public` cause for
transport/spawn failures to match `run()`, and add a test covering a `systemctl --user show-environment` spawn or
timeout failure.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `diagnostics-ssh-and-podman/f2` (finding), group `diagnostics-ssh-and-podman`, findings log line 5
