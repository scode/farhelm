# Escape or a click elsewhere closes the sign-in box and discards the typed answer without cancelling

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is halfway through a long passphrase and clicks a terminal to copy a code, or presses Escape. The sign-in box
vanishes like a menu, and the typed text is gone. The user may think that the sign-in was cancelled. In fact the host
still waits. Opening the box again shows an empty field, and if the user does not, the question expires and the host
needs a new sign-in.

## Details

Suggested bucket: `other`. A few seconds of retyping, unless the user believes the sign-in was cancelled and lets it
expire.

The box is opened as an ordinary menu popover with no hook for being dismissed
(`crates/gui/farhelm-gui/src/sign_in.rs:379-385`), so an outside press or Escape closes it as any menu. Each opening
builds a new form with an empty field (318-385). Neither path sends the form's Cancel, and nothing says that the
question is still open except the attention row.

Fix: keep one form per question while the question exists, so that reopening shows the masked text again. Alternatively
ignore outside presses while the field has text.

Confidence: confirmed from source.

Possible cover: R-D7K2G says that one form lives for one question ID and is dropped when that ID leaves the pending
list, which reads as if the form should survive a closed box. R-KB711 lets an outside press close a popover without
asking it. A fix has to fit both.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
