# AttemptOutcome::Stopped spawns automatic start after release_shared_connections await without re-checking nudge or incarnation

Reviewed commit: eb65f30ac97ace103892d916d4adaabb1ef9858b

## TLDR

If releasing shared SSH connections for a stopped Podman container host hangs long enough for a manual Resume and
Suspend to overtake the host actor, the actor can still launch an automatic start afterward without checking whether the
host's state changed during the await, potentially unpausing a paused container. (Unverified end-to-end; surfaced as a
side lead during the independent drop check after the owning review group closed.)

## Details

Bucket: `other`. Surfaced as a side lead during the independent drop check consultation (`check-3-coverage-and-filter`,
`DR6`, session `f8cc2f07-915b-49ec-b693-94d40abb3c73`, `gemini-4-neon` at high effort) for the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`). Recorded with its uncertainty per `review_feedback_queue/.agents/recording.md`,
"Independent drop check", because the owning primary review group (`host-provisioning-core`) had already closed before
the drop check ran. Source analysis only.

Confidence: likely (verified in source at `crates/farhelm-helm/src/manager.rs:5072-5104` that
`change_with_manager(..., host, true)` spawns without checking `taken_nudge` or `incarnation` after
`release_shared_connections(&row).await`; unverified whether `release_shared_connections` can block long enough in
practice—past `HOLD_PARK_TIMEOUT` (15s)—for a user-initiated Resume followed by Suspend to complete before the await
returns). Suggested bucket: other. proposed_drop: none. possible_cover: none.

In `crates/farhelm-helm/src/manager.rs:5072-5104` (`HostActor::run`, `AttemptOutcome::Stopped` arm):

1. On first entry into `AttemptOutcome::Stopped`, line 5074 awaits
   `self.transport.release_shared_connections(&row).await`.
2. After that await completes, lines 5094-5104 check `!stopped.attempted && gate` and spawn
   `crate::environment::lifecycle::change_with_manager(&manager, host, true)` without checking `taken_nudge(&mut nudge)`
   or whether `self.status.borrow().incarnation` changed while `release_shared_connections` was awaiting.
3. If `release_shared_connections` blocked long enough for the host's hold to time out (`HOLD_PARK_TIMEOUT = 15s`) and
   for a Podman container to be manually resumed and then suspended (`paused`) before line 5074 returned, the stale arm
   would still spawn `change_with_manager(..., host, true)` (`resume = true`). In
   `crates/farhelm-helm/src/environment/podman.rs:1786`, `resume = true` maps `"paused"` to `"unpause"`, which would
   unpause the paused container.

How to verify: Inspect `crates/farhelm-helm/src/manager.rs:5072-5104` alongside
`crates/farhelm-helm/src/environment/podman.rs:1786` and determine whether `release_shared_connections` can stall across
a 15-second hold timeout.

Fix: Before calling `set_state` and spawning `change_with_manager` after `release_shared_connections(&row).await` at
`manager.rs:5074`, check `taken_nudge(&mut nudge)` and `incarnation` (matching `overtaken_refusal`) and restart the
actor loop if the attempt was already overtaken.

### Provenance

Side lead reported by independent drop-check consultant `check-3-coverage-and-filter` (session
`f8cc2f07-915b-49ec-b693-94d40abb3c73`) while verifying `DR6` during trailing review run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`.
