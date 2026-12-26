# A command the agent ran can't be copied without Farhelm's own words around it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent's test command fails and you want to run it yourself. You open the agent's work, drag over the command's row
and paste it into a shell tab. You get `run cargo test 84 lines · failed 0:12`, which the shell reads as a program
called `run`. Opening the row does not help: it shows the output, not the command. You have to trim both ends by hand
every time.

## Details

The word before the command is part of the row's text (`tool_word`,
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2482`), and `copy_selection`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:6118-6153`) adds the status and the time after it. The open drawer
lists the title's later lines, the locations and the output (`transcript.rs:2310-2365`), so the first line of a command,
usually all of it, appears only in the header. A command of several lines copies with the extra words on its first line
alone. Paths in the rows of reads and edits have the same word in front, though those can be links.

Verify by following one tool call from `laid_out` in `transcript.rs` to `copy_selection`. Fix: when a selection is a
single tool row, copy the agent's own title without the word, status and time, or offer a Copy command action on the
row.

Suggested bucket: `other`. It costs a small edit each time and nothing is lost. Confidence: confirmed from source.

Possible cover: R-NZ6AQ says a copy joins each row's sentence "plus its stat and visible timing". It gives no reason.
`copied-reply-carries-its-age` from the same review is about replies, where nothing is added in front.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
