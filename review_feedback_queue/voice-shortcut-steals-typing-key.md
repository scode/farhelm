# Settings lets the user pick a key they type with as the dictation key, without saying what they lose

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user moves dictation off Right Option and presses Left Shift, Left Command or a chord such as Ctrl+R. Settings saves
it at once and shows the new shortcut. Back in an agent session, typing a capital letter with Left Shift opens the
microphone and loses the letter. With Left Command, the first Command shortcut of each press is lost. With Ctrl+R,
history search no longer reaches the agent and dictation starts instead.

Settings says nothing about this before or after the choice. The effect shows up in a different screen, so the user may
not connect the two.

## Details

`VoiceShortcut::parse` (`crates/farhelm-proto/src/voice.rs:46-108`) accepts every left and right modifier on its own,
and any modified key that is not in `RESERVED_VOICE_SHORTCUTS`, which lists Farhelm's own bindings. `bind_voice` saves
straight away (`crates/gui/farhelm-gui/src/settings/voice.rs:168-185`). The help reads "Hold to talk or tap to start and
stop. Wait for Listening before you speak. Escape cancels a recording." (`settings/voice.rs:22`). At run time the key
that joins a lone modifier is consumed (`actions.rs:809-849`) and a matching chord is consumed by `voice_key_down`.

The shortcut also has no "Reset to default", although the preamble below it has one.

Fix: a line under the control that says what the chosen key no longer does in an agent, for example "Letters typed with
Left Shift won't reach the agent". Refusing the two Shift keys, or asking first, would also do. If a joining key is let
through early in the press (`right-option-typing-loses-character.md`), most of the harm for lone modifiers goes away,
and only chords remain.

Confidence: confirmed from source, not run on a Mac. Suggested bucket: `other`, since the user chose the key and can
choose another.

Possible cover: R-AM5N4 (`CONTRACT/voice-dictation.md`) allows any side-specific modifier or chord. R-TQJ0F says "An
explicit Option or Control chord can take precedence over typing a character or a terminal control sequence." Both
settle what may be chosen; neither says that the user need not be told. R-TQJ0F's sentence does not cover Shift or
Command.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
