# After a recalled setting command, switching sessions can lose the draft Down just restored

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

After recalling a setting and pressing Down to return to your draft, switching sessions can lose the unsent text.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l54`, log line 125, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1696-1701`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
Browsing back to a bare model or effort command can replace an unsent prompt in memory. Down brings the user's writing
back on screen, but leaving and reopening the session brings back the command instead.

Details: In reviewed crates/gui/farhelm-gui/src/direct_agent/view.rs:1541-1546,1559-1582, browsing takes a copy of the
draft and shows entries without saving them. A bare command in history is reachable from Ctrl+C, including a command
with its trailing space, without any unusual agent text (tip view.rs:1566-1583,1814-1819). With a matching advertised
setting and no menu during history, slash.rs:479-501 and tip view.rs:1465-1499 choose Run::Fill. Reviewed
view.rs:1696-1701 saves the filled command without ending the walk. Down past the newest entry puts the original draft
back only on screen.

At tip view.rs:1836-1855,1876-1886,1982-1987,2956-2960 and crates/gui/farhelm-gui/src/drafts.rs:402-422 the global
per-session cache remains overwritten. Session view recreation reads that cache. See terminal/set.rs:1218 and
session_pane/tests.rs:216.

R-F8PMQ direct_agent/INTERNALS.md:404-412 says “A history walk shows entries without touching the kept draft” and
R-51AQN :293-296 keeps the menu closed. Preserve the saved draft during Fill while browsing, and check that Down and
remount still agree after Enter on a recalled value command. The two existing tests at tip
direct_agent/tests.rs:1751-1784,4394-4421 check walking or remounting without Fill in between.

Bucket: highest, because the unsent writing can be a substantial original prompt with no transcript copy, not just a
short disposable form value. A short draft alone could be recreated.

Confidence: confirmed by source only, no runtime observation. Requires a remount without another edit after Down. No
reset, host loss or agent-supplied history required.

possible_cover: none. proposed_drop: false. Basis: cited source and R-F8PMQ.

Additional verification: reviewed view.rs:1307-1315,1217-1238,1602-1612,2555-2569 and reviewed
direct_agent/INTERNALS.md:284-292 (R-F8PMQ).

At tip, components/text_input.rs:1067-1092,1111-1126 and direct_agent/view.rs:2948-2953,3008-3013 route Ctrl+C with no
selection, Up/Down and fresh Enter. The command is available via the Ctrl+C history mechanism checked at
direct_agent/tests.rs:5084-5107. A one-line original draft can be arbitrarily substantial. With no additional queued
prompts, the command is newest and Down ends the walk. Session changes in session_pane.rs:494-517 replace the mounted
set. Returning to a live session under the same UI session creates a new set (session_pane.rs:389-416,
terminal/set.rs:1096,1196-1229) and the new direct-agent editor reads the cached command. This is a session switch, not
just switching the same session’s shell tab. Distinct from l31 because it loses the visibly restored draft on remount
independently of Undo.
