# Opened history test omits the form description it claims to verify and skips a required answer

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

History could silently lose the form description without failing its coverage test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/f6` at `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:2066`.

crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:2063-2109 sets a field description but leaves the form
description absent, so the expected rows cannot catch its removal. It also supplies None for Rename, required by
question.rs:670-679,767-776. tests/questions.rs:52-70 assembles resolutions without validation. Use a real form
description distinct from the field description, assert its row, and answer the required Boolean or make that field
optional. Check against proto question.rs:615-620.

Suggested bucket: other, test coverage.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none

Synthesis: INTERNALS.md:1344-1348 lists the opened-row test for R-NZ6AQ, but tests/work.rs:549-568 drawn reads model
rows and suffixes without invoking copy or rendering an age. tests/questions.rs:2030-2059 likewise checks folded words
and outcomes, with no work around the rows and no age. Neither test can fail when only copy loses the age. Exercise
actual selected text with known timing and surround the folded row with work to verify separation.
