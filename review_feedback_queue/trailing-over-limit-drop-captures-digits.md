# An over-limit file drop leaves an automatic question open and capturing digits

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Dropping too many files onto an automatically opened question leaves the form taking prompt keys after the refusal.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l16` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:5894`.

CONTRACT/direct-agents.md:535-539 requires a drop before taking up a form to put it away.
crates/gui/farhelm-gui/src/direct_agent/view.rs:6036-6041,5874-5907 routes a drop above the 32-file limit to
refuse_attachment (:5658-5661) before any upload or chip. The editor activity timestamp only controls initial opening
(view/question_dock.rs:499-524). The already decided dock stays up because editor_busy (:562-575) ignores this refusal
and has_draft (view.rs:4511-4517) remains false. After the guard, digits still pick via dock_offers_keys
(:771-776,900-918). Compare tests/questions.rs:598-628 with a drop above the limit. Shrink an automatically opened,
unengaged form on receiving the drop before testing admission, keeping the refusal visible.

Suggested bucket: other, uncommon failed drop with recoverable focus confusion.

Confidence: confirmed by source.

Possible cover: the attachment limit explains rejection but does not exempt a drop from putting the form away.

Proposed drop: none
