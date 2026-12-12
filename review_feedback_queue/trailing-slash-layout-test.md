# Status-line layout is checked with simulated glyph widths

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Simulated glyph widths leave actual status line fit untested.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l17`, log line 34, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/tests.rs:3949-3977`

TLDR: The check for keeping long settings on one line can miss font-dependent overlap or wrapping.

Details: The status test uses #[gpui::test] and ordinary harness(cx) to judge long-label height and the experimental
mark position. Tip tests.rs:4897-4926 is unchanged. test_support.rs:164-175,532-537 uses the supplied TestAppContext.
crates/gui/farhelm-gui/INTERNALS.md:253-257 R-VE9DD requires real text for wrapping and truncation. Reuse
launcher/view_tests.rs:4037-4046 with_real_text_system as the alignment test at direct_agent/tests.rs:1384 does. This is
an evidence gap, not observed rendering failure.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above.
