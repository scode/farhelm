# Up in a long wrapped prompt replaces the draft with an old prompt

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You write one long paragraph to an Antigravity (Farhelm) agent, and it wraps over four rows. You see a mistake two rows
up and press Up. The draft disappears and an earlier prompt stands in its place. If you know to press Down, your text
comes back, but with the caret at the very start. If you don't, it looks as if the text is gone. In such a prompt the
arrow keys can't reach any row above, although they can in a session's very first prompt, when there is no history yet.

## Details

`vertical` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4782-4789`) treats Up as a step into the prompt history
when the caret is on line 0, and `caret_line` (`crates/gui/farhelm-gui/src/components/text_input.rs:754-766`) counts
lines the user broke, "not the wrapped rows the box draws". One paragraph is always line 0, whatever row the caret is
on. Down out of a recalled entry has the same fault when that entry's last line wraps.

The arrow is offered to the view before the text field moves the caret, so once the view takes it, the caret does not
move. With no history entry the view declines and the caret moves as expected.

To verify: send one prompt, type a paragraph that wraps, and press Up from its last row. A fix is to treat only the
first and last drawn rows as the edges, and to put the caret back where it was when the draft returns.

Confidence: confirmed from source.

Suggested bucket: `high`. Nothing is lost for someone who knows Down, but long one-paragraph prompts are ordinary, and
so is moving in them with the arrows.

Possible cover: none found. `R-F8PMQ` says what a history walk keeps and does not say when it begins.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
