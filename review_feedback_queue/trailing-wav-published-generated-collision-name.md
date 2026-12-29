# A WAV published under a generated collision name reaches Codex as a text path instead of audio

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

When the host runs out of numbered filenames for a recording, a voice prompt can send the transcription instructions
without the audio, even on an audio-capable model.

## Details

Review codex-4/l13 at 88d4fd3346988017f7e2ef337539e8392c5fb834

CONTRACT/voice-dictation.md:386-390 and crates/gui/farhelm-gui/src/terminal/attachments.rs:1365 use voice-<n>.wav. In
crates/farhelm-supervisor/src/, service/uploads.rs:1362 publishes via attachments.rs:310-321. If the original and 1,000
numbered variants are occupied, the remaining names have no extension (attachments.rs:114,274-282).
direct_agent/codex/input.rs:144-161 classifies the published path by extension alone, so the file becomes text and also
misses the WAV refusal if support changed while queued. See CONTRACT/harness-codex.md:288-291 and
direct_agent/CONTRACT.md:2745-2748. Trace the first generated candidate through parts. Preserve a known short WAV suffix
on collision fallback for typed uploads or retain the original type at publication. Do not rely on viewer recording
metadata (R-Q6JN1).

Suggested bucket: other. Extreme name collision pressure, file retained. Confidence: confirmed from source for collision
fallback and dispatch, no execution.

Possible coverage: generated names are permitted, but no media exception found.
