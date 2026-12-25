# Typing a character with Right Option in an agent opens the microphone and loses the character

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Many Mac keyboard layouts need the Option key for everyday characters. On a German keyboard `@`, `[`, `]`, `{`, `}` and
`|` are typed with it, and on a Polish one the accented letters are. Farhelm uses the right-hand Option key for
dictation by default. A user who types `[` with Right Option in Claude Code's prompt sees a recording pill flash up and
vanish, and the character never arrives. Letting go and trying again gives the same result.

The first time, macOS also asks for microphone access that the user did not request. Shortcuts such as Right
Option+Backspace lose their first press in the same way. Left Option works, but nothing in the app says so or explains
where the characters went.

## Details

The default is `right-option` (`crates/farhelm-proto/src/voice.rs:5-6`, whose comment says "The other Option key stays
available for ordinary typing"). `voice_modifiers` starts capture on the modifier's press
(`crates/gui/farhelm-gui/src/actions.rs:943-965`). The next key-down goes through `voice_cancellation`
(`actions.rs:809-849`), which cancels the recording and returns true, and `intercept` stops the key there
(`actions.rs:645-662`).

On macOS the character is known at that point. `vendor/gpui_platform_macos/src/events.rs:478-488` fills `key_char` for
Option combinations, and `window.rs` gives such a key to the app first and to text input only if the app did not take
it. The exception is an active Chinese, Japanese or Korean input source, where text input gets the key first and the
character survives.

Only the first key of each hold is lost. If the user keeps Option down and presses the key again, it arrives. It affects
agent terminals and the prompt editor of a directly integrated agent. In a shell tab the character arrives, and
`trailing-lone-modifier-chord-leaves-voice-error-pill.md` covers the message shown there.
`voice_option_chords_cancel_only_a_live_hold` (`session_pane/tests.rs:4019`) pins that Option+Backspace sends nothing
during a hold.

Fix: a key that joins within the first 300 ms or so is a chord, so cancel the recording and let the key through. Consume
the key only once the hold is established, which keeps one-handed cancelling. Not showing the pill or opening the
microphone until then would also stop the flash, at the price of the first syllable. A different default for layouts
that type with Option is another possibility.

Confidence: confirmed from source, not run on a Mac. How many users type with the right-hand Option key is a judgment.
Suggested bucket: `high`, because a default setting breaks ordinary typing for some layouts and does not explain itself.

Possible cover, for triage to judge: R-6VHWT (`CONTRACT/voice-dictation.md`) says "When that key cancels an active hold,
consume the cancelling press and its repeats in Farhelm", and gives no reason. The decision behind it
(`spec-lore/HISTORY.md`, 2026-12-21) is about "a user holding a lone modifier to dictate" who cancels with any nearby
key. There "the maintainer accepted losing ordinary shortcuts, editing and terminal input on the chosen side for that
press". On 2026-12-24 the maintainer confirmed that pressing another key while holding to talk discards the recording.
Neither mentions typing characters, or a user who was not dictating.

It came from the whole-product user-experience review, by reading the source. Nothing was run.

When the microphone could not be opened, the key is left alone and the character arrives. Dead keys go to the text input
first. The user documentation says that the joining key is consumed and does not warn users of layouts that need it. A
test can send the character "@" while key code 61 is down and expect the text to reach the program.
