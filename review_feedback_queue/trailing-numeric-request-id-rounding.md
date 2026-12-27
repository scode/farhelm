# Rounding numeric request IDs can misaddress a form reply or make distinct requests end the session

Reviewed commit: 9796af8970b0245b8712e00e93d5182b02efb93e

## TLDR

An agent numbering questions with very large integers can receive an answer under a different number, or see its session
fail for reusing a number it never reused.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-2/l6` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:4014`.

acp.rs:5260-5262,5305-5312 takes the ID from serde_json::Value. The existing parser has float_roundtrip, not exact
arbitrary integers (Cargo.toml:196, crates/farhelm-supervisor/Cargo.toml:51,
crates/farhelm-proto/src/direct_agent/question/tests.rs:625-627). Adjacent integers beyond u64 that round to the same
double are both accepted by fits_rpc_id at acp.rs:6004-6009. The new check at 4014-4018 therefore calls them duplicates.
Even alone, the form stores the converted number at 4428 and echoes it at 4506. Cancellation matches converted values at
4463-4471 too. R-FW5K0 requires the agent's own ID and R-GB1W8 gives no numeric precision exception. Preserve exact
bounded ID values throughout matching, checkpointing and response encoding, or explicitly restrict and reject
unsupported numeric IDs before holding a form.

Suggested bucket: other, uncommon ID range, no evidence of durable loss.

Confidence: confirmed by source and contract only.

Possible cover: questions-1/l3 and questions-4/f4 concern edited number fields. This affects request routing even on a
text-only form. The original parser predates the change, the collision shutdown and form handling do not.

Proposed drop: none

### questions-1/l8 — An inexact numeric request ID can leave the agent waiting after the user has answered

`crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:50-52`

Commit `a3453aaa12b4232df2213def6e007611ddef64a4` introduced QuestionWait.rpc_id, activated for forms by
9796af8970b0245b8712e00e93d5182b02efb93e.

The app can close a form as answered while the agent receives a reply with a different request number and keeps waiting.

R-FW5K0 requires the reply under the agent's own ID. crates/farhelm-supervisor/src/direct_agent/acp.rs:5260,5304-5309
parses the envelope into serde_json::Value before extracting its ID. :6004-6008 admits every Number. The second parse at
acp/elicitation.rs:324-349 only reads parameters and cannot recover the original ID. acp.rs:4427-4429 saves the
converted number, :4496-4525 replies with it and removes the form. Cargo.toml:196 and
crates/farhelm-supervisor/Cargo.toml:51 use float_roundtrip and raw_value, without arbitrary precision. The existing
proto question/tests.rs:625-629 identifies a whole number that rounds to its neighbor. That same conversion before
dispatch changes the ID even with a plain text answer. Preserve numeric IDs exactly through dispatch, comparison,
cancellation, storage and reply, with checkpoint compatibility under R-AE47K, or explicitly bound the supported ID
domain before accepting a wait.

Suggested bucket: other, uncommon ID range with no demonstrated permanent loss.

Confidence: confirmed by source for ID change. A stalled turn depends on the agent matching exact numeric IDs.

Possible cover: l3 shares the conversion mechanism but its field-level fix cannot correct request routing. R-FW5K0's
accepted reuse case requires a second request, absent here.

Proposed drop: none
