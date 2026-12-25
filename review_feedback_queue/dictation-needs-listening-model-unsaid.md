# Nothing in the app says that dictation works only if the agent's model can listen to audio

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

"Dictate a prompt" sounds like speech turned into text. Farhelm does not transcribe. It uploads a sound file and asks
the agent to listen to it. Farhelm offers this for every agent, and with a model that has no audio input it cannot work.

A user speaks a careful two-minute prompt to such an agent. What appears in the terminal is a paragraph about consuming
the prompt "multimodally" and a path to a `.wav` file, already submitted. The agent answers that it cannot listen to
audio, or goes looking for a transcription tool. The words exist nowhere as text. Only the website explains this and
suggests macOS dictation instead, so the user concludes that dictation is broken.

## Details

Places in the app that mention dictation: the row "Dictate a prompt" in Keyboard shortcuts
(`crates/gui/farhelm-gui/src/shortcuts.rs:212`), the help texts in Settings, General, Voice (`settings/voice.rs:22-29`;
the closest is "Farhelm sends this text with the recording"), the microphone picker and the recording pill
(`voice/overlay.rs`). None says that audio is sent as it is, that Farhelm does not transcribe, or that the model must
accept audio. `press_shortcut` (`voice/controller.rs:376-447`) checks the tab, the connection, the host and free
attachment slots.

The website's page on working in a session says it: "Farhelm does no transcription" and "if your model cannot listen to
audio, use macOS dictation instead".

Fix: say the same in the Voice section of Settings and the first time a user dictates. Where Farhelm knows that an agent
cannot take audio, say so before recording. Per-agent knowledge belongs in the places that
`crates/farhelm-supervisor/src/agent_kind/mod.rs` maps.

Confidence: confirmed that the app never says it. Unverified: which supported agents can listen to a WAV file given by
path. If most can, this drops to `other`. Suggested bucket: `high`, because the feature is on by default, its name
promises something else, and the failure costs the whole spoken prompt.

Possible cover: the introduction of `CONTRACT/voice-dictation.md` says "Whether the agent can do that depends on the
agent and model." It states the limit and does not accept leaving the user unaware of it. The entry in `TODO.md` about
agents' native voice modes is a different feature.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
