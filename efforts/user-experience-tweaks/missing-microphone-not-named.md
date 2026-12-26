# When the chosen microphone is missing, Farhelm does not say which one it was

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user chose a headset weeks ago and now works without it. Dictation answers "Microphone disconnected. Choose another
microphone or System Default." with the device shown as "Unavailable". Settings says "Saved microphone unavailable" and
"Reconnect it or choose another microphone". Neither says which microphone is meant, so a user with several devices has
to guess what to plug in.

## Details

The preference holds only the opaque device UID (`crates/farhelm-proto/src/voice.rs`, `VoiceInputDeviceUid`), so the
name is unknown once the device is gone. `Controller::open` starts with the label "Unavailable" and replaces it only
when the device is found (`crates/gui/farhelm-gui/src/voice/controller.rs:796-805`). Settings passes a fixed text for a
value that is not in the list (`settings/voice.rs:296-299`).

Fix: remember the device's name when the user picks it, and show it, for example "AirPods Pro (disconnected)". The
microphone choice stays on this machine and is left out of exports (R-CTAZT), and the name should be too. Show it with
the usual escaping (R-07RYQ).

Confidence: confirmed from source. Suggested bucket: `other`, since choosing another device works at once.

Possible cover: R-PPJJJ (`CONTRACT/voice-dictation.md`) says to report a missing device and offer the others. It does
not ask for the name or accept leaving it out.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
