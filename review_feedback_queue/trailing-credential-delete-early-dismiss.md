# Credential Delete dismisses confirmation before the helm can refuse it, contrary to the fallible-answer contract

Reviewed commit: d2cdfd6137ed1470c1af64c1dac66b467bfc7e34

## TLDR

A refused deletion returns to the editor. Retrying requires opening the question again.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/l4` at `crates/gui/farhelm-gui/src/settings/credentials/editor.rs:301`.

Under crates/gui/farhelm-gui/src, settings/credentials/editor.rs:301-309 uses ask_inline. prompt.rs:1751-1758,889-897
closes before dispatch. The refusal at editor.rs:351-355 appears in the editor. settings/credential_tests.rs:1203-1210
expects focus on the original Delete and reopens the question. prompt/CONTRACT.md:422-430 R-GYPW2 requires freezing
answers until completion and showing refusal in the question. Use ask_inline_fallible with settlement on all paths or
clarify R-GYPW2 if consent alone completes this answer and Settings owns the fallible operation. Check the existing
refusal test against that decision.

Suggested bucket: other, contract conflict and extra retry step, editor keeps the draft.

Confidence: confirmed source divergence from literal rule, not executed.

Possible cover: R-PEX44 keeps editor, R-0SXH8 waits on close, neither specifies early question dismissal.

Proposed drop: none
