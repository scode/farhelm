# Queued Restart/Replace still sends a request after the environment has become suspended or stopped

Reviewed commit: 4270f75cf0b99193a0d559a0186ac66bf901386e

## TLDR

A later marked session can get a doomed request even after Farhelm knows its host is suspended. It loses the explanation
to resume the host first.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/l2` at `crates/gui/farhelm-gui/src/session_list/bulk.rs:1435`.

Under crates/gui/farhelm-gui/src, session_list/bulk.rs:464-490,1284-1306 drop a frozen session before confirmation. If
the environment moves directly to Suspended or Stopped after confirmation while a sibling's reply is pending, :1435-1464
only checks menu::refused (menu.rs:834-840, environment.rs:389-396 covers changing and deleting), changed_since_press
(:547-565, only run and action), and registry writes (menu.rs:884-886). None uses start_refusal (:807-811,
environment.rs:205-222). Compare a_suspended_environment_takes_its_session_out_of_the_question with suspension after
confirmation before the first reply. Recheck start_refusal at dispatch, including via frozen host id for hidden targets.
Earlier code also lacked this check, the new confirmed queue inherits it. The pre-open stale target is separately
checked at confirmation. Additional confirmation of the lifecycle distinction: hosts/offers.rs:417-434 recognizes
EnvironmentChanging and observed suspension under OwnedElsewhere only, excluding settled Suspended and Stopped.

Suggested bucket: other, unnecessary request and wrong refusal path, no demonstrated loss.

Confidence: confirmed by source for unchanged row and settled suspended state at dispatch, no runtime observation.

Possible cover: R-QJK5S requires exclusion, R-7VQSH addresses filtering only. Synthesis qualification:
CONTRACT/helm-connection.md R-NX2GG: “a question left open on a sandbox that has since been suspended may still be
answered and get the helm's refusal”. This limits the claim to queue dispatch after the answer, where no stale control
is being pressed. R-QJK5S explicitly promises exclusion with a line and R-T6SEX specifies the in-flight case. No claim
of a wrong target. Further authority: CONTRACT/destructive-consent.md:355-358 R-G7ACS explicitly requires “Recheck hosts
at reword and dispatch.” A settled host phase after the answer is therefore material even though pressing a stale
control is allowed.

Proposed drop: none
