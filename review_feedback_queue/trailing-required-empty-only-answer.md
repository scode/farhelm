# A required empty-only answer without a default has no selectable value

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Likely, based on source inspection. The only valid answer may be empty, yet the form treats it as missing and blocks
submission.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/f5` at `crates/gui/farhelm-gui/src/direct_agent/question.rs:363`.

crates/gui/farhelm-gui/src/direct_agent/question.rs:333-346,363-369,389,587-605 permits an empty answer only from an
empty default, per R-2TX7X. crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:812-842 permits a zero maximum
length or item count with no lower bound. Check required text with a zero maximum and no default. A nonempty answer is
too long, deletion leaves the required answer missing. Decline such requests on admission or provide deliberate empty
entry and update the rule.

Suggested bucket: other, unusual limits with dismissal available.

Confidence: likely pending zero limit admission check.

Possible cover: questions-1/l6 covers related impossible limits. Distinct from f1, which requires an empty default.

Proposed drop: none

Synthesis: Confirmed. acp/elicitation.rs:492,595,728-733 accepts zero via as_u64, proto
src/direct_agent/question.rs:615-637,684 rejects missing and rejects any nonempty entry. No inversion needed. This
differs from impossible schemas because the protocol itself can express the valid empty answer.
