# Date-time fields accept a leap second in the middle of a UTC month

Reviewed commit: a3453aaa12b4232df2213def6e007611ddef64a4

## TLDR

A date-time the agent cannot interpret can pass validation and leave the form marked answered.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-1/l7` at `crates/farhelm-proto/src/direct_agent/question.rs:875-878`.

crates/farhelm-proto/src/direct_agent/question.rs:190,836-878 declares RFC 3339 yet accepts second 60 whenever the
offset-adjusted clock is in the last minute of any UTC day.
[RFC 3339 section 5.7](https://www.rfc-editor.org/rfc/rfc3339#section-5.7) permits that second only at the end of a
month with an insertion. The modulo discards the day carry, and is_date independently checks only calendar validity.
Compare the valid offset cases in question/tests.rs:673-675 with a mid-month UTC day, which the tests only check at an
earlier hour. Both GUI question.rs:448 and supervisor acp.rs:4500-4510 trust this shared check. Validate the UTC date as
well as minute against leap-second rules, keeping the offset rollover cases, and follow R-7KWMV when changing
acceptance.

Suggested bucket: other, rare validation error.

Confidence: confirmed by source and standard only.

Possible cover: none

Proposed drop: none
