# A microphone that needs over five seconds to deliver audio is refused, though the spec allows ten minutes

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The spec says each attempt to open a microphone has ten minutes to get its first audio. On the Mac, once macOS accepts
the start request, Farhelm waits only five seconds, then ends the recording with 'The microphone didn't deliver any
audio. Reconnect it or choose another input.' A slow input (a wireless one still connecting, for example) could be
refused although it was about to work.

## Details

Bucket: `other`. The user gets a clear error and can record again. It would be `high` if a common input were shown to
need more than five seconds.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-3/f5`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: FILTER.md's filter for unestablished routes fits the user-visible half (nobody has shown a
device that slow), but the contradiction between code and rule is established, so the finding stays.

Location: `crates/farhelm-desktop/src/voice.rs:751`

`record()` starts `progress` when AudioQueueStart returns (`crates/farhelm-desktop/src/voice.rs:714-715`) and returns
Err once `progress.elapsed()` > 5 s with previous == 0 (`voice.rs:751-754`). The GUI maps that to Failed
(`crates/gui/farhelm-gui/src/voice/controller.rs`, event -> failed): a first start ends with an eight-second error, a
live switch goes to the paused state and its separate ten-minute wait. `CONTRACT/voice-dictation.md` R-2P4J5: 'Each
attempt to open a microphone, including a live switch, has ten minutes to get the first nonempty buffer.'
`crates/gui/farhelm-gui/src/voice/CONTRACT.md` R-22S1P repeats the ten-minute bound. The ten minutes therefore apply
only to time before the start request returns (permission, a blocked open). No rule or doc that names the five-second
limit was found.

The same constant for a stream that has already delivered audio (`voice.rs:755`) is input-loss detection, which R-22S1P
asks for ('Report failure if the input goes away'); that part is not claimed as wrong.

The GUI tests of the ten-minute deadline use a fake recorder, so they cannot see this.

Verify: read those lines beside R-2P4J5.

Fix: either apply the stall limit only after the first buffer and leave opening to the GUI's deadline (the `livn` check
still catches an unplugged device), or have the spec state the shorter native limit and why.

Confidence: the contradiction is confirmed from source; that real devices take that long is an unverified premise.
