+++
summary = "The microphone recorder boundary, audio level, WAV framing and lone modifier tracking for voice prompts."
depends = ["vendor","crates/gui/farhelm-gui/src/layers"]
implements = ["desktop-chrome-and-ui"]
implements_rules = ["R-07RYQ"]
+++

# Voice prompts

The desktop app supplies `VoiceRecorder`. The GUI can exercise the same contract with a fake recorder, including when
permission takes longer than the user holds the key.

## Summary

- R-WJQ5D: Query inputs on demand and at start. Resolve System Default or match the pinned UID. Report a missing or lost
  device without switching inputs. Display names follow R-07RYQ.
- R-22S1P: Only the first nonempty PCM buffer signals readiness, even if silent. Publish RMS atomically without
  per-buffer redraws. Report input loss. Cancellation discards audio and prevents a late grant from starting capture.
- R-EX0PX: Frame mono 16 kHz signed 16-bit little-endian PCM in memory with a 44-byte WAV header. Keep the first
  9,600,000 samples and signal when the ten-minute cap is reached.
- R-QSGV2: Track the configured physical side through release. Any intervening key immediately cancels the gesture and
  leaves the chord to its usual recipient.

## Rules

### R-WJQ5D: Input selection

System Default resolves to the current default input. A specific choice follows the device UID across enumeration
changes. Two devices can have the same name. A missing device or disconnect during capture must never silently switch
the recording to a different input. Treat device names as external text when displaying them (R-07RYQ).

enforced_by: review

### R-22S1P: When the user can speak

A successful permission request or queue start says nothing about whether samples are arriving. A buffer of silence
counts. Publish the latest RMS level through an atomic slot so the GUI can sample it without a redraw per buffer. Report
failure if the input goes away. Cancelling must also prevent a late permission grant from starting a recording.

enforced_by: test:tests.rs::level_tracks_only_latest_buffer, review

### R-EX0PX: One format and one duration limit

Count samples so time spent opening the microphone costs no recording time. Keep up to 9,600,000 samples, including the
prefix of the last buffer that fits, and signal the limit. The GUI frames the samples in a WAV with a 44-byte header and
little-endian sample data. No local file is needed.

enforced_by: test:tests.rs::wav_preserves_signed_samples, test:tests.rs::ten_minute_limit

### R-QSGV2: A modifier used in a chord

Track the physical modifier from press to release. The aggregate Option flag alone cannot distinguish Left Option from
Right Option. A second key disqualifies the press immediately, even if that key is released before the modifier. The
tracker leaves the chord to its usual recipient.

enforced_by: test:tests.rs::modifier_edges_require_a_clean_pair,
test:tests.rs::modifier_overlap_disarms_until_all_released
