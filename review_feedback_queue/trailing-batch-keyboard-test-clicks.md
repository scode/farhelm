# Batch keyboard test clicks Skip and Edit and never checks every review field

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Keyboard access to Skip or Edit could break while the batch test still passes.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/f7` at `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:700`.

crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:693-767 promises keyboard-only completion and every field
named on review. It clicks Skip and Edit, checks just one Edit label and omits the Boolean from review assertions. The
exact outgoing values still test submission but do not establish the displayed contents. Use Tab and key activation for
these actions and assert each title with its reviewed answer.

Suggested bucket: other, test coverage.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
