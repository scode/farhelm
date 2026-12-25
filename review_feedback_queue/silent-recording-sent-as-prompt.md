# A muted microphone still shows green Listening, and the silent recording is sent as a prompt

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user's headset is muted. They hold the dictation key, see a green "Listening — speak now", talk for a minute and
send. Farhelm uploads a minute of silence and gives it to the agent as a prompt. The agent answers something useless,
and the user has to say it all again. The only sign was a small bar that stayed empty and that nothing explains.

## Details

`Audio::append` (`crates/farhelm-desktop/src/voice.rs:113-123`) counts zero-valued samples like speech, by design, to
know that the microphone is open. After the recording, `crates/gui/farhelm-gui/src/voice/controller.rs:902-909` refuses
only a recording without any samples. The level is measured (`voice/mod.rs:173-188`) and used only to draw the bar
(`voice/overlay.rs:257-273`). A search found no other check for silence.

To verify, feed a buffer of zeros in the voice tests and send. A fix remembers the loudest level of the recording. After
a few seconds without any sound, show "No sound from <microphone>. Is it muted?" in the recording bar, and hold back a
recording that was silent throughout, with a way to send it anyway. The threshold should be close to zero, so that a
quiet voice is never refused.

Confidence: confirmed from source. That a muted headset delivers zeros and not an error is general knowledge and depends
on the device. Suggested bucket: `other`: it is an ordinary slip, and saying it again repairs it.

Possible cover: R-EF4P7 (`CONTRACT/voice-dictation.md`) specifies the switch to green on the first buffer, "even if
silent". It does not discuss sending. R-AM9XZ and the plan `keep-dictated-speech` leave out a stream that stops
delivering audio without an error, which is a different fault. `level-bar-empty-under-reduce-motion` from this review
makes the only hint unreliable for some users.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
