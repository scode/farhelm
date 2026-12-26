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
