# The security key box never tells the user to touch the key

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's SSH key lives on a hardware token. When a host connects, a box appears with a line of SSH jargon, "Confirm user
presence for key ED25519-SK SHA256:..." and only a Cancel button. There is no field and no OK button. A user who does
not recognize the phrase looks for something to press, and the only thing to press stops the sign-in. After two minutes
the box vanishes.

## Details

Suggested bucket: `other`. Users of hardware keys often know the blinking light, and the step can be repeated.

The form draws the prompt as SSH sent it and leaves out the field and Send for a notice
(`crates/gui/farhelm-gui/src/sign_in_form.rs`, about 158-247). Nothing around it adds an instruction. The scene
`sign_in_notice` in `crates/gui/farhelm-gui/src/goldens/sign_in.rs`, about 101-113, shows the exact words.

Fix: head the notice with "Touch your security key to continue" and keep SSH's line below it.

Confidence: confirmed from source for the screen. The SSH wording is taken from the screenshot scene.

Possible cover: R-CVWH9 says that the notice "gives the touch instruction", which this text does not do for somebody who
does not know the phrase, so the rule argues for the fix.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
