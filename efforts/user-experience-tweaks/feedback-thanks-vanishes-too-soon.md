# The confirmation that feedback was sent disappears after a second and a half

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Send. On a slow connection the button says "Sending…" for up to 15 seconds, so they look at another
window. When the send succeeds, the dialog shows a one-line thanks for a second and a half and closes itself. The user
comes back to an app with no dialog and no sign of what happened. A closed dialog does mean success, since a failure
stays open, but nothing tells them that. Someone who reads slowly or uses magnification can miss the sentence while
watching.

## Details

`THANKS_SHOWN` is 1,500 ms (`crates/gui/farhelm-gui/src/feedback.rs:79`). `settle` starts the timer when the answer
arrives and closes the dialog when it ends (492-495); it does not check whether the window is active. The sentence is
"Thanks. Your feedback is on its way to Farhelm's maintainer.", about ten words. Focus has just moved to the footer's
Close button, which then disappears. The module docs (lines 41-44) record that the old app announced the success once
more after its dialog closed and that this was not ported.

To verify, read `settle` and the constant. The 15 seconds are `FORWARD_TIMEOUT` in
`crates/farhelm-helm/src/feedback.rs`.

A fix could leave the thanks up until the user closes it, since the Close button is already there and focused. Keeping
the timer but making it longer and running it only while the window is active would also do.

Confidence: confirmed from source. Suggested bucket: `other`, because nothing is lost and the user can work out the
result. Possible cover: R-MQZ1J (`CONTRACT/feedback-announcements-help.md`) says that on success the dialog thanks the
user and closes. A fix that waits for the user would need that rule reworded.

This came from the whole-product user-experience review. It was read from source and not reproduced.
