# The empty permission filter test can pass after losing the evidence it promises to retain

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

The test would miss the current permission information disappearing when a search matches no choices.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-ui/l13 at `crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs:140`.

crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs:137-150 promises retained evidence. Its helper at 739-746
checks focus and the shell, tests.rs:23435-23439 checks only opening, and the remaining assertions check commands and
draft. In slash.rs:1744-1777 the empty menu stays open independently of note creation. Rendering the empty message at
2523-2535 but skipping the note at 2555-2575 for zero entries leaves all checks green. Assert the expected evidence text
on direct-agent-pick-note while the filter is empty, alongside the existing no-dispatch checks.

Reviewer priority — other, coverage gap only. Confidence: confirmed by source inspection, no runtime failure claimed.

Possible overlap — model/f1 is a different test for a focused strip menu with no choices, not a slash filter.
