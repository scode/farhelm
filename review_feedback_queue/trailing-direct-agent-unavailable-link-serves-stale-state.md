# Direct-agent runtime ignores Unavailable and Connecting links once restored, suppressing Unknown status and serving stale snapshots

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

Once a directly integrated agent has been adopted, if its host later becomes unreachable or permanently unusable, the
session list is not notified that the session became Unknown, existing viewers stay stuck on stale state, and newly
attaching viewers receive the stale snapshot instead of an unavailable error.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### DirectStatus::session_status and DirectAgentHandle::attach ignore Link::Unavailable/Connecting once a core was restored, suppressing Unknown status hints and serving stale state

Reviewer record `g14/l2` (finding); location:
crates/farhelm-supervisor/src/direct_agent/runtime.rs:1172-1206,1437-1461,1614-1641 (commit e527fe255).

Revised to use exact repo file line numbers (previous record used patch line offsets).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: Once a directly integrated agent has been adopted, if its host later becomes unreachable or permanently
unusable, the session list is not notified that the session became Unknown, existing viewers stay silently stuck on
stale state, and newly attaching viewers are served the stale snapshot instead of an unavailable error. **Details**:

- In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1614-1641`, when `serve()` returns
  `Ended::Unusable { reason, stopped }` or `Ended::Lost(reason)` after a core was already restored (`state.core` is
  `Some`), `run()` calls `set_link(&shared, Link::Unavailable { .. })` without clearing `state.core`, replacing
  `state.viewers`, or updating `status.core`.
- `DirectStatus::session_status()` (`runtime.rs:1172-1206`) matches `(&self.link, &self.core)` as `(Link::Gone, _)`,
  `(_, None)`, and `(_, Some(core))`, ignoring `Link::Unavailable`, `Link::Connecting`, and `Link::Closed`.
- Concrete consequences across callers:
  1. **Stale session list (missed change hints)**: `service/status.rs:146-165,256-265` (`direct_evidence` +
     `session_status`) classifies `Link::Unavailable` as `TerminalEvidence::Unattributed` -> `SessionStatus::Unknown`.
     However, `watch_direct_status` (`service/core/direct_agents.rs:435-443,904-922`) decides whether to call
     `hints.mark()` by comparing `listed_status(&status)`, which calls `status.session_status()`. Because
     `DirectStatus::session_status()` keeps returning stale `Idle`/`Running`/`Waiting` when `link` moves from
     `Connected` to `Unavailable`, `listed_status` does not change, `hints.mark()` is never called, and the helm/UI
     keeps displaying the old live status instead of `Unknown`.
  2. **Stale attach and hung viewers on permanent `Ended::Unusable`**: `DirectAgentHandle::attach()`
     (`runtime.rs:1437-1461`) only inspects `status.link` in the `None =>` arm of `match &state.core`. When `state.core`
     is `Some` and `run()` enters `Ended::Unusable` (e.g., `publish_checkpoint` fails with
     `ClientError::InvalidRequest`, or a reconnect encounters a foreign/newer tag or unreadable checkpoint), `run()`
     parks in `wait_closed(&shared).await` without replacing `state.viewers` or clearing `state.core`. Existing viewers
     stay attached forever with no events, every input returns
     `"the agent's host is not connected right now; try again shortly"` (despite the runtime having stopped retrying for
     good), and new `handle.attach()` calls succeed with the stale snapshot and dead channel instead of returning
     `Err(NotServing("the agent's host cannot be read (...)"))`.
  3. **Prompt delivery status check**: `prompt_direct_agent` (`service/core.rs:2342-2369`) checks
     `handle.status().session_status()` and bypasses its `SessionStatus::Unknown` refusal when
     `link == Link::Unavailable`, falling through to `handle.input()` which always returns `"try again shortly"` even
     when `stopped: Some(_)`.
- Violated contracts: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-N0Z5E ("A runtime whose host answers
  but cannot be used leaves the status Unknown, as an unreadable terminal host does"), R-HADPJ, R-ZE9PQ (an attach the
  runtime cannot serve is refused as unavailable).
- How to verify: Test
  `DirectStatus { link: Link::Unavailable { reason: "x".into(), stopped: Some(Stopped::Unusable) }, core: Some(idle_core) }.session_status()`;
  it returns `Idle` instead of `Unknown`, `listed_status()` does not change across `Connected -> Unavailable`, and after
  `Ended::Unusable` on a previously connected runtime `handle.attach()` returns `Ok(...)`.
- Fix: In `DirectStatus::session_status()`, return `SessionStatus::Unknown` for
  `Link::Unavailable { .. } | Link::Connecting | Link::Closed` when no `exit`/`error` is recorded (matching
  `service/status.rs::direct_evidence`); in `run()` on `Ended::Unusable`, clear `state.core` and replace `state.viewers`
  (ending existing viewers) before parking in `wait_closed`; in `DirectAgentHandle::attach()`, check `status.link`
  before serving `state.core`. **possible_cover**: none **proposed_drop**: none

### watch_direct_status misses Connected <-> Unavailable/Unknown transitions because listed_status reads DirectStatus::session_status() instead of link availability (violates R-MQYER)

Reviewer record `g16/f12` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:435-443
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When a running directly integrated agent's runtime loses its host connection (changing the session's listed
status to `Unknown`) or reconnects back to `Connected`, the supervisor fails to send a `SessionsChanged` hint, leaving
the helm and UI showing stale status until the 30-second backstop poll. **Details**:

- `watch_direct_status` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:897-916`) decides whether to call
  `hints.mark()` by comparing `listed_status(&status)` (`direct_agents.rs:435-443`):
  ```rust
  fn listed_status(status: &DirectStatus) -> impl PartialEq + use<> {
      let core = status.core.as_ref();
      (
          status.session_status(),
          status.host_missing(),
          status.yolo_latched(),
          core.and_then(|core| core.conversation.clone()),
      )
  }
  ```
- However, in `crates/farhelm-supervisor/src/service/status.rs:256-265`, `session_status(entry)` derives the listed
  status via `direct_evidence(&status)` (`status.rs:146-165`), which maps
  `(Link::Unavailable { .. } | Link::Connecting | Link::Closed, _)` to `TerminalEvidence::Unattributed` ->
  `SessionStatus::Unknown` for any non-terminal session.
- By contrast, `DirectStatus::session_status()` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1172-1205`, also
  flagged by `g14 l2`) ignores `self.link` whenever `self.core` is `Some(core)`, continuing to return the cached
  `Running`/`Idle`/`Waiting` status across `Link::Connected` -> `Link::Unavailable` -> `Link::Connected` transitions.
- Because `status.host_missing()` is also unchanged (`false` for both `Connected` and `Unavailable`), `listed_status`
  evaluates as equal across both disconnect (`Running`/`Idle` -> `Unknown`) and recovery (`Unknown` ->
  `Running`/`Idle`), emitting no `SessionsChanged` hint and violating
  `crates/farhelm-supervisor/src/service/CONTRACT.md`, R-MQYER ("The supervisor owes a hint whenever a value it would
  list actually changes").
- How to verify: inspect `direct_agents.rs:435-443` against `service/status.rs:146-165, 256-265` and
  `direct_agent/runtime.rs:1172-1205`.
- Fix: include `status.link == Link::Connected` (or `direct_evidence(status)`) in `listed_status`, and/or fix
  `DirectStatus::session_status()` (coordinated with `g14 l2`) to report `SessionStatus::Unknown` for
  `Link::Connecting | Link::Unavailable { .. } | Link::Closed` when the run has neither exited nor failed.
  **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g14/l2` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 14
- `g16/f12` (finding, duplicate), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 20
