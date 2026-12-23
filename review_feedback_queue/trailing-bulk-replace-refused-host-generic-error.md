# Bulk Replace of a session with a permanently refused host only says to try again

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

A session shows Error and its agent host can no longer be used, for example because a newer Farhelm wrote its state. The
user marks it and presses Restart/Replace. Farhelm says it could not verify whether the session can resume, and to check
the list and try again. Trying again gives the same answer every time. The real cause and the way out (update Farhelm on
that host, or delete the session) are not mentioned.

## Details

Bucket: `other`. Misleading text; nothing is lost.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `direct-restart/f3`

Restart/Replace on a marked failed session whose agent host was refused for good says only 'couldn't verify ... try
again', which never helps, while Stop, Restart and Delete name the cause and the way out

Location: `crates/farhelm-supervisor/src/service/core.rs:14654` (findings log line 8).

Commit: predates the range (the generic refusal is 88a4e79d57 as extended by af0c42880c).
15e39490ff5a94e83a78c657eb1346689e91a40a (#6008) gave guarded Delete the specific wording and left this check behind;
bf58713eedbac4881e176801e5c7cc75cf0880ed edited the same function and left it too.

Details: check_bulk_replace gives a retrying runtime its own wording (core.rs:14645, whose comment cites R-0GZCQ), but
direct_runtime_retrying is false once the host is refused for good. agent_running() is then None (runtime.rs:2558-2570),
so core.rs:14654 returns uncertain() (core.rs:14606-14611). stopped_direct_refusal (service/core/direct_agents.rs:682)
already holds the cause and way out for Stop, Restart and Delete; there is no Replace action in RefusedAction.
CONTRACT/global.md R-0GZCQ: 'Every failed operation surfaces a concrete, actionable error in the client'.

Reach: a session without an Error now lists authoritative Unknown there (R-N0Z5E), which bulk_startable (farhelm-proto
lib.rs) rejects, so it meets this text only when the host is refused after the row was drawn, and the refreshed list
then explains the change. An Error row stays bulk_startable for good. It reads agent_ended false, so the app leaves it
out of a batch unless Skip session confirmations is on (CONTRACT/session-list.md R-HEN3Y); with that on the request is
sent and is refused each time. The refusal comes before creation, so nothing is lost. If the host is refused between
creation and the source's Delete, the same text explains why both sessions exist.

The refusal itself is right (R-M429Y: refuse an unverifiable source); only its wording is wrong.

Verify: trace an Error row with Link::Unavailable{stopped: Some(NewerCheckpoint)} through check_bulk_replace.

Fix: add a Replace action to RefusedAction, or point to the row's own Replace or Delete, and use it when
stopped_for_good() is Some, before the agent_running() test. A foreign tag, or a tag from a newer Farhelm, must not
suggest Delete, which refuses those hosts; stopped_direct_refusal already makes that distinction. A Delete way out also
needs the existing caveat for a run that cannot be identified.

Suggested bucket: other. Misleading text in a narrow state, with nothing lost. Confidence: confirmed by source; not
observed in execution.

possible_cover: none.

proposed_drop: none
