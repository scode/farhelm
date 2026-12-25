# After lost output a running command is shown as cancelled, with advice that would end it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent runs a long, noisy build while Farhelm's background service on that host is down for an update, and more
output arrives than can be kept. When you look again, the build's row says `cancelled`, and a warning says that some
output was lost and "if the turn seems stuck, cancel it". Nothing is shown as running, so the turn does look stuck. In
fact the build is still going. If you follow the advice you end it, and if you start it again there are two.

## Details

After a gap in the agent's output, `on_gap` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:5357` on) drops what it
knew about running steps (`lose_tool_state`, 4855) and reports each as cancelled (`cancel_running_calls`, 4831),
although only the tracking was lost. The app draws the word `cancelled` and opens the command, because a cancelled one
may have done half its work (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2470-2480`). A later ending from the
agent does correct the row. Cancelling a turn also ends the commands it left running (R-7SXR6).

Verify by reading those places. Fix: give steps whose tracking was lost an ending of their own, such as
`status unknown`, and say in the warning that commands may still be running and that cancelling ends them.

Suggested bucket: `other`. It needs output lost while a command runs. Ending a running command by following the advice
was considered for `highest`; the user cancels the turn themselves and the command can be run again. Triage may see it
as `high`. Confidence: confirmed from source for the label and the warning; how often output is lost was not measured.

Possible cover: R-2G0T3 requires a gap to retire running calls, "reporting it cancelled without a finish time". It
specifies the label and does not accept that it is wrong.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
