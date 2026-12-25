# One accidental tap of Right Option records in the background and is sent to the agent after ten minutes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac, dictation is on by default and one short tap of the Right Option key starts a recording that keeps going
without the key. A user who has allowed the microphone before brushes that key, or taps it to begin a symbol and changes
their mind, and turns to a browser or a call. The recording continues while Farhelm is in the background. The only sign
Farhelm gives is the pill and green frame in its own window.

If they do not notice, the recording stops at ten minutes, is uploaded to the agent's machine and is normally submitted.
The agent receives whatever was said in the room and acts on it. In a terminal agent, a half-typed prompt that was
already in the input is submitted with it. The user never asked for any of this and cannot take it back.

## Details

The default is `right-option` (`crates/farhelm-proto/src/voice.rs:6`). `release` turns a press shorter than 300 ms into
hands-free mode (`crates/gui/farhelm-gui/src/voice/controller.rs:239`, `:480-502`). `blur` cancels only a capture that
is not hands-free (`controller.rs:507-511`). When the audio reaches the cap, `event` shows an eight-second note and
calls `surface.attach` (`controller.rs:909-929`), which submits as after Send. Nothing on that path asks whether the
window was active or the user was present.

In a terminal, input typed before the handoff does not hold back Enter. `voice_cap_watches_for_input_from_the_handoff`
(`crates/gui/farhelm-gui/src/session_pane/tests.rs:4539`) pins that. In a directly integrated agent, a non-empty editor
does hold it back. A user who notices and taps the key again also sends the recording; only Cancel or Escape discards
it.

The chain needs the session to stay selected and connected. Enter is withheld if the agent reads Waiting or its status
is unknown. Another key or a click in the terminal joined to the press cancels the recording, so only a clean tap does
this. macOS shows its own microphone indicator, which was not checked.

Verify by reading those lines. A test can tap the key, deactivate the window, finish the stream with `capped: true` and
look at the submitted input.

Fix, any of: do not submit by itself at the limit when the window is inactive or the user has done nothing there since
the tap, and keep the recording for an explicit Send instead; post a notice while a recording runs in the background;
ask for a more deliberate gesture for hands-free mode. An off switch is a separate item,
`dictation-cannot-be-turned-off.md`.

Confidence: confirmed from source for each step. How often people brush the key and miss the pill is a judgment.

Suggested bucket: `highest`, uncertain. Speech that the user did not mean to share is recorded, uploaded and submitted
to a model provider, and that cannot be undone. Every step is confirmed in shipped code, and the only sign Farhelm gives
is in a window the user has left. The doubt is whether triage counts this as a security consequence, since the starting
gesture and the automatic send are both specified and the indicator is correct. If not, this is `high`.

Possible cover: R-6VHWT ("Release sooner to keep recording hands-free") and R-MC1DX (the automatic send at ten minutes)
in `CONTRACT/voice-dictation.md` specify the parts. Neither mentions an accidental tap or accepts it. The plan
`keep-dictated-speech` keeps the automatic send and will add a place where a stopped recording can wait for Send, which
the first fix could use.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
