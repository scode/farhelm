# Pasting Windows text from another app on Wayland can erase the entire form field’s Undo history

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Pasting Windows text from another app on Wayland can erase the entire form field’s Undo history

## Details

### Source from `messages/l4`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99

Location: `crates/gui/farhelm-gui/src/components/text_input.rs:1635`

Paths under crates/gui/farhelm-gui/src. components/text_input.rs:1149-55,1625-36 reassign the entire field after
insertion, even for replacement of selected text. As documented at :890-93, set_value wipes all history. The same
problem applies to hidden character edits through respell_text at :931-54, which also restores only one caret. Compare
Undo after replacing a selected draft with components/tests/text_input.rs:919 vs :965. Convert before committing the
edit or make the final display change part of the same history transaction, preserving selections. R-5W6NH does not
accept loss of Undo.

Suggested bucket: other, unsaved form edits, limited to edits needing conversion

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
