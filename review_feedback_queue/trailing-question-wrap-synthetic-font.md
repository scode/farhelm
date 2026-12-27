# Question button wrapping tests use fake text measurements

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The sizing tests can miss a button moving or clipping with the actual fonts.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/f2` at `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1873`.

crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1789-1829,1872-1891 use gpui::test for bounds across sizes
and focus-dependent hint wrapping. crates/gui/farhelm-gui/INTERNALS.md:252-258 R-VE9DD explicitly requires real text for
wrapping. Compare the with_real_text_system harness at tests/questions.rs:1698. Move wrapping-sensitive assertions to it
and include combined narrow width and large text.

Suggested bucket: other, test coverage.

Confidence: confirmed.

Possible cover: none

Proposed drop: none

Synthesis: tests/questions.rs:1790-1829 also checks only dock height relative to the whole view, leaving space for
another control sufficient to pass even if transcript space vanished. No message scroll offset is asserted for these
cases. :1837-1865 checks visible bounds without confirming focus. Assert actual transcript viewport, message travel and
focused editor in the relevant profiles. Separate page key tests exercise scrolling in their own profile.
