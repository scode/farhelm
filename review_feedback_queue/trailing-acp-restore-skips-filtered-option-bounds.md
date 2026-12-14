# AcpDriver::restore skips option bounds checks for filtered-out approving options when details is None

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd

## TLDR

When restoring a checkpoint whose permission request has no details, Farhelm skips bounds validation on approving
options it filters out, allowing oversized option data to be carried forward into newly written format-3 checkpoints.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### AcpDriver::restore skips option count, label, id, and byte-budget checks for filtered-out approving options when details is None

Reviewer record `perm-whole-action/f5` (finding, log line 20); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:1117`.

Revision (Turn 3): added cross-group verification for `perm-replay-restart` Q2 confirming that re-checkpointing after
`3702ae5e`'s `explain_unkept` carries the unvalidated oversized approving options verbatim into a format-3 checkpoint.
Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd (confirmed unchanged at HEAD
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: other (hardening gap in untrusted checkpoint restore under
R-HADPJ/R-PS4ZX: requires a corrupt or hostile checkpoint blob on the same Unix account, where R-0T985 treats
same-account processes as trusted; does not allow approving an unkept request, only lets oversized/unvalidated hidden
options bypass restore bounds and bloat subsequent checkpoints) Confidence: confirmed (direct source inspection of
`AcpDriver::restore` at `acp.rs:1117-1142`, `on_restored` at `acp.rs:3587-3602`, `save` at `acp.rs:3680-3682`,
`permission_request` at `acp.rs:3862-3890`, and `Core::from_checkpoint` at `runtime.rs:636-641`) proposed_drop: none
possible_cover: none Caveats: Only reachable with a corrupt or crafted checkpoint blob containing a `PermissionWait`
with `details` absent (`None`), at least one refusing option (`reject_once`/`reject_always`), and excessive or malformed
approving options. TLDR: When restoring a checkpoint whose pending permission request has no saved details (format 1/2
or older format 3) and at least one refuse option, the supervisor validates and sizes only the filtered refusing
options, leaving the hidden approving options unbounded in count and size inside checkpoint state and re-writing them
into format-3 checkpoints. Details: In `crates/farhelm-supervisor/src/direct_agent/acp.rs:1117-1142`,
`AcpDriver::restore` checks `permission_bytes(wait)` against `MAX_PENDING_PERMISSION_BYTES` and runs
`DirectAgentOutput::PermissionRequested(permission_request(wait)).validate()`. Because commit `a841ca62` changed
`permission_request(wait)` (`acp.rs:3862-3890`) to filter out approving options when `wait.details.is_none()` and any
refusing option exists (`refusal_only == true`), every approving option in `wait.options` is omitted from both
`permission_bytes(wait)` and `PermissionRequest::validate()`. The subsequent loop (`acp.rs:1134-1141`) checks only
`fits_agent_id(&option.acp_id) && fits_agent_id(&option.kind)`—never `wait.options.len() <= DIRECT_AGENT_MAX_LIST`,
`option.id`, `option.label.len() <= DIRECT_AGENT_MAX_LABEL_BYTES`, or the serialized byte size of `wait.options`. Yet
`wait.options` is retained intact in `self.state.permissions`.

Cross-group verification (`perm-replay-restart` Q2): immediately after `restore`, `Core::from_checkpoint`
(`runtime.rs:637-641`) calls `core.driver.on_restored(&mut out)`. With `explain_unkept == true` (format 1/2),
`on_restored` (`acp.rs:3591-3601`) emits `unkept_request_notice(refusable)` and sets `core.dirty = true`, without
pruning or mutating `wait.options`. When the runtime next checkpoints, `AcpDriver::save()` (`acp.rs:3681`) serializes
`self.state` verbatim as a format-3 checkpoint—carrying every unvalidated, oversized approving option forward into
format 3 (where subsequent format-3 restores accept them again because `wait.details` is still `None`), or pushing the
re-encoded checkpoint past `CHECKPOINT_BUDGET` (12 MiB) / `MAX_CHECKPOINT` (16 MiB).

How to verify: In `crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs`, take a format-2 mid-turn blob (with
`reject_once` option `o1`), add 600 `allow_once` options (or one `allow_once` option with a 300 KiB `label`), call
`AcpDriver::restore`, run `on_restored`, and call `save()`: observe restore succeeds and `save()` retains all oversized
approving options in format 3.

Fix: In `AcpDriver::restore`, validate all `wait.options` before filtering (checking
`wait.options.len() <= DIRECT_AGENT_MAX_LIST`, each option's `id` via `fits_stream_id`, each `label` length
`<= DIRECT_AGENT_MAX_LABEL_BYTES`, and raw `wait` encoded size against `MAX_PENDING_PERMISSION_BYTES`), preserving the
exact refusal wording (`"can only be refused"`) for stale viewers sending an approving option ID.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-whole-action/f5` (finding), group `perm-whole-action`, findings log line 20
