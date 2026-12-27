# Product and GUI contracts disagree on whether a choice and optional formatted text share one screen

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A choice with an optional date takes separate steps and review even though the product promises one Submit on one
screen.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l6` at `CONTRACT/direct-agents.md:544`.

R-YC4WY in CONTRACT/direct-agents.md:81,544-548 says one choice and one optional text share a screen. R-2TX7X in
crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:1274-1275 requires no format. The latter wins in
question.rs:176-196, where a formatted Text paired with a choice fails single_screen and cannot submit until Review.
Clarify both product passages to specify unformatted text if this is intended. Both detail clauses trace to this commit.

Suggested bucket: other, contract inconsistency with an extra review step.

Confidence: confirmed by source.

Possible cover: R-2TX7X explicitly requires this UI but conflicts with the product detail.

Proposed drop: none.

### questions-4/l1 — Choice with optional formatted text gets steps despite the product’s one-screen promise

`crates/gui/farhelm-gui/src/direct_agent/question.rs:183`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

An optional date alongside a choice forces extra steps.

Corrected to range-end lines. crates/gui/farhelm-gui/src/direct_agent/question.rs:178-190 requires format None, and :834
tests this split for dates. INTERNALS.md R-2TX7X requires this too, while CONTRACT/direct-agents.md:544 says one choice
and one optional text make one screen. Supervisor R-FW5K0 classes email and date as free text. Compare the same pair
with and without date format. Qualify the product rule if the tested exclusion is intended, otherwise align model, test
and internal rule.

Suggested bucket: other, extra steps only.

Confidence: confirmed.

Possible cover: R-2TX7X describes the exclusion without explaining why

Proposed drop: none
