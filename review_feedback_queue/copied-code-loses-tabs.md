# Code copied from a reply has spaces where the agent wrote tabs

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You ask the agent for a Makefile target and copy the code block from its answer. The recipe lines began with a tab, as
make requires, but what you paste has eight spaces, and make reports "missing separator". On screen the block looked
right, so you blame the agent. Tab-separated data, Go code and patches are changed the same way.

## Details

`layout_lines` (`crates/farhelm-proto/src/direct_agent.rs:1322-1333`) replaces each tab with spaces up to the next
eighth column (`expand_tabs`, line 1336). `reply_into` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, from
about line 3010) makes ordinary and code rows from those lines, and `copy_selection` (`view.rs:6118-6153`) copies the
rows' text. The original text is still held in the reply. Table lines are read from the original and differ.

Verify by following a line that starts with a tab inside a fence from `reply_into` to `copy_selection`;
`transcript.rs:5028-5031` pins the expansion. Fix: keep the original line beside a code row and copy that, while drawing
the expanded one.

Suggested bucket: `high`, because the copy is wrong without a sign and the content it hits, code and patches, is what
people copy. `other` can be argued, since only text where tabs matter is affected. Confidence: confirmed from source.

Possible cover: R-67S0N expands tabs outside tables and R-Z6HX9 says "Copying gives what the surface shows". Neither
says that a broken copy is accepted.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
