# Number answers can silently change before submission when integers fall outside the JSON library’s exact range

Reviewed commit: a3453aaa12b4232df2213def6e007611ddef64a4

## TLDR

A user entering a large whole number in a Number field can send a different number to the agent without a validation
error.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-1/l3` at `crates/farhelm-proto/src/direct_agent/question.rs:236-237,747-767`.

The protocol uses serde_json::Number. Cargo.toml:196 enables float_roundtrip, which preserves doubles, not arbitrary
integers. crates/farhelm-proto/src/direct_agent/question/tests.rs:614-650 explicitly skips the first integer below
i64::MIN because it rounds to its neighbor. The desktop parses edited text directly to this type
(crates/gui/farhelm-gui/src/direct_agent/question.rs:380-387,431-448). The bounds comparison sees only the rounded
number, and crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:973 forwards it. R-YC4WY allows a one-field
submission without a review screen. Reject lossy integer conversions before discarding the original text or preserve
exact numbers throughout, including schema limits and defaults. Cover the test’s skipped boundary at input conversion
and account for R-7KWMV.

Suggested bucket: other, silent wrong answer for unusual numeric inputs

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none

### questions-4/f4 — Number fields can silently round a typed whole number before validation

`crates/gui/farhelm-gui/src/direct_agent/question.rs:380`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

A large whole number can reach the agent as a different answer.

crates/gui/farhelm-gui/src/direct_agent/question.rs:380-387,431-459 parses Number with serde_json before checking
bounds. Cargo.toml:196 uses float_roundtrip. crates/farhelm-proto/src/direct_agent/question/tests.rs:625-629 explicitly
skips the rounded neighbour of i64::MIN. Compare that exclusion with the direct single-field submission path. Reject
lossy conversion while original text is available. The separate Integer branch uses checked parsing.

Suggested bucket: other, unusual numeric boundary.

Confidence: confirmed by source.

Possible cover: questions-1/l3 covers the same issue upstream. Consolidate with it.

Proposed drop: none
