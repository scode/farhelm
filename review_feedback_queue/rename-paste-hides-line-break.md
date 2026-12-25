# Pasting a whole copied line into Rename makes the title seem to vanish, and the refusal does not say why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user copies a ticket title as a whole line, so the clipboard ends with a line break, and pastes it over the title in
Rename. The field is one row tall and appears to show the empty line after the text, so the title seems to have
vanished. Pressing Enter gives "title must not contain control characters". The user typed none and sees none. Backspace
would fix it, but nothing suggests that.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

Rename's field is made with `TextInputState::new_keeping_line_breaks`
(`crates/gui/farhelm-gui/src/session_list/rename.rs:412`, `crates/gui/farhelm-gui/src/components/text_input.rs:608`). It
is a text area held at one row, and its docs say it shows one line of the value at a time with the others out of view
(text_input.rs:29-43). Every other one-line field drops the line ending of a paste, because it would be "invisible and
wrong" there (`paste_without_line_end`, text_input.rs:1411), but that handler is attached only to the ordinary field
kind (:1648). The refusal comes from `check_session_title_printable` (`crates/farhelm-proto/src/text.rs:28-33`) and is
shown unchanged.

The group name dialog uses the same editor, so it should look blank in the same way. Its save succeeds, because the helm
trims group names.

To verify, paste "a title" followed by a line break into the Rename field in a running app and look at the field, then
save.

Fix: drop a pasted trailing line ending in title fields, and word the refusal for people, for example "A title must be
one line. Remove the line break." The recipe label uses the same field and should keep its behavior, so this should be
the title's own choice.

Confidence: the refusal and its words are confirmed from source. The blank look is likely; it follows from the field's
docs and from the toolkit scrolling to the caret, and was not observed.

Suggested bucket: `other`. It is easy to recover from once understood.

Possible cover: R-EGXWB refuses newlines because a title is a single-line label. It does not accept the hidden text or
the wording. The plan `direct-composer-keys.md` (PR 4) keeps line breaks in fields "whose check must see a line break",
Rename among them, so a fix must be reconciled with it. R-CC888 accepts the refusal for a recipe's label, with a reason,
and that field is not part of this item.
