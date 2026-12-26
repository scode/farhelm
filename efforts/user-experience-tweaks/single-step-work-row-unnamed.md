# A single step is folded into "1 command" instead of being named

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent works in small steps with a short message between them. You skim the conversation and see a column of rows
that say `1 read`, `1 command`, `1 read`. Each hides one line, and showing that line would take no more room. You have
to click each to find out which file or command it was. If the whole turn had one step, the row says `Worked for 4s`,
which doesn't even say that it was a command.

## Details

A group is made for any stretch of work, a single call included, and always gets a heading
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2025-2045`), which only counts (`label`,
`transcript/work.rs:89-105`). The groups of reads inside already avoid this and get a heading only for more than one
call (`transcript.rs:2065-2091`).

Fix: for a group of one call, draw the call's own row in place of the heading, with the turn's time where it applies.

Suggested bucket: `other`. A small cost each time, on every short step. Confidence: confirmed from source; how often
Antigravity writes a message between single steps is not known.

Possible cover: R-F20D9 says a work group is a run of thoughts and calls, "even a single one", and
`the_approved_examples_get_the_headings_they_were_approved_with` (`transcript/work.rs:624-655`) includes
`1 command · Turn 48s`, in an example where the approval above names the command. R-P2FZ3's reason for folding, keeping
the prompt and the answer close together, isn't served by folding one line into one line. Triage may find that the
approved example settles it.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
