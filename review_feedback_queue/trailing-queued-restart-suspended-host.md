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

## Further evidence through 6551db14

A session that becomes unavailable while waiting behind another session can lose its retry mark and get an unnecessary
request.

Review lifecycle-4/l3 at 9ceb3eb5fba37093edd970c5ba3ca3e5ece23601 adds mark retention but inherits an incomplete
dispatch check.

Synthesis resolves ordering for a queued Restart. Under crates/gui/farhelm-gui/src/session_list, bulk.rs:1954-1956 and
:621-625 exclude a frozen environment at press and confirmation. environment.rs:208-214 treats suspended/stopped as
frozen, but :423-430 and ../hosts/offers.rs:417-435 only hold a changing or deleting host or a pending read. With an
unchanged ended row, menu.rs:988-994 and bulk.rs:696-715,1761-1799 miss suspension alone.
crates/farhelm-proto/src/lib.rs:1685-1687 checks only status and missing terminal. bulk.rs:755-761 dispatches,
restart.rs:797-826 sends, and bulk.rs:1894-1903 prunes even on refusal. R-QJK5S excludes suspended environments and
R-Q4DVY keeps changed rows marked. Check start_refusal at dispatch while preserving busy and deletion distinctions.

Suggested bucket: other, unnecessary request and lost mark. Confidence: confirmed by source, no timing observed. An
external suspension can already be known to the helm when the first Restart reaches it, but not yet shown on the
desktop. manager.rs:5815-5835 publishes it and hosts.rs:187-191 projects it.
crates/farhelm-helm/src/ui_channel.rs:242-257,925-950,1232-1249 refreshes Sessions then Hosts BEFORE the first reply
even on refusal. A host-only update is unnecessary. The client preserves the order on one items channel
(crates/farhelm-helm-client/src/channel.rs:527-542,688-715). aggregate.rs:8-11,289 and sessions.rs:697-706 retain cached
rows with a stale flag. For a previously ended resumable row, GUI session_list/stop.rs:124-126, restart.rs:61-65,451-453
and bulk.rs:429-435,835-842 keep the same ended state, offer and guard regardless of stale. Check the two ended
resumable rows with suspension published before the first reply. No manual or automatic suspension by the busy UI is
required.

Possible coverage: R-Q4DVY treats busy and in-flight environment deletion as refusal, not settled suspension.
