# The microphone list closes by itself while the user is choosing a replacement

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses the dictation key while their chosen microphone is unplugged. The pill says "Microphone disconnected.
Choose another microphone or System Default." and offers the list right there. They open the list and look for the right
device. Eight seconds after the message appeared, the pill disappears and takes the open list with it, even with the
pointer on an entry. A click that comes a moment later lands on the terminal.

The other messages that ask for a step, such as allowing the microphone in System Settings, also go after eight seconds,
before some users have finished reading the path.

## Details

`Controller::message` (`crates/gui/farhelm-gui/src/voice/controller.rs:770-785`) schedules the removal once and does not
look at what is open. For an error after device selection, `indicator` draws the picker in that same pill
(`voice/overlay.rs:153-157`, `:292-299`). `open_menu` anchors the popover to it, and a popover closes when its anchor is
no longer drawn (`crates/gui/farhelm-gui/src/layers.rs:25-26`;
`a_popover_follows_its_anchor_and_closes_when_the_anchor_is_gone` in `layers_tests.rs:379`).

The microphone button in the session's details bar still works afterwards, but the reason is gone.

Fix: hold the expiry while the pill's menu is open. Keep errors that ask the user to do something until the next press,
a dismissal or a fixed problem.

Confidence: confirmed from source. Suggested bucket: `other`, since pressing the key again brings the message back.

Possible cover: R-PPJJJ (`CONTRACT/voice-dictation.md`) asks to offer the other microphones "right there". No rule sets
eight seconds or accepts losing the list.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
