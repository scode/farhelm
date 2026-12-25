# The row of an action the user refused never says that it was refused

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You reject an edit and later open the agent's work to see what happened. The edit's row is open and shows its diff. If
the agent reported the step as completed, the row reads `edit src/main.rs +3 -1`, the same as an edit that was made, and
you think your refusal was ignored. If it reported a failure, the row is red and says `failed`, as if something broke.
Only a separate line elsewhere says that you refused.

## Details

The model records the refusal (`refuse`, `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1496-1515`) and uses it
to open the row (`default_open`, 2470-2480) and to leave it out of the failure count (`transcript/work.rs:182`).
`tool_stat` (2499-2538) and the row's tone and mark (2310-2326) go only by what the agent reported. The code's own
comment says that a refused step reported as completed "must not pass for one that ran" (1487-1490), but an open drawer
doesn't tell the user that. The heading above counts no failure while the row says `failed`, so the two disagree.

Verify by reading `tool_stat`. Fix: give a refused call the word `refused` in place of the reported outcome, in a quiet
tone.

Suggested bucket: `other`. The information is on a nearby line. Confidence: confirmed for the drawing. Which outcome
Antigravity reports after a refusal is up to it, and both are misleading.

Possible cover: R-F20D9 says a call counts as refused "whatever the harness reports afterwards". That covers opening and
counting, not the row's words.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
