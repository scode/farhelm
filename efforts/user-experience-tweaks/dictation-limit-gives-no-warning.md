# Dictation stops and sends itself at ten minutes, and nothing in the app says so beforehand

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user dictates a long brief hands-free. The recording pill shows only a growing time. At ten minutes the recording
stops, uploads and is normally submitted to the agent, in the middle of a sentence. This is the first time the app
mentions a limit, and the note is gone after eight seconds.

Someone looking at another window keeps talking to a closed microphone while the agent starts on half a brief.

## Details

The recorder ends the capture at the cap. `Controller::event` (`crates/gui/farhelm-gui/src/voice/controller.rs:909-929`)
shows "10-minute limit reached. Preparing your recording for upload." through `message`, which expires after eight
seconds (`controller.rs:770-785`), and calls `surface.attach` at once. The pill draws elapsed time as `m:ss` with no
limit and no change near the end (`voice/overlay.rs:253-288`). The help in Settings, General, Voice
(`settings/voice.rs:22`) does not mention the limit. The website's page on working in a session does.

What was recorded is kept and sent. Only later speech is missing. Verify by reading those places; no test covers a
warning, because there is none.

Fix: show the limit during the last minute, for example `9:12 / 10:00` or "1 minute left", and leave a notice that stays
when the limit is reached while the window is inactive. Mention the limit in the Voice help.

Confidence: confirmed from source. Suggested bucket: `other`, since few dictations last ten minutes and nothing recorded
is lost.

Possible cover: R-MC1DX (`CONTRACT/voice-dictation.md`) says "At ten minutes of audio stop and send what was recorded
with a brief notice." It does not say that the missing warning is accepted. The plan `keep-dictated-speech` settles that
"The ten-minute audio limit still sends by itself", so the automatic send itself is not in question here. It adds no
warning.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
