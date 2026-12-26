# No Enter key sends feedback from either of its fields

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user types a message in Send feedback and presses Cmd+Enter, which sends in many mail and chat apps. Nothing happens
and nothing says why. They Tab to the one-line contact field, fill it in and press Enter. Nothing happens either. On a
Mac with the default keyboard setting, Tab then skips the Send button, so they need Option-Tab or the mouse. The session
launcher's Initial prompt ignores Cmd+Enter in the same way, although Enter launches from many other controls there.

## Details

`crates/gui/farhelm-gui/src/components/text_input.rs:49-53` documents that the growing text box takes Cmd+Enter
(Ctrl+Enter on Linux) and does nothing with it, and that it reports no `Submitted` event. `FeedbackDialog::new`
(`crates/gui/farhelm-gui/src/feedback.rs:336-346`) subscribes to both fields only to redraw; its comment gives the old
app's behavior as the reason. The dialog's own Enter handler (`crates/gui/farhelm-gui/src/layers.rs:2605`) runs only
while the dialog itself holds focus, and only for an Enter without modifiers.

A fix would report the modified Enter from the growing box and let an owner with one main action run it once per press.
The feedback dialog and the launcher's prompt are the two places with an obvious action. Send's hover help could name
the key.

This is related to the separate finding that a click on the dialog's empty space makes plain Enter send an unfinished
message. A deliberate key for sending would make it easier to drop that accidental one.

Confidence: confirmed from source. Suggested bucket: `other`, a missing convenience. Possible cover: R-BE9N5
(`CONTRACT/session-creation.md`) covers plain Enter in the Initial prompt, and R-HHRNV (`CONTRACT/keyboard-focus.md`)
states that plain Tab skips buttons on macOS. Neither speaks of a modified Enter.

This came from the whole-product user-experience review. It was read from source and not reproduced.
