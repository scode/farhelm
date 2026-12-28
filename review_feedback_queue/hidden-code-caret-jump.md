# Completing a hidden-character code in the middle of a prompt can move the caret several characters into the following text

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Completing a hidden-character code in the middle of a prompt can move the caret several characters into the following
text

## Details

### Source from `messages/f1`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99

Location: `crates/gui/farhelm-gui/src/components/text_input.rs:946`

Paths under crates/gui/farhelm-gui/src. launcher/view/shown_text.rs:201 and templates/editor.rs:562 respell after edits.
Inserting the final digit before the existing closing bracket of <U+000A> makes components/spelling.rs:45-72 decode the
full token into one newline in a multiline field. The prefix before the caret lacks the closing bracket and remains
seven bytes long. components/text_input.rs:946-54 sets that offset on the shortened string, so subsequent typing lands
six bytes into an ASCII suffix long enough to contain it. Map offsets while transforming the full text and check caret
position for a token spanning the edit.

Suggested bucket: other, unusual but incorrect editing position

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
