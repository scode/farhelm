# Kept-recording summary omits required memory fallback and quit-loss warning

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

The summary promises a recording will survive quitting even when the app has no place to save it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/f5` at `CONTRACT/voice-dictation.md:39-44`.

CONTRACT/voice-dictation.md:39-44 says a kept recording stays across quits and crashes and is saved privately until
delivery or discard. Lines 253-256 instead require keeping speech in memory and warning when the disk cannot take it,
and allow tail loss. A reader implementing only the summary could refuse capture without storage and miss the required
warning and in-memory fallback. Compare crates/gui/farhelm-gui/src/voice/tests.rs:403-445. Point to those specific cases
in the summary. Keep the detail.

Suggested bucket: other, spec inconsistency, no added runtime loss inferred

Confidence: confirmed by text

Possible cover: R-765KA allows general statements of ordinary operation, but omitting the fallback changes the decision
on unavailable storage under the spec review summary check.

Proposed drop: none
