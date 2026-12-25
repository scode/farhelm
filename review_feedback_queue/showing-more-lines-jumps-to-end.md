# Clicking "N more lines" at the end of the conversation jumps past those lines

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You open a command the agent ran, read the first 12 lines of its output and click "380 more lines" to read on. Because
you were at the bottom of the conversation, the view jumps to the last line of the output. Line 13 is hundreds of lines
above. Opening a call or a thought at the bottom does the same on a smaller scale, and further output pushes it on.

## Details

Reaching the bottom makes the view follow new output (`crates/gui/farhelm-gui/src/direct_agent/view.rs:9252-9254`).
`toggle_drawer` (`view.rs:7000-7010`) stops the following only when a whole work group is opened. For "more lines", a
call, a thought or a group of reads it stays on, so `follow_tail` keeps no anchor and scrolls to the bottom in the same
frame (`view.rs:9266` and `9301`).

Verify: open a call with long output, scroll to the very bottom and click "more lines". The tests cover opening a work
group at the bottom, and "more lines" only when read from the top (`tests/work.rs:1021` and `1071`). Fix: treat every
opening click as reading, as the work group's is.

Suggested bucket: `other`. Scrolling back finds the place, but it happens each time long output is read at the end.
Confidence: confirmed from source.

Possible cover: R-Q76YA says "Opening a work group clears it too. The user opened the work to read it, and following
would scroll it away with the next output." The reason holds here as well, but the rule names only the group.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
