# Going back to a half-written answer puts the caret before it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has typed half an answer in an agent's question form and minimizes it to read something, or chooses Edit in the
review. They come back and type the rest of the sentence. It appears in front of the first half, because the cursor is
at the start of the text.

## Details

`sync_field` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:569-609`) makes a new text box whenever a
step or the opened form brings one up, and fills it with `state.set_text`. The documentation of `set_text_at_end`
(`crates/gui/farhelm-gui/src/components/text_input.rs:802-805`) says that `set_text` puts the caret at the start of a
multi-line field, so that the next key would land in front of the text. It calls `set_text` suited to a restored draft,
which overlooks this effect. Every free-text answer without a format uses the multi-line box (`Form::takes_lines`).

A fix would put the caret after the text when the box is made, or remember where it was. A test could type, minimize,
reopen, type again and read the answer.

The prompt editor restores a kept draft with the same call (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8684`) when
a session's view is made again, so it deserves the same look. This item covers the form.

Confidence: confirmed from source, resting on that comment for what the text component does. Suggested bucket: `other`:
it is seen at once and easily corrected.

Possible cover: R-YC4WY says that a prompt draft comes back with its cursor. It says nothing about the cursor in a form.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
