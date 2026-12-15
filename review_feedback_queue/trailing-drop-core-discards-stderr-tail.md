# drop_core_and_viewers() discards stderr_tail so never-started launch errors lose their stderr excerpt if the host goes away or becomes unusable before classification

Reviewed commit: 1021b1e0da3ff55d59fa76eaf9d3d8b77d05a1dc

## TLDR

If a direct agent's host disappears or becomes unreadable after the agent fails to start and its exit has already been
observed, Farhelm drops the buffered error output before the launch-error classifier reads it, leaving the durable
launch error without the agent's last stderr lines.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### drop_core_and_viewers() discards stderr_tail so never-started launch errors lose their stderr excerpt if the host goes away or becomes unusable before classification

Reviewer record `direct-agent-runtime-sync/f3` (finding, log line 3); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:3088-3096`.

Reviewed commit: 1021b1e0da3ff55d59fa76eaf9d3d8b77d05a1dc, 003b5dbfff6bf7202bdfe62cfbc71a4f0a227a5c Suggested bucket:
other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: If a direct agent's host disappears or
becomes unreadable after the agent fails to start and its exit has already been observed, Farhelm drops the buffered
error output before the launch-error classifier reads it, leaving the durable launch error without the agent's last
stderr lines. Details: At `eb65f30ac97ace103892d916d4adaabb1ef9858b` (commits `1021b1e0da3ff55d59fa76eaf9d3d8b77d05a1dc`
#5545 and `003b5dbfff6bf7202bdfe62cfbc71a4f0a227a5c` #5547):

1. `drop_core_and_viewers()` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:3088-3096`), called on
   `Ended::Gone` (`runtime.rs:3018`) and `Ended::Unusable` (`runtime.rs:3043`), preserves `state.continues_none` before
   setting `state.core = None`, while `shared.status` keeps `status.core` (preserving `exit`, `error`, and
   `yolo_latched`).
2. However, `DirectAgentHandle::stderr_tail_text()` (`runtime.rs:2514-2524`) reads `state.core.as_ref()?.stderr_tail`
   directly and returns `None` once `state.core` has been dropped.
3. When a direct-agent launch fails before the shim consumes the launch spec (e.g., a wrapper failure), the runtime
   observes `Exited` (setting `status.core.exit = Some(...)` and populating `core.stderr_tail`). If the agent host then
   goes away (`Ended::Gone`) or becomes unusable (`Ended::Unusable`) before the background observer
   (`crates/farhelm-supervisor/src/service/status.rs:841-857`) or an already-dead Stop
   (`crates/farhelm-supervisor/src/service/handlers.rs:1126-1140`) classifies the launch error,
   `entry.agent_exit_processed()` (`crates/farhelm-supervisor/src/service/core.rs:4705-4713`) still returns `true` (via
   `status.core.exit`) and `direct_evidence()` (`service/status.rs:153-158`) still reports `Owned { dead: true, .. }`,
   so `append_launch_excerpt()` (`crates/farhelm-supervisor/src/service/launch_artifacts.rs:76-90`) runs — but
   `direct.stderr_tail_text()` returns `None`, omitting the `; last agent error output: ...` excerpt required by
   `R-NB4RF` (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`) even though the runtime had already captured
   it.
4. Fix: in `drop_core_and_viewers()`, preserve the bounded `stderr_tail` (or its already-joined `Option<String>`, max
   512 B * `MAX_STDERR_TAIL`) on `SharedState` alongside `continues_none` so `stderr_tail_text()` falls back to it after
   `state.core` is dropped. Verify with a unit test mirroring
   `a_dropped_core_still_says_its_agent_continues_no_conversation` that calls `drop_core_and_viewers` on a core with
   stderr lines and asserts `stderr_tail_text()` still returns them.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-sync/f3` (finding), group `direct-agent-runtime-sync`, findings log line 3
