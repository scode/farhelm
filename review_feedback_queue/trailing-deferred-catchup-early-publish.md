# Deferred catch-up publishes an uncaught-up direct-agent core as Connected without the removed replaying guard, and R-K32D7's exception rationale is false

Reviewed commit: 981fd19d24274182b51ad8483e8d116196e341f1

## TLDR

When a direct agent's output queue fills while reconnecting or reloading after a supervisor restart, Farhelm marks the
session Connected and serves its stale pre-catch-up state before finishing reading what the agent already wrote. Viewers
can attach to a snapshot missing pending permission requests or an exit, `/clear` or prompts accepted once reading
resumes can race a journaled permission request, and Restart can stop the agent and resume the old conversation from
before an already-answered `/clear`.

## Details

Bucket: `high`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Deferred catch-up publishes an uncaught-up direct-agent core as Connected without the removed replaying guard, and R-K32D7's exception rationale is false

Reviewer record `direct-agent-runtime-sync/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:3422-3490`.

Reviewed commit: 981fd19d24274182b51ad8483e8d116196e341f1 Suggested bucket: high Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When a direct agent's output queue fills while reconnecting or reloading after a
supervisor restart, Farhelm marks the session Connected and serves its stale pre-catch-up state before finishing reading
what the agent already wrote. Viewers can attach to a snapshot missing pending permission requests or an exit, `/clear`
or prompts accepted once reading resumes can race a journaled permission request, and Restart can stop the agent and
resume the old conversation from before an already-answered `/clear`. Details: At
`eb65f30ac97ace103892d916d4adaabb1ef9858b` (commit `981fd19d24274182b51ad8483e8d116196e341f1`, #5542):

1. In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:3422-3453`, `serve()` exits its pre-publish catch-up loop
   as soon as `core.deferred` becomes true, even when `!core.caught_up_with(&info)`:
   `while !(core.deferred || core.caught_up_with(&info))`, then installs `state.core = Some(core)` and calls
   `publish_status(shared, true)`, which sets `status.link = Link::Connected` (`runtime.rs:3171-3178`).
2. At the same time, commit `981fd19d24274182b51ad8483e8d116196e341f1` removed `Core::replaying()` and its guards from
   `Core::status().conversation` (`runtime.rs:1890`), `CarriedRun` / `Core::carried_run()` (`runtime.rs:1966-1971`,
   `2096-2099`), `ClosingReading` (`runtime.rs:2105-2111`), `restart_carry()`
   (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:796-828`), `restart_may_close()` /
   `restart_close_refusal()` (`direct_agents.rs:892-971`), and `Supervisor::restart_session` /
   `commit_direct_conversation` (`crates/farhelm-supervisor/src/service/core.rs:14491-14500`). Only
   `core.begin(now_ms())` at `runtime.rs:3470` still checks `caught_up(shared, &info)`.
3. Reachable trigger in shipped code: `MAX_INTENTS` is 4096 (`checkpoint.rs:111`), `STEP_BOUND.messages` is 26
   (`acp.rs:350-356`), and `DEFAULT_AGENT_JOURNAL_CAP` is 32 MiB (`hosts/spawn.rs:119`). If the supervisor disconnects
   or restarts (`R-5519D`) after storing a checkpoint (e.g., `C1` in `Phase::Clearing` with `session_id = Some("s1")`
   after sending `/clear`'s `session/new`, or `Phase::Ready` idle in `s1`), and while no supervisor is reading the host
   the agent writes 4071+ unhandled JSON-RPC requests (~224 KiB, each generating one `OutboundKind::Protocol`
   `method not found` reply in `acp.rs:2821-2827`) followed by the `session/new` reply naming `s2`, a
   `session/request_permission`, or exiting (`info.child_exit = Some(...)`), the adopting runtime hits
   `step_room() == false` -> `core.defer_at(at)` (`runtime.rs:848-851`) during the catch-up loop while
   `core.offset < info.end`.
4. Concrete failures once `serve()` publishes `core` early:
   - `status.link` becomes `Link::Connected` and `core.status()` reports `DriverPhase::Ready` (`Phase::Clearing` maps to
     `DriverPhase::Ready`, `acp.rs:3942`) -> `SessionStatus::Idle`, `agent_running() == Some(true)`, and
     `conversation = Some("s1")` (unwithheld because `opening_unsaved()` is false before `new_conversation_opened` runs
     and `replaying()` was deleted).
   - `DirectAgentHandle::attach()` (`runtime.rs:2600-2632`) succeeds and hands out a pre-tail snapshot missing the
     journaled permission request or exit.
   - A Restart (even without `stop_if_running` because `session_status() == Idle` and `clear_holds_prompts() == false`
     if no prompt was queued) passes `direct_restart_may_stop`, `restart_carry` (sees `conversation == Some("s1")`
     matching the store), and `restart_may_close`, stopping the agent and resuming `s1` instead of the cleared `s2`.
   - Furthermore, once `intents` drains to half and `resume_deferred_output()` (`runtime.rs:3480-3490`, `3828-3869`)
     clears `core.deferred = false` and starts reading from `at`, `core` is STILL `< info.end` while `Link::Connected`
     and `!core.deferred`. `handle.input()` (`runtime.rs:2644-2677`) now accepts `/clear` or `SendPrompt` BEFORE the
     remaining journaled tail (such as a permission request or `Exited` record) is processed, directly re-opening the
     race that commit #5542's test
     `a_permission_request_journaled_before_adoption_holds_from_the_first_connected_status` was added to prevent.
5. Spec-edit defect in `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (R-K32D7, lines 362-366): the rule was
   edited in commit #5542 to justify publishing a deferred core early on the premise that "Every message is recorded in
   an accepted checkpoint before it is sent (`CONTRACT.md`, R-650Q4), so a core of the same build, with the same room,
   read no further with those messages unwritten, and what it reports is nothing the session had already moved past."
   That premise is false when the agent emitted those requests and subsequent events (a `session/new` answer, permission
   request, or exit) while no supervisor was attached (e.g., across a supervisor restart or reconnect), and it also
   ignores the post-`resume_deferred_output` window before `caught_up_with(&info)` holds. In addition, the summary line
   of R-K32D7 (`never from a restored core still catching up (detail)`) omits the deferral carve-out.
6. Verification & fix: In `serve()`, flush/checkpoint and resume deferred output against the local unpublished `core`
   (keeping `Link::Connecting` and `state.core` untouched) until `core.caught_up_with(&info)` is actually true, OR keep
   a `catching_up` / `replaying` gate on status, attach, input, conversation reporting, and Restart until
   `caught_up_with(&info)` holds, and remove the false exception rationale from `INTERNALS.md` R-K32D7. Verify with a
   unit/integration test where the journal after a checkpoint contains 4100 unhandled JSON-RPC requests followed by a
   permission request or `/clear` answer before adoption.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-sync/f1` (finding), group `direct-agent-runtime-sync`, findings log line 1
