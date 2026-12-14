# RESTART_SEPARATOR retains unresolved earlier-run asks, mislabeling Run 2 resolved permissions

Reviewed commit: 79e63d6baeffb8b64e2692803a795bce2bb094af

## TLDR

If a direct-agent session is restarted while a permission prompt is unresolved, the transcript retains that earlier
prompt across the restart separator and can mislabel a resolved permission prompt from the new run with the previous
run's title and option text.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Partial coverage: `review_feedback_queue/trailing-approval-replay-caption.md` and unlanded
`plans/queue/direct-agent-startup-and-replay.md` PR 07 clear `self.seen_asks` on `RESTART_SEPARATOR` and move
`pending_permissions` seeding after replay, but do not clear `self.asks` on `RESTART_SEPARATOR`, so commit `9ed65118`'s
duplicate-ID guard (`!self.asks.iter().any(...)`) still drops Run 2's `p0`.

### Transcript::rebuild and RESTART_SEPARATOR retain unresolved earlier-run asks, causing Run 2 resolved asks with reused ID p0 to display Run 1's title and option label

Reviewer record `perm-replay-restart/l1` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:289-312`.

Revision: closing lead l1 as a confirmed finding after verifying Restart transcript carryover in
crates/farhelm-supervisor/src/service/core/direct_agents.rs:785-825 and AcpDriver's per-run permission numbering (p0,
p1, ...) in acp.rs.

Reviewed commit: 79e63d6baeffb8b64e2692803a795bce2bb094af, 3664898f59163c7d34708e7913c94ca8e1fcc96a Suggested bucket:
other Confidence: confirmed proposed_drop: none possible_cover: none Caveats: The active ask bar itself is unaffected
because Transcript::rebuild overwrites self.asks with snapshot.pending_permissions and inserts pending_permissions into
self.seen_asks after replaying snapshot.transcript. The defect affects the resolved permission record row shown in the
transcript after reattaching (or opening a second viewer) to a session restarted while a permission request was waiting,
and leaves unresolved earlier-run entries resident in self.seen_asks. TLDR: If you restart a direct-agent session while
it is waiting on a permission prompt and later answer a permission prompt in the restarted run, reattaching or reopening
the session displays the previous run's permission title and choice label on the new run's resolved permission line
instead of what you actually answered. Details: Each direct-agent run resets AcpState::next_permission to 0, so every
run numbers its permission requests starting from "p0". When the user restarts a Waiting session (which R-ZHVGQ allows
without confirmation), Restart closes the old runtime without emitting PermissionResolved and carries its transcript —
including Run 1's unresolved PermissionRequested("p0") — above RESTART_SEPARATOR into Run 2
(crates/farhelm-supervisor/src/service/core/direct_agents.rs:785-825).

When Run 2 resumes via session/resume, asks its own first permission request (also "p0"), and the user resolves it, Run
2's snapshot transcript contains in order:

1. PermissionRequested("p0", title: Run 1's title, options: Run 1's options)
2. Notice(Info, RESTART_SEPARATOR)
3. PermissionRequested("p0", title: Run 2's title, options: Run 2's options)
4. PermissionResolved("p0", Selected("o0"))

In crates/gui/farhelm-gui/src/direct_agent/transcript.rs:

- Transcript::add on RESTART_SEPARATOR (lines 528-538) resets run_start, exited, turn, and last_turn, but does not clear
  self.asks or self.seen_asks.
- Transcript::add on PermissionRequested (lines 466-479) checks
  `if !self.asks.iter().any(|ask| ask.request_id == request.request_id)` before inserting into self.seen_asks. Because
  Run 1's unresolved "p0" is still in self.asks during Transcript::rebuild (lines 289-291), Run 2's
  PermissionRequested("p0") is skipped and self.seen_asks["p0"] retains Run 1's title and option labels.
- Transcript::add on PermissionResolved (lines 480-500) then removes "p0" from self.seen_asks and pushes
  Item::Permission with Run 1's title and option label for Run 2's resolved ask.
- Additionally, when Run 2 has not yet resolved or re-asked "p0", Transcript::rebuild (lines 308-312) overwrites
  self.asks with snapshot.pending_permissions without clearing stale entries in self.seen_asks left over from unresolved
  PermissionRequested events in snapshot.transcript, violating R-9AFFA's invariant that no record outlives a request
  that is no longer waiting.

Verification: Unit test in crates/gui/farhelm-gui/src/direct_agent/transcript.rs constructing a snapshot whose
transcript has PermissionRequested("p0", "Run 1", "Allow 1"), RESTART_SEPARATOR, PermissionRequested("p0", "Run 2",
"Allow 2"), PermissionResolved("p0", Selected("o0")), applying it to Transcript, and asserting the resulting permission
row shows "Run 2" / "Allow 2" (and that rebuilding a snapshot with an unresolved earlier PermissionRequested and empty
pending_permissions leaves seen_asks empty).

Fix: (1) In Transcript::add on RESTART_SEPARATOR (transcript.rs:533-538), clear `self.asks.clear()` and
`self.seen_asks.clear()`, since no ask from before a Restart can still be pending or resolved after it. (2) In
Transcript::rebuild (transcript.rs:308), call `self.seen_asks.clear()` before populating `self.seen_asks` from
`snapshot.pending_permissions`.

### Corroborating record: RESTART_SEPARATOR does not clear asks/seen_asks, causing 9ed65118's duplicate-ID guard to misattribute Run 2 resolved permissions to Run 1

Reviewer record `perm-ui-input/f3` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:470`.

