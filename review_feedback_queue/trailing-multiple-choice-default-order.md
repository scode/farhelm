# Submitting an untouched multiple-choice default reorders the answer array

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Accepting an unchanged suggested list can send the options in a different order from the agent’s default.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l21` at `crates/gui/farhelm-gui/src/direct_agent/question.rs:611`.

crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:593-624,704-714,908-918 preserves the supplied array
order. crates/farhelm-proto/src/direct_agent/question.rs:398-405,451-460 accepts distinct offered handles in any order
and :243 specifies ordered delivery. For options x then y with default y then x,
crates/gui/farhelm-gui/src/direct_agent/question.rs:605-612 sorts the rows before any edit. :363-368 sends x then y and
elicitation.rs:975-977 preserves that altered order. INTERNALS.md:1281-1282 promises the declared default. Preserve its
array order until the user changes the selection and display that same order in review. question.rs:939-946 checks
manually toggled choices only.

Suggested bucket: other, array order can matter to the recipient, though selected membership is unchanged.

Confidence: confirmed by source for the reordering. No particular agent reliance on ordering assumed.

Possible cover: question.rs:59 describes internal field ordering but no rule requires reordering a supplied default.

Proposed drop: none
