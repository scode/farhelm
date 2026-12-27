# Whitespace-only ntfy token shows an unsaved form with no changed field

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

Entering only spaces for a token on the same server prompts a needless save without marking any field as changed.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `gpui-1/l4` at `crates/gui/farhelm-gui/src/settings/ntfy.rs:824`.

Synthesis narrows attribution. Raw comparison predates the upgrade. This commit made blanks count as no token in Save
and removed the field's edited dot, but left that comparison intact. In
crates/gui/farhelm-gui/src/settings/ntfy.rs:763-771 typing retains spaces. Lines 251-261,799-802,990,1288-1298 use
trimmed text. Lines 808-833 still compare raw forms for the footer, close and Send test warning. The test at 1586-1599
exercises only Save. Compare forms with the typed token normalized too, retaining explicit Clear and changed-server
handling, and check footer, caption and close together. See CONTRACT/settings-and-preferences.md:84-94 R-EV4ZQ, R-2743Q
and R-NS0X3.

Suggested bucket: other, inconsistent indicators and unnecessary confirmation.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
