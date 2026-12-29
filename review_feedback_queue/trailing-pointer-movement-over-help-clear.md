# Pointer movement over help can clear a field selection even when no help text was selected

Reviewed commit: 65a90984e2df4c64f00ac571c172c563b14fbcd8

## TLDR

A click with slight movement on a switch explanation can cancel the selected text in a still-focused field. Typing then
inserts at the caret instead of replacing the selection.

## Details

Review settings-4/l7 at 65a90984e2df4c64f00ac571c172c563b14fbcd8

Under crates/gui/farhelm-gui/src, components/selectable_text.rs:45-61 takes the first nonempty geometry snapshot as a
selection, immediately dispatching UnselectFieldText. components/text_input.rs:935-949,2400-2402 collapses the ranges.
In gpui-base 1.1.0 src/text_selection.rs:4388-4410,3032-3054,3114-3137,2426-2438 any left movement with distinct points
over text publishes geometry. But lines 551-565,890-912 select a glyph only when its center is spanned. A small vertical
movement on one line between centers gives no selected characters. Compare hosts/settings/tests.rs:553-584 with a
movement spanning no glyph, checking the destination selection before Copy. Require actual selected characters before
releasing field selection, while still detecting a later extension of the same drag to real text.

Suggested bucket: other, minor editing surprise. Confidence: confirmed by source only.

Possible coverage: R-2743Q covers copying. No explicit acceptance found. components/selectable_text.rs:24-25 intends a
click selecting nothing to leave the editor alone.
