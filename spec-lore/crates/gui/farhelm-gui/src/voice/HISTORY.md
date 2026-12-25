# History: crates/gui/farhelm-gui/src/voice

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-24 (R-22S1P, R-EX0PX, R-06NS4, R-37E83): the maintainer chose to keep dictated speech, saved privately on the
  user's computer, until it is delivered or discarded (R-2P4J5). A timeout, a failed microphone and Quit no longer
  discard audio, and a local file is needed after all. One holder for every recording, rather than one copy of the
  handover in each view and queue, is the planner's design. Source: triage outcome
  `lost-microphone-discards-dictation.md`, executed by the `keep-dictated-speech` plan.
- 2026-12-24 (R-22S1P): the same decision covers interruptions. A lost target, a suspended host and a reset used to
  discard the audio like a cancellation. Source: triage outcome `dictation-lost-when-agent-exits.md`, executed by the
  `keep-dictated-speech` plan.
- 2026-12-24 (R-37E83): the holder also owns a recording's upload, so that no view has to outlive it. Uploads used to
  belong to the terminal's or chat view's attachment queue, which went away with the view and took the audio along.
  Source: triage outcome `failed-voice-upload-loses-recording.md`, executed by the `keep-dictated-speech` plan.
