# A blocked report cut off by a connection change can store the mark without telling the app

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

If the helm's connection to a host is replaced (a reconnect, retarget or adoption) at the moment an agent on that host
reports it is blocked, the helm can record the session as blocked without telling the app. The app keeps showing the
session as running or idle until something unrelated reloads the list. The agent's command fails, and a retry does not
fix the display either.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### `farhelm agent notify` is answered on an abortable task, and since the mark its wake-up moved out of the database call, so an abort mid-report can leave a stored mark no client is told about.

Reviewer record `c03/f2` (finding); location: crates/farhelm-helm/src/agent_requests.rs:1329.

- `AgentVerb::Notify` is classified non-mutating (crates/farhelm-proto/src/lib.rs:2388 `is_mutating`), so
  `SupervisorClient::spawn_agent_answer` registers its work task in `agent_tasks` and `abort_agent_tasks` aborts it when
  the connection is withdrawn (crates/farhelm-helm/src/client.rs:2090, and the registration comment near 2860: only
  mutations are left unregistered).
- `notify_blocked` (crates/farhelm-helm/src/agent_requests.rs:1329-1355 at the tip) is now several steps:
  `state.store.mark_blocked(&key).await?` (the write runs to completion on the blocking thread even if this future is
  dropped), then `if marked.newly_blocked { state.manager.events().bump() }`, then `cleared_marks` for evictions, then
  an awaited title lookup, then `enqueue_blocked`. An abort while `mark_blocked` is pending drops the future after the
  row and the gate key are written but before the bump and before the alert.
- Before b00c the bump ran inside the store's connection closure (`record_agent_blocked` called `events.bump()` inside
  `conn().call`), so a dropped future could not separate the write from the wake-up. b00c's version separates them and
  makes the bump conditional on `newly_blocked`, so the natural recovery (the agent re-running the command, which the
  `is_mutating` comment calls "safe to repeat") gets `newly_blocked == false` and never bumps.
- Consequence: clients read the list on a fleet-events revision; with no bump for this mark they keep the old row until
  an unrelated revision (a later listing change, a host state publish). Evicted marks from the same report
  (`marked.evicted`) are likewise neither announced nor have their alerts withdrawn if the abort lands there.
- Also stale: the comment justifying the classification (crates/farhelm-proto/src/lib.rs:2382-2387) still says Notify
  "leaves a notice" and that a retry "replaces the session's one notice"; after b00c there is no notice, and a retry is
  not equivalent to the first report for waking clients.
- R-S6GA7 / R-CWTPV (INTERNALS.md) ask that state-changing work a disconnect can leave half done run on a server-owned
  task rather than be patched per step.
- How to verify: read the three code points; the abort boundary is any `.await` in `notify_blocked` that returns
  Pending.
- Fix sketch: run Notify's mark-bump-alert sequence on a server-owned task (as started mutations are), or bump inside
  `mark_blocked`'s connection closure as the old notice write did; and/or bump on every report rather than only a new
  one. Update the `is_mutating` comment.

Reviewer's suggested bucket: other (rare, transient display staleness and a possibly lost alert; no data or security
consequence).

Confidence: likely. Source shows the abort boundary and the missing bump; the unverified premise is how soon an
unrelated revision bump (for example the reconnect's own host-state publish) follows the withdrawal in practice, which
bounds how long the app shows the wrong state.

proposed_drop: none

possible_cover: none known
