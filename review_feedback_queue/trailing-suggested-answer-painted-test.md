# Suggested-answer test checks screen-reader labels but discards the painted text it promises to verify

Reviewed commit: 03639bf832dea144f7574c4cbbd17d4db79e3f32

## TLDR

A form could stop visibly spelling out a hidden character in a suggested answer while its screen-reader label remains
correct, and the test would pass.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-1/l7` at `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1537`.

Source inspection resolves the lead. crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1523–1568 discards the
first member of painted() throughout, despite claiming both presentations. direct_agent/tests.rs:400–410 separates drawn
strings from labels. direct_agent/view/question_dock.rs:1464–1466 and :1170–1183 render a HostSentence whose
accessible_name and drawing supply separate outputs at crates/gui/farhelm-gui/src/host_text.rs:1595–1602,1634–1640. A
drawing-only substitution preserving label and bounds would satisfy these assertions and the companion geometry checks
at questions.rs:1590–1613. Retain the frame texts and check for visible escaped notation in the short and second-line
cases and its removal after replacement. No current presentation failure inferred.

Suggested bucket: other, regression test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
