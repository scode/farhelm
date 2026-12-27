# Overlapping operations can wait through multiple 15-second systemd probes and receive a different result

Reviewed commit: f6b3845add83099fc9a008b9902bf04a5eeb5dae

## TLDR

A Delete or Restart waiting for another action’s systemd check can get stuck behind repeated checks instead of receiving
the first answer.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-1/l2` at `crates/farhelm-supervisor/src/scope.rs:981`.

Source only. crates/farhelm-supervisor/src/scope.rs:965-990,1001-12. A publishes Unusable waking B. Before B is polled,
a fresh Restart C on a different session (service/core.rs:13980,16364 and scope.rs:914) replaces Unusable with Probing.
B sees answered_since but Probing bypasses both checks and waits again.

Correction: Deletes share directory admission, so use independent Restarts for the overtaking caller at range end.
Delete itself checks at service/teardown.rs:554. Repeatable, also with timeouts and fresh starts since #6098
(scope.rs:913-918). Violates R-YR8KD sharing and the one probe bound described at :908-911. Verify by tracing three
callers with the second probe held. Existing two-caller test lacks the overtaking caller. Give each probe a shared
result retained by its waiters, retry only on cancellation.

Suggested bucket: other, extra waits on broken hosts.

Confidence: confirmed by source.

Possible cover: R-EMX7P accepts queuing but R-YR8KD specifically requires sharing.

Proposed drop: none.

Synthesis: same cause as systemd-2/l8. Consolidate as one issue. #6097 introduced the shared-answer counter, #6098
enabled immediate timeout retries on Restart, and d448a7cae412f4741d850f048d588a223e6693bd extended that case to tabs
and creates. Use three Restarts on different sessions for the timeout sequence, since directory admission ends at
core.rs:13624 before checking the manager.

### systemd-2/l8 — Overlapping opens can wait through multiple 15-second probes after a timeout

`crates/farhelm-supervisor/src/scope.rs:981`

Commit `d448a7cae412f4741d850f048d588a223e6693bd`

Opening a terminal on a broken host can keep waiting for later requests instead of reporting the first timeout.

Source confirms the interleaving. In crates/farhelm-supervisor/src/scope.rs:950-991,1001-1012 a waiting tab sees
Probing. The owner publishes TimedOut and wakes it. Before it reacquires the mutex another tab on another session calls
require (913-914), immediately replacing TimedOut with Probing. The waiting tab sees answered_since but ignores it for
Probing, and waits a second time. Repeatable. R-YR8KD and lines 908-911 promise shared checks. Cache machinery predates
this change, but immediate rechecks for creates and tabs newly expose this timeout sequence. Keep a per-probe result for
its waiters. Check the three-caller ordering with a controlled negative answer.
service/core/tests/user_manager.rs:675-716 uses a permanent positive and cannot distinguish this.

Suggested bucket: other, extra delay and possible request timeout on an already impaired host

Confidence: confirmed

Possible cover: none

Proposed drop: none

Synthesis: Same cause as systemd-1/l2. Consolidate under its introducing commit
f6b3845add83099fc9a008b9902bf04a5eeb5dae. d448a7ca extends the race to tab opens on different sessions
(service/core.rs:15811,15913,15945, scope.rs:913-914). Per-session locks allow this even when directory admission
serializes creates. The new test at service/core/tests/user_manager.rs:675-716 cannot distinguish shared negative
answers from queued retries as it supplies a cached success.
