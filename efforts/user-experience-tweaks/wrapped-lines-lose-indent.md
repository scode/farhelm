# Wrapped list items and code lines start again at the left edge

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent answers with nested bullets of a sentence or two each. In a narrow pane the second line of every bullet starts
at the left edge, left of its own dash and of its parent's, so the levels can't be told apart at a glance. In a code
block a long command wraps the same way on the same shading as real lines. You can't tell whether it is one command or
two, and may retype or run half of it.

## Details

`reply_into` in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` keeps a list item as its literal text, indent
and dash included. `row()` (`view.rs:7120-7175`) then draws the sentence at full width and indents only quotes. A
continuation line gets neither the item's indent nor a mark, and a code row only gets a background (`view.rs:7132`). A
copy does have the right line breaks.

Verify by following a line that starts with four spaces and a dash into `row()`. Fix: hang wrapped lines under the
item's text, and mark wrapped code lines or let code blocks move sideways as tables do.

Suggested bucket: `other`. It is common, but readable with effort. Confidence: confirmed from source.

Possible cover: none found. R-Z6HX9 says only that code blocks are styled within the monospace grid.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
