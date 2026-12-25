# Clicking the Model field to correct a custom model ID empties it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user enters a long model ID that is not in the list, or clones a session that has one, and clicks into the Model field
to change one character. The text disappears. Leaving the field brings it back, but while it is visible it cannot be
edited or copied, so the whole ID has to be typed again.

## Details

Bucket: `other`. Only retyping is lost, and leaving the field restores the old choice.

`model_focused` (`crates/gui/farhelm-gui/src/launcher/view/model_field.rs:143-149`) sets the field to empty text on
every focus and opens the list. That suits choosing from the list. A custom ID is not in the list, so the user cannot
get it back into the field for editing. The module docs describe emptying on focus as intended, without mentioning
custom IDs.

Verify: apply a custom ID, tab away, focus the field again and read its text.

Fix: when the chosen model is not in the catalog, keep its text on focus and select it all. Typing still replaces it,
and an arrow key or a click lets the user edit it.

Related: `plans/queue/launch-answers-tell-the-truth.md`, PR 1, changes `model_focused` to keep text that could not be
applied and says it "empties the field only when nothing is kept", so an applied custom ID still disappears after that.
`model-typing-joins-harness-default-label.md` asks that displayed text be replaced when typing starts again, which
selecting the text also satisfies.

Possible cover: none found.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
