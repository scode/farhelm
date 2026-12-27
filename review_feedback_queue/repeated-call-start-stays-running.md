# A step the agent announces twice leaves a row that says running for good

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You open the agent's finished work to see what was done. It lists `run cargo test` as `running`, with the running mark,
and further down the same command with its result. The turn is over, so you wonder whether something is still running on
the host. Nothing is: the agent announced the step twice, and Farhelm kept the first announcement as a row of its own
that nothing ever finishes.

## Details

In the app a start always adds a row (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1127-1160`), also when it
recognizes a repeat. Updates and endings go to the newest row of that step only (`latest_tool`, 1415; `update_tool`,
1427), so the earlier one never gets an outcome. The end of the turn reaches only the newest as well.

The host sends a second start whenever the agent repeats `tool_call` for a step that is still running (`start_tool`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs:4690-4712`). It can also get there without the agent repeating
itself: a permission request about a step the conversation hasn't seen starts the row (`acp.rs:4186-4204`), and if the
agent then announces the step under the same ID, that is a repeat.

Verify by applying two starts and one finish with the same ID and reading the rows. Fix: let a repeated start amend the
first row (or hide the earlier copy) and preserve the step's original `ToolKind` when the repeat omits its kind (keeping
its icon, specific verb label, work-group summary count, and `"exit unknown"` cue on completed commands, including
across reconnects; per 2026-12-25 council decision on `direct-approvals-show-the-action` Q4).

Suggested bucket: `other`. Confidence: confirmed for the drawing. The unverified premise is that Antigravity sends
either sequence; one recorded protocol stream around a permission request would settle it.

Possible cover: R-F20D9 counts such a call once, where it first shows and with its latest outcome, which the first row
contradicts. What an approval shows after a repeat is fixed (plan `direct-approvals-show-the-action`, R-2G0T3). The
repeat's row now keeps the step's details, but the first row still never ends.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.

## Additional evidence through a0074f6b

### Repeated start keeps an empty completed question tool visible alongside the settled form

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

A question can still leave extra tool rows when the agent reports its empty completion as a repeated start.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l12` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:308`.

crates/farhelm-supervisor/src/direct_agent/acp.rs:4806-4848 emits another start and a finish for one running call
reported again as completed. Trace a matched form settlement followed by this report, with no body or paths on either
start. crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1505-1519 marks only the then-latest call. Lines 1257-1277
append a new drawer with asked false. Lines 1302-1316 finish only that drawer. Even with settlement last, :302-309
excludes repeats. Thus neither drawer is absorbed. CONTRACT/direct-agents.md:560-565 requires omission and GUI
CONTRACT.md:546-548 treats these as one call. Judge omission across the linked chain, preserving genuine details and
outcomes, or document a product exception if deliberate. tests/questions.rs:2148 covers single starts.

Suggested bucket: other, redundant history.

Confidence: confirmed by source.

Possible cover: transcript.rs:295-301 explains why hiding only the latest drawer is wrong but the rule has no repeat
exception.

Proposed drop: none

### A repeated start leaves an earlier tool drawer marked running even after agent exit

Reviewed commit: 24808aca5a6c7ef4d72c7325f0fc7057aa34b872

Opening the work history after the agent ends can show the same step as both running and cancelled.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l8` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:4965`.

Source only. With two starts for one running step between turns,
crates/farhelm-supervisor/src/direct_agent/acp.rs:4806-4843 retains one ID and emits two starts. At 5744,4965-4992 exit
emits one undated cancellation per tracked call as R-MG4R6 requires. The same is true of transcript.rs:1183-1209 on
failed load restoration. But crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1258-1281 only moves the start time
and pushes a second drawer. Lines 1302-1316,1540-1558 finish only the newest. The earlier one retains no outcome so
2452,2657-2664 display running. The activity line deduplicates at 1722 but the drawer does not. Only the later Restart
separator sweep at 1560-1575 closes every drawer. Check the rendered rows with a repeated start in the between-turn exit
case. Mark previous reports superseded or settle their status together without duplicating duration or bodies.

Suggested bucket: other, misleading history after exit.

Confidence: confirmed by source.

Possible cover: The GUI behavior predates the patch, leaving #6247 incomplete. R-5B6V2 keeps one ID and R-MG4R6 calls
for one cancellation. Neither accepts a stale running drawer.

Proposed drop: none

### Opening a group marked failed can show only a running call while its failure is hidden under Tool details

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

If an agent reports the same running command again after a message and then fails it, opening the failure count can show
a running command and no error.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-2/l5` at `crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:262`.

Source analysis confirms the mismatch. Under crates/gui/farhelm-gui/src/direct_agent/,
transcript/work.rs:261-269,350-353,1149-1152 deliberately count the latest outcome at the first occurrence. But
transcript.rs:1258-1280 adds another drawer, :1302-1312,1541-1557 updates only the last, and :2445-2473,2657-2664
presents the earlier as running. The second work group is closed under Tool details. Inspect both expanded groups in the
existing steering-prompt test, which only checks headings. Preserve the required first count, but reflect the final
outcome in the first drawer and indicate where to find the later report or present its error there. Additional producer
verification: crates/farhelm-supervisor/src/direct_agent/acp.rs:4806-4848 emits another ToolCallStarted under the
running ID followed by ToolCallFinished when a repeat carries a failure. R-5B6V2 allows repeated starts and R-F20D9
specifies count placement, neither explains showing a finished call as running behind that count.

Suggested bucket: other, misleading diagnosis under repeated reports with details still available.

Confidence: confirmed by source for the supported repeated-start sequence, not observed at runtime.

Possible cover: R-F20D9 and R-5B6V2. The latest-drawer behavior predates this patch, hiding the failure under a
different closed row is new.

Proposed drop: none
