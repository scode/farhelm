# Applying a template in New replaces the prompt the user typed, and Undo cannot bring it back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens New, writes several paragraphs as the first message, and then remembers the template with their usual
setup. They press its shortcut or pick it from the search list. If that template also stores a first message, even an
empty one, the typed text is replaced. Nothing says so, and Undo in the box does nothing. The user has to write it
again, or does not notice and starts the agent with the wrong instructions. A typed command is replaced the same way by
a template that stores a command.

## Details

`apply` (`crates/gui/farhelm-gui/src/templates/apply.rs:233-238`) puts the batch's final prompt into the draft.
`sync_fields` (`crates/gui/farhelm-gui/src/launcher/view.rs:1293-1310`) then writes it with `TextInputState::set_text`
(`crates/gui/farhelm-gui/src/components/text_input.rs:782`), whose documentation says that it joins no undo history and
clears the existing one. No notice is made for the replacement. The banner's own Undo exists only for permission
changes. `apply_tests.rs` pins the replacement, and also the clearing by an empty prompt. The template shortcuts work
while the keyboard is in the prompt box, so the text can change under the cursor.

Fix: make the replacement one undoable step, as `set_text_at_end` (`text_input.rs:806`) already does for another field,
or show "Template review replaced your prompt" with Undo. Asking first would also do. Verify: type a prompt, apply a
template that stores one, and press Undo.

Confidence: confirmed from source, not run. Suggested bucket: high; an ordinary order of work loses composed text for
good. It could be argued into highest, because several paragraphs are not retyped in a moment. It was kept at high
because the text was never sent or saved, the user applied the template on purpose, and it takes a template that stores
a prompt.

Possible cover: R-VBXRE, R-GGHZ4, R-DSP39, R-KP0KP and R-04NHW specify that a template's fields replace the draft's and
that later edits win. None mentions text the user typed or accepts its loss.

Source: the whole-product user-experience review of the commit above; source analysis only.
