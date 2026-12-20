# `cleanup_temporary_failure` drops `BackendFailure::safe_refusal` when SSH session limit also fails cleanup

Reviewed commit: eb972444a4d65b21956919895e9de0c16b50c8ad

## TLDR

When uploading credentials, agent settings, or container proxy settings fails because a container host's SSH session
limit is full and the immediate temporary-file cleanup also fails over the same saturated connection, Farhelm loses the
SSH session-limit diagnosis and falls back to a generic upload error.

## Details

Bucket: `other` (lost SSH session-limit diagnosis on credential/settings/proxy upload failure; no security or data-loss
impact). From the trailing review of
`0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `cleanup_temporary_failure` constructs `BackendFailure::new` with `safe_refusal: None`

Reviewer record `diagnostics-ssh-and-podman/f3` (finding, log line 6); location:
`crates/farhelm-helm/src/provisioning/backend.rs:1756-1769`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `eb972444a4d65b21956919895e9de0c16b50c8ad`,
  `#5758`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `crates/farhelm-helm/src/provisioning/backend.rs`:

- `install_file` (line 1572), `upload_source`, and `install_uploaded_source` delegate failed-upload cleanup to
  `cleanup_temporary_failure` (lines 1756–1769). Commit `eb972444a4d65b21956919895e9de0c16b50c8ad` unified
  `install_file` onto `cleanup_temporary_failure` and added `BackendFailure::install_refused` so `DESTINATION_CHANGED`
  and `NOT_REGULAR` survive a failed cleanup.
- However, `cleanup_temporary_failure` constructs the combined error via `BackendFailure::new(...)`, which sets
  `safe_refusal: None` even when `primary.safe_refusal` was `Some(SessionLimitRefusal)`.
- When the container host's SSH master is already at `MaxSessions` and `primary` fails with `SessionLimitRefusal`, the
  immediate follow-up `self.remove_owned_file(target, temporary)` over the same SSH master is likely to fail too.
- Dropping `safe_refusal` causes:
  1. `BackendFailure::redacted_reason` (lines 422–428), used by `credential_delivery.rs` (`sync_file`, `merge_settings`)
     and `podman.rs` (`proxies`), to return the generic fallback string instead of the SSH session-limit refusal
     required by `R-3WMEJ`.
  2. `BackendFailure::rendered` (lines 433–448) to omit `" (SSH exit status 255)"` on non-secret installs.

Fix: preserve `safe_refusal: primary.safe_refusal` (with `incomplete_stderr: false`, since stderr was already combined
with `cleanup.rendered()`) when building the combined `BackendFailure` in `cleanup_temporary_failure`, and confirm
`redacted_reason` returns the safe local refusal text without leaking stderr.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `diagnostics-ssh-and-podman/f3` (finding), group `diagnostics-ssh-and-podman`, findings log line 6
