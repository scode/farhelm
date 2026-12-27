# An invalid optional answer silently removes Review now despite all required answers being valid

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

After answering every required question, a user can lose Review now without seeing why or which optional answer needs
correction.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l20` at `crates/gui/farhelm-gui/src/direct_agent/question.rs:464`.

CONTRACT/direct-agents.md:545-547 promises Review now once all required fields are answered. In
crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:700-750's batch, enter nonnumeric text in optional rounds
then use the tabs to return to the valid first step. view/question_dock.rs:1285-1321,990 and question.rs:538-542 allow
that navigation without validation. question.rs:463-466 checks every field, so view/question_dock.rs:1790-1799 hides
Review now, while :290-297 shows only problems on screen. Gate that shortcut on valid required fields and let
question.rs:507-518 redirect the user to the invalid optional step per INTERNALS.md:1285-1287. Review must still not
open with invalid input.

Suggested bucket: other, recoverable extra navigation and unclear validation.

Confidence: confirmed by source.

Possible cover: R-2TX7X requires validation before opening review, not before offering navigation.

Proposed drop: none
