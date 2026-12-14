# close_if() builds ClosingReading without the retained published CoreStatus after drop_core_and_viewers(), bypassing run_id agreement in stopped_direct_refusal()

Reviewed commit: 1021b1e0da3ff55d59fa76eaf9d3d8b77d05a1dc

## TLDR

If a direct agent's host becomes permanently unreadable during a Restart's pre-stop settle and belongs to a different
run than the one previously shown, Restart's refusal can omit the warning that Delete is blocked on an Error row because
the failed run cannot be identified.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### close_if() builds ClosingReading without the retained published CoreStatus after drop_core_and_viewers(), bypassing run_id agreement in stopped_direct_refusal()

Reviewer record `direct-agent-runtime-sync/f4` (finding, log line 11); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2715-2728`.

Reviewed commit: 1021b1e0da3ff55d59fa76eaf9d3d8b77d05a1dc Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: If a direct agent's host becomes permanently unreadable during a Restart's pre-stop
settle and belongs to a different run than the one previously shown, Restart's refusal can omit the warning that Delete
is blocked on an Error row because the failed run cannot be identified. Details: At
`eb65f30ac97ace103892d916d4adaabb1ef9858b` (commit `1021b1e0da3ff55d59fa76eaf9d3d8b77d05a1dc`, #5545):

1. On `Ended::Unusable`, `run()` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:3035-3043`) intentionally
   retains `shared.status.core` (the last `CoreStatus`, holding `run_id`, `exit`, `error`, and `yolo_latched`) while
   calling `drop_core_and_viewers(&shared)`, which sets `state.core = None` (`runtime.rs:3088-3096`).
2. `DirectStatus::run_id()` (`runtime.rs:2126-2137`) relies on `self.core` to enforce `R-KMFRF` ("A reconnect that
   retains an earlier core can use the identity only if both agree"):
   `if core.is_none_or(|core| core.run_id == run_id) => run_id`. When a reconnect after retaining run A
   (`core.run_id == Some(A)`) encounters a permanent checkpoint refusal on a host carrying another adoptable
   generation's tag (`run_id == Some(B)`, `B != A`), `handle.status().run_id()` returns `None`.
3. However, `DirectAgentHandle::close_if()` (`runtime.rs:2715-2728`) constructs `ClosingReading.status.core` solely from
   `state.core.as_ref().map(Core::status)` without falling back to `shared.status.borrow().core` when `state.core` has
   been dropped. Once `drop_core_and_viewers()` runs during Restart's `settle_earlier_agent_hosts()` wait,
   `reading.status.core` is `None`, so `reading.status.run_id()` evaluates `core.is_none_or(...)` as `true` and returns
   `Some(B)` even though `handle.status().run_id()` and `ListSessions` return `None`.
4. `restart_close_refusal()` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:945-953`) passes
   `&reading.status` to `direct_restart_may_stop()` -> `stopped_direct_refusal()` (`direct_agents.rs:679-683`), which
   checks `status.run_id().is_none()` to decide whether to append
   `". If the session shows Error, deletion is blocked because the failed run can't be identified"` (`INTERNALS.md`,
   R-BQ832). Because `reading.status.run_id()` spuriously returns `Some(B)`, the refusal omits that caveat.
5. Fix: in `DirectAgentHandle::close_if()`, read `let published = self.shared.status.borrow().clone();` and build
   `status.core` as `state.core.as_ref().map(Core::status).or(published.core)`. Verify with a unit test where
   `shared.status` has `Link::Unavailable { stopped: Some(Stopped::NewerCheckpoint), run_id: Some(B) }` with retained
   `core.run_id = Some(A)` and `state.core = None` (after `drop_core_and_viewers`), asserting `close_if` returns a
   `ClosingReading` whose `status.run_id()` is `None`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-sync/f4` (finding), group `direct-agent-runtime-sync`, findings log line 11
