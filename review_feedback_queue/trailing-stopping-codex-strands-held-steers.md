# Stopping Codex strands held steers until completion even if the interrupt fails

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

A follow-up waiting to join the current turn stays queued after Stop even though it can never be sent. If stopping fails
the user may wait indefinitely or need to take it back manually.

## Details

Review codex-4/l3 at 88d4fd3346988017f7e2ef337539e8392c5fb834

CONTRACT/harness-codex.md:261-264 (R-H7VBZ) requires returning messages when the turn is stopping. Trace a second steer
awaiting the first reply, then Ctrl+C. crates/farhelm-supervisor/src/direct_agent/codex/input.rs:389-399 excludes
stopping turns, 964 and 985 latch stopping, 1002-1010 only allow retry on failure. At 660-666 a successful first steer
leaves the second queued. Only completion or unsteerability returns it (663,816,885). Refuse held steers by turn number
when stopping becomes irrevocable, preserving queued starts and the outstanding submission. Check both deferred and
immediate stops. Synthesis clarification after comparing lifecycle-4 l5: this failure precedes completion. Once
completion arrives with an outstanding steer, input.rs:809-817 already returns held steers. R-S4ME6
(crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2870-2872) defers publishing the end and input.rs:224-230
retains the turn for status (runtime.rs:3986-3994), but that delay does not explain held messages before completion.
Static inspection only.

Suggested bucket: other. Recoverable via take-back and usually short lived. Confidence: confirmed from source.

Possible coverage: R-ATSYP explains queued messages awaiting stop but R-H7VBZ explicitly returns steers.

### Related report from codex-5/l6

A message waiting to join a turn can sit in the queue indefinitely after Stop even though the turn can never take it.

Review codex-5/l6 at 88d4fd3346988017f7e2ef337539e8392c5fb834

CONTRACT/harness-codex.md:261-264 (R-H7VBZ) says “Give it back if its turn ends before dispatch, is stopping or can't
take it.” In crates/farhelm-supervisor/src/direct_agent/codex/input.rs:370-381 a second steer can wait behind an
unanswered one. Stop sets stopping at 964 or 985 without refusing held steers. At 1002-09 a failed interrupt only arms a
retry. Even after the outstanding steer succeeds, 659-666 and 389-420 prevent dispatch without returning held copies.
Only completion, a separate unsteerable error or manual take-back clears them on a continuing run. Refuse held steers
for that number as soon as stopping latches, preserving the one submitted and queued starts. Check both deferred and
immediate stops. Test interaction: crates/farhelm-supervisor/src/direct_agent/codex/tests.rs:915-943 already holds a
steer before a deferred Stop but demands both prompts return only with the later start rejection. Move the held return
assertion to Stop. Lines 833-879 only test newly arriving steers after failure. R-S4ME6 describes completion first but
does not authorize delaying return once stopping is known.

Suggested bucket: other, the queued copy is still retractable. Confidence: confirmed by source.

Possible coverage: codex-4 l3, same issue. Distinct from codex-5 l3 where the interrupt never goes out.

### Related report from codex-13/f2

A follow-up can remain queued even when stopping fails, requiring manual recovery.

Review codex-13/f2 at 88d4fd3346988017f7e2ef337539e8392c5fb834

R-H7VBZ requires return when stopping. The GUI can stop the displayed turn without retracting every queued item
(crates/gui/farhelm-gui/src/direct_agent/view.rs:5301-5312,5389). In codex/input.rs:964-1010 stopping stays latched on
interrupt failure. Lines 389-399 then block release even after an outstanding submission succeeds at 623-666. The return
paths at 663,816,885 require other events. Return held steers for this turn when latching stop, leaving queued starts
alone. This differs from the local estimate issue and can feed the private refusal path in codex-5 l5 when eventually
returned.

Suggested bucket: other, take-back remains available. Confidence: confirmed by static source.

Possible coverage: codex-4 l3, same issue.

### Related report from codex-16/f1

A waiting follow-up stays queued until completion or manual take-back after Stop fails.

Review codex-16/f1 at 88d4fd3346988017f7e2ef337539e8392c5fb834

CONTRACT/harness-codex.md:261-264 requires returning steers when stopping. In
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:389-423 an outstanding steer blocks the next. Lines 964,985
set stopping and 1002-1010 enable interrupt retry without clearing it. Settlement at 659-667 cannot release that second
steer. Check the queue after failed interruption before completion. Return held steers on entering stopping, leaving
explicit Queue untouched. Verified the UI route during synthesis.
crates/gui/farhelm-gui/src/direct_agent/view.rs:5306-5351 targets the shown turn or names a sending prompt with
IfWaiting::Turn on Ctrl+C. codex/input.rs:909-944 maps either the waiting prompt or the in-flight steer to that turn.
Escape can instead retract a queued prompt, so use Ctrl+C for this comparison.

Suggested bucket: other, transient or recoverable. Confidence: confirmed by static source only.

Possible coverage: codex-4 l3 (same issue, consolidate)
