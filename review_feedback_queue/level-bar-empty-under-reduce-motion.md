# With Reduce Motion on, the microphone level bar stays empty, as if nothing were heard

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The recording pill has a small bar that shows how loudly the microphone hears the user. With macOS's Reduce Motion
setting on, the bar is drawn empty for the whole recording. The user sees `Listening` beside a bar that never fills,
speaks louder, switches microphones, and concludes that dictation is broken, although the recording is fine. A muted
microphone looks exactly the same.

The same empty bar appears during a hands-free recording when the Farhelm window is visible but another app is active.

## Details

`indicator` (`crates/gui/farhelm-gui/src/voice/overlay.rs:113`, `:131-140`) reads the meter only when the window is
active and motion is not reduced, and uses 0 otherwise. `draw` (`overlay.rs:257-279`) still paints the 52-pixel track
and gives the fill a width of `rms.sqrt()`, which is zero.

Fix: without animation, refresh the level with the one-second clock that already drives the elapsed time, or leave the
bar out when it has no reading to show.

Confidence: confirmed from source. Suggested bucket: `other`, since it affects a minority setting and dictation still
works.

Possible cover: R-EF4P7 (`CONTRACT/voice-dictation.md`) says "Show the input, elapsed seconds and RMS level" and "stay
static under reduced motion". It does not say that the level should read as silence.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
