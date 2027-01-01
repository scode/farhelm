# A kept recording masks a missing pending-upload guard in the Compact test

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test would stay green if users could compact while an ordinary file was still uploading.

## Details

Review report compact-3/f1 on ce7c5b574033db91dae78725839a75b042344618

Under crates/gui/farhelm-gui/src/direct_agent/, tests/slash_menu.rs:334-345 uses voice_upload and asserts a kept
recording. view/compact.rs:62-70 rejects that recording even if the outstanding upload check disappears. The shared
refusal always mentions uploads. The eventual chip proves retention but does not distinguish the guards. Check an
ordinary upload in flight with no kept recording, chips or pending settings, verify the draft and no control input
before completing it, then check chip retention.

Suggested bucket: other, coverage gap only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
