# The supervisor attach summary omits the split between waiting forms and resolved history

Reviewed commit: a3453aaa12b4232df2213def6e007611ddef64a4

## TLDR

A maintainer following the attach summary could replay a live question event and make a reconnecting viewer reject its
snapshot.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-1/f1` at `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:689-695`.

R-ZE9PQ says “Phase, queue and turn uncertainty changes are live only. The snapshot supplies all three” but :1831-1832
adds “QuestionRequested and QuestionResponseRefused are live only and never enter the transcript. QuestionResolved
does”. Keeping QuestionRequested in history instead of carrying pending state breaks
proto/src/direct_agent/CONTRACT.md:232-240 R-6A50T and fails proto/src/direct_agent/tests.rs:1160-1177. The
implementation filters the live events correctly (supervisor src/direct_agent/transcript.rs:1525-1578 tests that).
Replace those two summary sentences with “The snapshot supplies phase, queue, waiting forms and turn uncertainty,
including lost continuity without a retained gap. Changes to phase, queue and uncertainty, question requests and
response refusals are live only. Keep question resolutions in history.” Retain the following timing rule.

Suggested bucket: other, summary omission only.

Confidence: confirmed by source.

Possible cover: R-6A50T states the corresponding wire obligation, but R-ZE9PQ adds this requirement only in detail.

Proposed drop: none
