# The recording pill says "System Default" but never which microphone that is

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with a headset, a webcam and a laptop dictates a prompt, and the recording is silent or muffled because macOS is
using another microphone than they think. The recording pill reads "System Default". The microphone menu lists "System
Default" and the devices, without marking which one is the default now. Settings says only that it follows the Mac's
input setting. To find out which microphone was used, they have to leave the app and look in macOS.

## Details

`Controller::open` (`crates/gui/farhelm-gui/src/voice/controller.rs:795-810`) enumerates the devices and then sets the
label to "System Default" when no input is pinned. The menu (`voice/overlay.rs:474`) and the picker in Settings
(`settings/voice.rs:271-275`) use the same bare words. The desktop recorder resolves the actual default input when it
starts (`crates/farhelm-desktop/src/voice.rs:438-456`), but `InputDevice` carries no mark for it.

Fix: let the recorder report the current default, and show it, for example "System Default (MacBook Pro Microphone)", in
the pill, the menu and Settings. The name is external text and needs the same escaping as the other device names
(R-07RYQ).

Confidence: confirmed from source. Suggested bucket: `other`.

Possible cover: R-EF4P7 (`CONTRACT/voice-dictation.md`) says "Show the input", which arguably asks for this. R-PPJJJ and
R-WJQ5D cover choosing and resolving the input, not naming the default.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
