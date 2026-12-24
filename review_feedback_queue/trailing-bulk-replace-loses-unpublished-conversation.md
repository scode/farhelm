# Bulk Replace can delete a session whose newest conversation was never recorded

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

Restart/Replace on several marked sessions should never throw away a session that could be resumed. If Farhelm's host
service restarts just after a chat-view agent started its conversation, and the agent's process host then dies while
Farhelm is catching up, Farhelm treats the session as having nothing to resume and replaces it, removing it from the
list.

## Details

Bucket: `highest`. The reviewer suggested `other`. The commissioner recorded the higher bucket, because the session's
offer to resume a valid conversation is lost. The agent's own saved conversation is not deleted, as far as the reviewer
read, and `R-XJFA6` accepts some outcomes of two rare faults together without naming this one; either could make it
`other`. The plan `direct-agent-host-loss.md` accepted a similar coincidence that starts from a failed Delete.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `supervisor-direct-agents/f3` (findings log line 8); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:3940`. Source and contract analysis only.

Commit: 662ce5966f713429d12fc9c9821ef786bb3c2dfc (it closed the ordinary cases and leaves this one; not made worse by
it).

Details (source reading only, nothing executed): serve() restores a core and replays the host's tail while the core
belongs only to that task (runtime.rs ~3933-3957). If the connection is lost there it returns Ended::Lost and the core,
with any conversation it just read, is dropped. The next connect finds no host and sets Link::Gone (3477), so
agent_running() is Some(false) (2507) and reading() falls back to the last published conversation, here none
(3231-3245). check_bulk_replace (core.rs ~14590) then sees an ended run with no conversation ahead of the stored row and
passes. A host that dies while no supervisor runs gives the same result without any replay. R-M429Y
(crates/farhelm-proto/CONTRACT.md:552) says Replace 'refuses a resumable or unverifiable source'.

Is the host's death independent of the first fault? After a supervisor stop or restart, yes: hosts run on through it, so
nothing links the two. After a lost connection alone, a dying host can cause both, but then there is no second replay (a
dead host accepts no connection) and the conversation published before the loss is still read, and refused if not
stored. A replay needs a host that answers again, so its later death is a second event there too.

Verify: follow those lines. Fix: when the link goes Gone with output unread, or the replayed core is dropped before
publication, keep the conversation it had read, or mark the run's conversation unverified so that bulk Replace refuses.

Suggested bucket: other. The wrong deletion would matter, but it needs a supervisor restart before the conversation was
stored and the host's death before catch-up ends. The agent's own saved conversation is not deleted by this path as far
as I read. Confidence: likely; the control flow is confirmed from source, the timing was not observed.

possible_cover: CONTRACT/durability-and-upgrades.md R-XJFA6: 'They do not extend to a supervisor crash that lands at one
exact moment of an operation, or to two independent rare faults coinciding (a crash and a failed systemd probe, a
transient database read failure and a host that reports no identity, a lost report and a reused process number, and the
like). Under those conditions it is accepted that: ... a session's recorded conversation is wrong until the agent next
reports one, so Restart may resume a different conversation of that agent'. The condition is arguably met, but the
listed outcomes and 'These are exceptions, for those conditions only, to: ...' name Restart and not Replace deleting the
session. R-5CAC5 bars lasting damage (its summary: 'Corrupting the supervisor's or helm's database, bricking an
installation, or similar lasting damage is never accepted'); losing one session entry is probably below that, but the
maintainer should judge.

proposed_drop: none, because the acceptance text does not name this outcome.

### Extended by the trailing review through e734645f

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only; line numbers are at `e734645f07093eba5de0e895f525f62ace42e65b`.

Reviewer record `direct-restart/f2` adds a second trigger, with no supervisor restart. The agent's current conversation
could not be stored, and the user deletes the session. The Delete ends the host and then fails, so the session comes
back. `finish_teardown` reopens the runtime with `core` None, and `KnownRun` (`direct_agent/runtime.rs:2800`, from
b58fa9fd1) deliberately leaves out a conversation the session had not recorded. `reading().conversation` is then None
and `agent_running()` is `Some(false)`, so `check_bulk_replace` (`service/core.rs:14601`) passes, where the closed
runtime would have been refused (`bulk_replace_refuses_an_ended_run_whose_conversation_was_never_recorded`). A plain
Restart is affected too: it resumes an older conversation or is refused.

The two failures can share one cause, a store that rejects writes for a while, so `R-XJFA6`'s independent faults need
not apply. That premise is likely, not confirmed. The approved plan `direct-agent-host-loss` accepted leaving the
conversation out of `KnownRun`, which triage should weigh.

Fix for this trigger: hand on the closed runtime's reported conversation (never an unsaved cleared one) and offer it
through `status()` or `reading()` until adoption.

The reviewer suggested `other`, because the user had just asked to delete this session and the agent's own files are not
shown to be lost. The item keeps `highest` for the reasons above.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-direct-3/l3`.

The trigger through a failed Delete does not need a store that rejects writes. At
`4e37eb7dfda23b360aa77897bab84c00336c7631` (from reading the source), `commit_direct_conversation` is called from the
ticker (`service/ticker.rs:1243`), Restart (`core.rs:13333`) and `check_bulk_replace` (`core.rs:14615`), but not from an
ordinary Delete. So a conversation the agent named since the last ticker pass is also unsaved when Delete closes the
runtime. If Delete then fails at a later step (removing launch files, quarantining uploads, removing the row), that
conversation is forgotten in the same way. A second possible fix is to save the conversation before Delete closes the
runtime.
