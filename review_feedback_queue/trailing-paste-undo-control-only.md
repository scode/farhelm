# One-line paste test checks Undo only on the control case that bypasses trimming

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

The new test could pass even if users could not undo a paste that removed a trailing newline.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `patches-2/l5` at `crates/gui/farhelm-gui/src/components/tests/text_input.rs:743-766`.

The test promises one undo per paste at lines 728-731. Each iteration resets the field, but only after the loop does the
test press Undo. The final plain value at line 749 has no newline so
crates/gui/farhelm-gui/src/components/text_input.rs:1431-1437 returns false and skips the new replacement path. Move the
Undo and restored-text assertion inside the loop for both field types.

Suggested bucket: other, a coverage defect only.

Confidence: confirmed from source, no runtime breakage inferred.

Possible cover: related GUI test review may also report.

Proposed drop: none.

### gpui-1/l3 — Single-line paste test checks Undo only for the fallback path

`crates/gui/farhelm-gui/src/components/tests/text_input.rs:765`

Commit `4807269dc35b24926d0978906709890a7981b099`

The test would miss a regression where Undo fails to restore selected text after pasting a value copied with its line
ending.

Source confirms the lead. crates/gui/farhelm-gui/src/components/tests/text_input.rs:730,743-766 promises each paste is
undone at once but resets the field on every iteration and undoes only the last plain paste.
components/text_input.rs:1432-1436 returns false for that case, bypassing the new replace call entirely. Move Undo and
its assertion inside the inner loop so each custom replacement is checked. No runtime failure claimed.

Suggested bucket: other, test coverage only.

Confidence: confirmed.

Possible cover: none

Proposed drop: none
