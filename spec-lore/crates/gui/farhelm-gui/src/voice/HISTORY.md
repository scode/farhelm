# History: crates/gui/farhelm-gui/src/voice

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-25 (R-22S1P, R-37E83) The maintainer adopted the council's reserved recommendation in
  `product-council/decisions/2026-12-25-keep-dictated-speech-review.md` to preserve the earlier recording on Cancel or
  Escape during a continuation. The earlier stop belongs to the recording across input switches. Restoring its host path
  before shortening the file could leave the next Send silently omitting audio after a crash.

- 2026-12-26 (R-37E83, R-06NS4) GPUI blocks the main thread while it waits for quit handlers. Running the entire writer
  in the background lets it finish queued deletions in that time, even if a recording's own writes are still queued.
  This follows the council's recommendation in `product-council/decisions/2026-12-25-keep-dictated-speech-review.md` and
  the maintainer's approval of the `dictation-kept-recording-follow-ups` plan.

- 2026-12-26 (R-37E83) A normal stop can save its reason after a failed append. The optional `incomplete` field keeps
  the warning through that stop and later continuations, without another write to a disk that just refused one. This
  follows the council's recommendation in `product-council/decisions/2026-12-25-keep-dictated-speech-review.md` and the
  maintainer's approval of the `dictation-kept-recording-follow-ups` plan.

- 2026-12-24 (R-22S1P): the maintainer chose to fix the rare cases where Farhelm "would act wrongly or leave you stuck".
  Send waiting without end for macOS to close the microphone is one of them. Nobody has seen macOS hang there. The
  planner chose the ten seconds, because closing can be slow and a report that comes too early costs another Send, and
  chose to keep the recording without sending it, because its last moment may be missing. Source: triage outcome
  `voice-send-waits-forever-for-microphone.md`, plan `voice-stops-and-sends`.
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
