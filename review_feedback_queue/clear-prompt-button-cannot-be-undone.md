# Clear initial prompt erases a long prompt at once and Undo cannot bring it back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user writes several paragraphs in Initial prompt. A "Clear initial prompt" button sits right below the box whenever it
holds text. One click by mistake empties the box without a question, and Undo in the box brings nothing back. Selecting
all the text and deleting it can be undone, so the button is the riskier way to do the same thing.

## Details

`agent_fields` draws the button whenever the draft's prompt is not empty
(`crates/gui/farhelm-gui/src/launcher/view.rs:2287-2291`). `clear_prompt` (`view.rs:1796`) empties the draft and calls
`sync_fields`, which replaces the field's text with `TextInputState::set_text`. That function's documentation
(`crates/gui/farhelm-gui/src/components/text_input.rs:776`) says that it joins no undo history, and the next function's
documentation says that the underlying call clears the whole history. The comment on `clear_prompt` says that it empties
the prompt "as the user could by selecting it all and deleting", which isn't so for Undo.

To verify, type in the prompt, press the button, click into the box and press Undo. This was read from source and not
run. A fix clears through an undoable replacement, as `set_text_at_end` does, or shows the button only while the box is
read-only because of hidden characters, where it is the only way to edit.

Possible cover: none found. The plan `direct-composer-keys` changes when the prompt becomes read-only and does not
change what this button does.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
