# Opening a tool call without output shows nothing and doesn't say so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You open the agent's work and click a command that printed nothing, or a step in which it took a screenshot. The help
says "Show or hide details". The arrow turns and no line appears. You click again and wonder whether the app failed to
load it. For a silent command there was nothing to show. For the screenshot there was, and Farhelm left it out without a
word.

## Details

Every tool row gets a drawer whatever its content (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2310-2365`),
and `drawer_into` (2667-2694) adds one row per line of output and none for an empty one. On the host, `body_part`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:6100-6120`) can read text and diffs. `tool_body` (6087-6089) drops
anything else, such as an image or a terminal, without a marker, so a result can also look complete when part of it is
missing.

Verify by opening a finished call with an empty body. Fix: draw one dim line such as "No output", and a line per dropped
part such as "Image not shown". Or draw no arrow when there is nothing to open.

Suggested bucket: `other`. A small dead end with no loss. Confidence: confirmed from source; whether Antigravity sends
images in tool results was not checked.

Possible cover: none. R-W4Y0S and R-F20D9 describe drawers and say nothing about an empty one. R-2G0T3 cancels a
permission request with such content, which is another place.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
