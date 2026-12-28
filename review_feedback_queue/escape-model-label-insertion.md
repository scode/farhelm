# Moving the caret after Escape lets the default label become part of the typed model ID

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

With focus still in the model field, moving to the end before typing can append the new model to “Harness default” and
apply the combined text as a custom model.

## Details

### Source from `launcher/l17`

Change under review: 5bcc2d181ceada540a9257b67b9ded8338041bc2

Location: `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:422`

Source only. Relative to crates/gui/farhelm-gui/src/launcher. CONTRACT/launcher-composer.md:496–498 R-BFTM7 promises the
next text replaces the shown choice. view/model_field.rs:149–153,421–428,545–549 writes the label into the editable
field and selects it once. The field takes Up and Down (:604–608) but retains Ctrl+A and Ctrl+E for MoveHome and MoveEnd
(../components/text_input.rs:1330–1340, ../components/tests/text_input.rs:590–618). Moving the caret collapses the
selection without a text change. On the next edit view.rs:962–971 and view/model_field.rs:358–371 accept the entire
buffer. With Codex chosen, leaving applies the unlisted combined ID through model.rs:188–224 and draft.rs:980–985. Check
typed_model_tests.rs:418–437 with caret navigation before the second input. Keep display-only labels out of editable
text or clear them when navigation starts a new edit.

Suggested bucket: other, requires caret movement, visible and correctable

Confidence: confirmed by source and the installed key bindings, no runtime observation

Possible cover: none

Proposed drop: none
