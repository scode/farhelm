# Required fields can leave a form impossible to submit despite the automatic decline rule

Reviewed commit: 9796af8970b0245b8712e00e93d5182b02efb93e

## TLDR

A user can be asked for an answer the app will never accept, leaving only dismissal or stopping the turn.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-1/l6` at `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:812-842`.

Commit `9796af8970b0245b8712e00e93d5182b02efb93e` (#6060), using the shared limits from #6059.

R-FW5K0 at crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1537-1545 requires declining limits nothing can meet.
acp/elicitation.rs:466-475,490-527,812-842 checks only text minimum versus maximum and any default. A required date with
a maximum below ten characters cannot pass both checks at
crates/farhelm-proto/src/direct_agent/question.rs:635-639,815-834. A required minimum beyond the entire 60 KiB response
limit likewise cannot pass crates/gui/farhelm-gui/src/direct_agent/question.rs:448-459. The comment at
elicitation.rs:812 acknowledges this gap but the contract does not. Check the format’s possible lengths and minimum
encoded response size before admitting a form. acp/tests/questions.rs:973 covers inverted bounds only.

Suggested bucket: other, invalid constraints on uncommon forms with decline available.

Confidence: confirmed by source inspection.

Possible cover: questions-2/l3 is the same defect, including both examples. Consolidate under #6060 because its schema
admission activates the mismatch.

Proposed drop: none

### questions-2/l3 — Farhelm asks the user to fill in forms that no answer can satisfy

`crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:814`

Commit `9796af8970b0245b8712e00e93d5182b02efb93e`

Farhelm asks the user to fill in forms that no answer can satisfy

Confirmed l3. crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:466,814-845 checks only crossed length
limits for text. A required date with a maximum below ten characters and no default passes, but
crates/farhelm-proto/src/direct_agent/question.rs:635-640,799,816 requires both the length and YYYY-MM-DD. A required
text minimum above the entire 60 KiB response budget (52,302) also cannot fit. acp.rs:4412-4450 holds the form instead
of declining as R-FW5K0 requires. Test a_form_farhelm_cannot_show_as_meant_is_declined covers crossed bounds only for
text. Include format lengths and the minimum encoded size of required answers in admission checks.

Suggested bucket: other, exceptional form leaves only manual decline or cancellation

Confidence: confirmed by source inspection only.

Possible cover: questions-1/l6 duplicates both cases. Retained because the implementation comment at elicitation.rs:812
does not narrow R-FW5K0.

Proposed drop: none
