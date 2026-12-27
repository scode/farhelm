# Test named for form copying never copies and discards the settled row’s age

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The test cited for copying form history would still pass if copied answers lost their age or Copy ignored selected
answer text.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l35` at `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:1348`.

crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:1344-1359 R-NZ6AQ adds these obligations and cites
tests/questions.rs:2066-2110. That test only toggles a model drawer. tests/work.rs:549-569 assembles strings without
timing and bypasses the actual clipboard path. Removing .timed at transcript.rs:2519 or the question field at
view.rs:6203 would not affect these assertions or the generic editor cases. Exercise the displayed timestamp through
view.rs:6218-6245 and field selection against a simultaneous transcript selection, then cite those checks.

Suggested bucket: other, misleading test coverage.

Confidence: confirmed by source.

Possible cover: f6 concerns missing field data in the same fixture, distinct from clipboard enforcement.

Proposed drop: none
