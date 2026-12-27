# New dictation isolation test checks recording identities but cannot detect mixed audio

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

The test says separate dictations cannot mix, but even a second recording containing both prompts would pass.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/f6` at `crates/gui/farhelm-gui/src/session_pane/tests.rs:5441`.

crates/gui/farhelm-gui/src/session_pane/tests.rs:5437-5468 checks IDs, capacity at start, order and count after two
failures. Both use lose_the_microphone with the same audio, and neither recording's samples are checked. Appending a
copy of earlier samples to a new ID after opening leaves those observations intact. Use distinct samples and verify each
WAV independently. The neighboring Continue test at 5291-5317 checks concatenation only on intentional reuse.

Suggested bucket: other, test precision

Confidence: confirmed by source, no actual mixing inferred

Possible cover: none

Proposed drop: none
