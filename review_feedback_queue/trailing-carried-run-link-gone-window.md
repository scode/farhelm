# DirectAgentHandle::carried_run() can still return a gone host's transcript and conversation in the window between set_link(Link::Gone) and drop_core_and_viewers()

Reviewed commit: 003b5dbfff6bf7202bdfe62cfbc71a4f0a227a5c

## TLDR

In a narrow race right as a direct agent's host disappears, a Restart can still carry the gone host's transcript (or
transiently refuse with "try again shortly" if the gone run had an uncommitted conversation) instead of starting empty
from the recorded conversation.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### DirectAgentHandle::carried_run() can still return a gone host's transcript and conversation in the window between set_link(Link::Gone) and drop_core_and_viewers()

Reviewer record `direct-agent-runtime-sync/f2` (finding, log line 2); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2837-2853`.

Reviewed commit: 003b5dbfff6bf7202bdfe62cfbc71a4f0a227a5c Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: In a narrow race right as a direct agent's host disappears, a Restart can still carry
the gone host's transcript (or transiently refuse with "try again shortly" if the gone run had an uncommitted
conversation) instead of starting empty from the recorded conversation. Details: At
`eb65f30ac97ace103892d916d4adaabb1ef9858b` (commit `003b5dbfff6bf7202bdfe62cfbc71a4f0a227a5c`, #5547):

1. In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:3017-3018`, the `Ended::Gone` arm in `run()` publishes
   `Link::Gone` first and only then acquires `shared.state` to drop `state.core`: `set_link(&shared, Link::Gone);`
   `drop_core_and_viewers(&shared);`
2. In `DirectAgentHandle::carried_run()` (`runtime.rs:2837-2853`), the `Link::Gone` guard is only applied to the
   `Some(core) if core.opening_unsaved()` arm; the general `Some(core) => core.carried_run()` arm ignores
   `self.shared.status.borrow().link`.
3. If a Restart runs between line 3017 and line 3018 (while `status.link` is already `Link::Gone` and `state.core` is
   still `Some(core)`), `direct_restart_may_stop` (`direct_agents.rs:756-776`) and `restart_may_close`
   (`direct_agents.rs:892-904`) both see `agent_running() == Some(false)` (`Link::Gone`) and allow the Restart to
   proceed, while `carried_run()` still returns the gone host's transcript and conversation — violating
   `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (R-05KGH, R-BQ832) and
   `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (R-KTME5), which promise that a runtime whose
   host is gone carries no transcript. If the gone run's core also held a conversation not yet committed to the store,
   `restart_carry` (`direct_agents.rs:806-826`) would transiently refuse an unnamed Restart with `try again shortly`.
4. Fix: check `if self.shared.status.borrow().link == Link::Gone { return nothing; }` at the start of
   `DirectAgentHandle::carried_run()` (which also simplifies the `opening_unsaved()` arm), or update the link and drop
   the core without exposing an intermediate `(Link::Gone, Some(core))` state to `carried_run()`. Verify with a unit
   test installing a core under `Link::Gone` and asserting `carried_run()` returns empty transcript and `None`
   conversation.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-sync/f2` (finding), group `direct-agent-runtime-sync`, findings log line 2