Turn 3 synthesis with perm-replay-restart/l1.

Reviewed commit: 9ed65118144478782529b254b20827880d7e9f7c (still present at ed4d8a9e425a8ac22f1a643d9286606d8dddab8b)
Suggested bucket: other (could be high if displaying a false transcript record claiming the user approved an unanswered
destructive command from a previous run is judged a material UX failure; not highest because live approval uses
snapshot.pending_permissions and does not approve a wrong action) Confidence: confirmed proposed_drop: none
possible_cover: Shared finding with perm-replay-restart/l1 (same root cause across RESTART_SEPARATOR + rebuild +
9ed65118's duplicate-ID guard in transcript.rs); deduplicate at recording time. Caveats: Trigger requires Run 1 to leave
a permission request (e.g. p0) unresolved in the carried transcript at Restart, followed by Run 2 reusing the same
request ID (p0, since next_permission resets to 0 on a fresh run) and resolving it before a snapshot rebuild, OR Run 2
receiving a cut-front PermissionResolved(p0) after rebuild. TLDR: If you restart an agent while a permission request is
pending, and the restarted run asks and resolves its own first permission request, reconnecting can display the old
unanswered request's title and option label in the transcript's answered-permission record line instead of what you
actually approved. Details: Commit 9ed65118144478782529b254b20827880d7e9f7c added seen_asks (resolution_record) and the
duplicate-ID guard in Transcript::add (crates/gui/farhelm-gui/src/direct_agent/transcript.rs:470-478 at HEAD
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b): if !self.asks.iter().any(|ask| ask.request_id == request.request_id) {
self.seen_asks.insert(request.request_id.clone(), resolution_record(&request)); } self.asks.push(request);

However, when Transcript::add processes Notice(Info, RESTART_SEPARATOR) (transcript.rs:528-538), it resets run_start,
exited, turn, and last_turn, but does NOT clear self.asks or self.seen_asks. Likewise, at the end of Transcript::rebuild
(transcript.rs:308-312), self.asks is replaced with snapshot.pending_permissions, but stale entries from unresolved
earlier-run requests remain in self.seen_asks.

When a Restart occurs while Run 1 had an unresolved PermissionRequested(p0), Run 2 starts next_permission at 0 and emits
its own PermissionRequested(p0) and PermissionResolved(p0). During Transcript::rebuild's replay loop (lines 289-291):

1. Run 1's PermissionRequested(p0) inserts Run 1's record into self.seen_asks and pushes Run 1's request into self.asks.
2. RESTART_SEPARATOR leaves Run 1's p0 in both self.asks and self.seen_asks.
3. Run 2's PermissionRequested(p0) hits the guard at line 470, sees Run 1's p0 still in self.asks, and REFUSES to update
   self.seen_asks with Run 2's title and options.
4. Run 2's PermissionResolved(p0) removes Run 1's record from self.seen_asks (line 489) and renders Run 1's title and
   Run 1's option label in the transcript (violating R-9AFFA/R-F20D9).
5. Even if Run 2 has not yet asked p0 at rebuild time, leaving Run 1's unresolved p0 in self.seen_asks after rebuild
   means a subsequent cut-front PermissionResolved(p0) in Run 2 would still resolve against Run 1's stale record instead
   of falling back to bare IDs.

How to verify: Source inspection of transcript.rs:289-313, 466-501, 528-539; or a unit test on
Transcript::apply(Snapshot) with [PermissionRequested(p0, run1), Notice(RESTART_SEPARATOR), PermissionRequested(p0,
run2), PermissionResolved(p0, o0)]. Fix: Clear self.asks and self.seen_asks when handling RESTART_SEPARATOR in
Transcript::add (transcript.rs:533-538), and clear self.seen_asks right before populating snapshot.pending_permissions
at the end of Transcript::rebuild (transcript.rs:308) so only currently pending requests survive rebuild in seen_asks.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-replay-restart/l1` (finding), group `perm-replay-restart`, findings log line 4
- `perm-ui-input/f3` (finding, duplicate), group `perm-ui-input`, findings log line 11
