# The folded work row never says that files were changed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You come back to a finished session. Between your prompt and the answer stands `Worked for 48s`. Whether the agent only
read files, or edited ten and deleted one, looks the same. While it works the row says
`15 reads · 4 commands · 2 tool calls`, where the edits are among the tool calls together with web fetches. Reads, which
matter least, have a count of their own. To learn whether your files changed you must open every work row and scan it.

## Details

`Summary::count` (`crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:165-190`) counts reads, searches and
commands by name and puts edits, deletions and moves with everything else. Once a turn has ended normally with one group
of work, `label` (89-105) returns only the time, so all counts go. The hover help is always "Show or hide thoughts and
tool calls" (`view.rs:1183`), and the accessible name says no more. The added and removed line counts are known per call
and shown only inside. The test at `work.rs:675` pins the counting.

Fix: count edits and deletions by name, and keep them on the finished row, for example
`Worked for 48s · 3 files edited`.

Suggested bucket: `high`, as a moderate loss that users meet in most turns. `other` is defensible, since a click shows
the edits. Confidence: confirmed from source.

Possible cover: R-F20D9 specifies "everything else as tool calls" and the `Worked for` wording. R-P2FZ3 says work is
folded so that the prompt and the answer stay close together, which a longer line would not affect. Neither gives a
reason for leaving edits out.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
