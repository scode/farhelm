# Session-limit feedback test checks focus on return but misses the handoff it promises

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A feedback dialog that opens without focusing the expected field could pass the new test.

## Details

Review report trash-1/f5 on 0b34cb37e7cb4d1257e566db8c829c3d42017a03

crates/gui/farhelm-gui/src/rail_notices/tests.rs:396-400 promises a focus handoff. Lines 455-465 verify the panel closed
and Cancel exists, then use a mouse click to dismiss and check the bell afterward. Neither existence nor the return
target distinguishes correct initial focus from a different focused control in the dialog. Check the feedback dialog's
intended initial focus after opening, before Cancel.

Suggested bucket: other, test coverage. Confidence: confirmed by source.

Possible cover: ordinary feedback tests use a separate launcher.

Proposed drop: none
