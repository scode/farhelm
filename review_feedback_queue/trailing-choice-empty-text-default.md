# A choice paired with optional text defaulting to empty always submits the text field

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Users cannot send just their choice when the agent suggests an empty optional note. Even typing and erasing the note
sends a second answer.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l5` at `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1429`.

In crates/gui/farhelm-gui/src/direct_agent/question.rs:178-190 this pair shares one screen. The empty default sets
empty_answers (:586-588), set_typed never clears it (:333-337), and value sends the empty string (:389-390). Only clear
(:340-347) removes it. view/question_dock.rs:1426-1455 offers Clear only for options, and :1695,1782-1788 offers Skip
only for batches. R-2TX7X distinguishes omission from empty and allows clearing the default. The test at question.rs:934
calls clear directly, bypassing its absence from this UI. Preserve untouched defaults but expose omission for optional
text defaults and verify the paired case via the dock.

Suggested bucket: other, narrow incorrect answer semantics with a both-answers notice.

Confidence: confirmed from source.

Possible cover: R-2TX7X permits sending an untouched empty default but does not make it mandatory after clearing.

Proposed drop: none.

### questions-4/f1 — A choice paired with an optional empty text default cannot be sent alone

`crates/gui/farhelm-gui/src/direct_agent/question.rs:389`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

Users cannot omit the optional text if the agent supplied an empty default. Submitting a choice also sends an empty
string.

Updated references after checking the footer. crates/gui/farhelm-gui/src/direct_agent/question.rs:587 sets
empty_answers. :333-346,389 keeps it on deleting typed text. Only clear resets it. view/question_dock.rs:1426-1455
provides Clear selection only for rows, and :1782-1789 only offers Skip on batch forms. Compare the optional choice plus
text example with an empty string default. The pure model test at question.rs:935 calls clear directly, bypassing the
absent control. R-2TX7X distinguishes omission from sending empty. Offer an explicit way to omit the empty default and
keep the text state in sync.

Suggested bucket: other, optional field cannot be skipped.

Confidence: confirmed.

Possible cover: none

Proposed drop: none

Synthesis: Exact overlap with questions-3/l5 and questions-5/l5. R-2TX7X permits retaining the default until cleared.
Only the missing omission control is at issue. No change of bucket.

### questions-5/l5 — A choice paired with optional text cannot omit the agent’s empty default

`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1426`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

A user who wants to send only the choice cannot clear an optional text answer when the agent suggested an empty string.
Even typing and deleting leaves both answers going out.

At HEAD crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:602-611,1426-1455,1782-1786, Clear selection only
exists for options and Skip only for batches. Trace an optional unformatted text with an empty default beside a choice.
crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:801,874 preserves that default. In
crates/gui/farhelm-gui/src/direct_agent/question.rs:586-588,333-347,389-390,426-448,469-470 only explicit clear removes
empty_answers, so the optional field is sent as present even after deletion. The Both notice tells the user but offers
no way to omit the text. The test at question.rs:934 calls clear directly, bypassing the missing control. Provide an
explicit omit action for this case and keep the input state synchronized, then verify content has just the choice.

Suggested bucket: other, bounded to this default and form shape.

Confidence: confirmed from source.

Possible cover: R-2TX7X requires an empty default to stand until skipped or cleared, but does not accept making clearing
impossible.

Proposed drop: none
