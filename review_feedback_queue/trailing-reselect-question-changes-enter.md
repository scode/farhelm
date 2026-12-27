# Reselecting the current question during Edit changes Enter from Review to Next

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Clicking the already selected question while correcting an answer makes Enter walk through later questions again.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-5/l15` at `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1320`.

Corrected the Go::Step line citation after checking numbered source. In
crates/gui/farhelm-gui/src/direct_agent/question.rs:545-548 Edit marks a nonfinal step to return to review.
view/question_dock.rs:1305-1321 leaves even the pressed tab active (src/components/button.rs:1157-1160 under the same
GUI crate). Its Go::Step calls go_to at view/question_dock.rs:990 and question.rs:538-542 clears editing unconditionally
even though the step never changed. Trace Edit on the first of three valid fields, activate its selected tab and
continue. The primary action changes to Next (:1790-1811), and question.rs:480-492 advances instead of returning as
promised by direct_agent/INTERNALS.md:1287 R-2TX7X. Preserve editing on same-step tab activation. Verify Enter still
returns to review, and selecting another step still navigates normally.

Suggested bucket: other, extra navigation with Review now available and answers intact.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
