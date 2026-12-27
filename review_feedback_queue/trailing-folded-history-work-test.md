# Folded history test promises separation from nearby work but supplies no work

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The history test can pass if a form between two stretches of work stops separating them.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l34` at `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:2030`.

crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:2025-2060 promises that each folded outcome stands outside
surrounding work live and on replay. The input has resolutions alone. Despite the helper comment, :2007-2020 adds no
turn or work. The nearby :2189-2236 includes calls on both sides but compares two live projections both containing the
form, without checking the actual boundaries. Compare CONTRACT.md:534-538 and transcript/work.rs:334. Include a turn
with calls on both sides and assert both distinct headings and the intervening folded row in both projections.

Suggested bucket: other, test coverage.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
