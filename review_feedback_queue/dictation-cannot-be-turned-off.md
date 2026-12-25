# Dictation cannot be turned off, so its key keeps opening the microphone or showing errors

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some Mac users never want to dictate. Farhelm still opens the microphone whenever they press Right Option in an agent
session. Settings, General, Voice has "Change shortcut" but no way to turn dictation off or clear the key, so they have
to give up some other key instead.

A user who refuses microphone access is not left alone either. Every later press of the key on its own shows "Allow
Farhelm to use the microphone in System Settings" for eight seconds, and the only advice is to grant what they refused.

## Details

`VoiceShortcut::parse` (`crates/farhelm-proto/src/voice.rs:46-108`) accepts a lone modifier, a chord or F5 to F12, and
has no value for off. An unset preference means the default (`crates/gui/farhelm-gui/src/voice/controller.rs:77-79`,
`settings/voice.rs:196-202`). The shortcut's row in Settings has one button.

After a refusal, each press opens a capture. The recorder's worker calls `authorize`, which returns the denied message
at once (`crates/farhelm-desktop/src/voice.rs:252-279`), and `Controller::message` shows it for eight seconds
(`controller.rs:748-785`). If another key arrives before the refusal does, the capture is cancelled instead and that key
is swallowed (see `right-option-typing-loses-character.md`).

Fix: an Off choice beside Change shortcut, stored as its own value so that it differs from unset, and handled on import
as well. After a refused microphone, stop reacting to a lone modifier until the user turns dictation on again. The help
should also say that the chosen key no longer types characters in an agent.

Confidence: confirmed from source for the missing value and the repeated message; the order of refusal and next key is
likely. Suggested bucket: `other`, since moving the shortcut to a function key or an unusual chord is a workaround. It
weighs more as long as the default key swallows typed characters.

Possible cover: R-AM5N4 (`CONTRACT/voice-dictation.md`) specifies rebinding and R-TQJ0F the preference's grammar.
Neither mentions turning dictation off or says why it is not offered.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
