# Hosts panel Update all can include hosts that were unavailable on the displayed frame

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

Update all can start a new update on a host the user still sees as busy, including one just finishing a failed
uninstall.

## Details

The reviewer traced this behavior to an earlier change, 7baa1be29b5ef48fcfbd863c68c71adf92723ca2. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 7baa1be29b5ef48fcfbd863c68c71adf92723ca2. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l9` at `crates/gui/farhelm-gui/src/hosts.rs:645–658`.

Commit `7baa1be29b5ef48fcfbd863c68c71adf92723ca2` (pre-existing caller).

Source only. hosts.rs:594–596 computes availability but retains only any_updatable for the button. Lines 645–658 rebuild
the entire list from live state. hosts/update.rs:158–174,179–189 checks live availability and 208–218,262 confirms
automatically. If one host enabled the button while another was uninstalling and its failure reaches the store before
the press is handled, that second host becomes a manual update target (hosts/offers.rs:589–617), bypassing automatic
exclusion. Capture the available IDs from the shown frame, filtering out subsequent unavailability only, like
session_list/attention.rs:748–750. Check the target set across the failed-run transition. Synthesis clarification:
R-67TBP and R-X1ZRS define the scope as all available remote hosts, even outside the attention list. Neither directs the
handler to expand that set from an unseen store update. R-2TZ5M explicitly governs the snapshot for any request going
ahead. The early-input allowance concerns when the press may go through, with no express acceptance of substituting
additional targets. Retain per the charter.

Suggested bucket: high, can undo partial removal without the user seeing that host eligible.

Confidence: confirmed live selection by source, timing dependent.

Possible cover: R-67TBP and R-X1ZRS say at click. R-G9KB0 and R-DT3YT require drawn targets. Additional contract check:
R-XRNS6 and R-5NHH8 allow input before a background redraw. R-2TZ5M explicitly limits the use of live state here: “A
question or request that goes ahead uses the snapshot that admitted the press.” Live refusal can narrow that snapshot.
Rebuilding a broader request is the concern. R-NX2GG does not apply because the helm accepts and an install is not
trivially undone.

Proposed drop: none.

## Review through 4ef2ac63

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

A host newly listed or newly eligible before the next frame can be updated without being among the available hosts the
user saw.

The two reviewers agree on the change in targets. An unintended update can prevent the managing Farhelm from
reconnecting, which puts this in high even though the timing window is short.

### Source from `host-check/l5`

Change under review: 7baa1be29b5ef48fcfbd863c68c71adf92723ca2 (corrected attribution per blame, reviewed
f6b4f79409a7e1eea4388d34ad9bdb51fee6a38b)

Location: `crates/gui/farhelm-gui/src/hosts.rs:650`

Pre-existing caller, introduced by 7baa1be29b (blame hosts.rs:646-660), retained by the reviewed batch rewrite. In
crates/gui/farhelm-gui/src/hosts.rs:554-595,646-660 rendering keeps only an availability boolean. The press enumerates
the current store. hosts/update.rs:230-244,256-267 selects by live availability and :345-383 confirms without another
prompt. A setup finishing between presentation and input can expand the set. Capture eligible IDs in the presented frame
as session_list/attention.rs:725-750 does and use live checks only to narrow them (prompt/CONTRACT.md R-DT3YT, R-2TZ5M).

Suggested bucket: other, rare unexpected host update

Confidence: confirmed source selection, no runtime observation

possible_cover: R-X1ZRS and R-67TBP say available at the click but do not explicitly accept adding targets beyond the
frame.

proposed_drop: none

### Related evidence from `host-connection/l5`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c (panel handler introduced by
7baa1be29b5ef48fcfbd863c68c71adf92723ca2, already implementing the changed R-67TBP exception)

Location: `crates/gui/farhelm-gui/src/hosts.rs:650`

In crates/gui/farhelm-gui/src/hosts.rs:597,638-661 the frame decides only whether the button is enabled. The callback
enumerates current_store when it runs. With one available host shown, a push adding a lower-protocol host managed
elsewhere before redraw adds an unseen ID to the command. hosts/update.rs:218-250 accepts current availability and
:295-300 confirms the plan automatically. R-QPEP8 permits that manual update. Unlike the attention callback at
session_list/attention.rs:734-750, this reads targets from outside the render. Capture the available IDs with the
control, then recheck them only to exclude targets. Check with a registry change before dispatch without drawing a new
frame. This corrects the earlier c4 conclusion for the panel caller only. Further source check confirms the delivery
premise. vendor/gpui/src/window.rs:7169-7203 dispatches mouse input to rendered_frame listeners, unlike the forced key
redraw at :7250. session.rs:212-216 returns the current store, not the collection used at hosts.rs:555-597. A release
can reach the displayed handler after a push. The specific GUI issue is adding targets in that handler rather than
delivering input early. CONTRACT/helm-connection.md:92-96 R-XRNS6 permits acting before a background update is drawn. It
does not require reselecting targets, and prompt/CONTRACT.md:185-189 R-DT3YT requires carrying the drawn row. Reported
per the review brief's live-target instruction. This is pre-existing, not a regression introduced by #6412.

Suggested bucket: high, an unwanted update can prevent another Farhelm reconnecting. Confidence: confirmed by source for
the target selection.

possible_cover: CONTRACT/hosts-ui.md:433-437 R-X1ZRS and CONTRACT/hosts-provisioning.md:71 R-67TBP specify availability
at click. Reconcile that language with R-DT3YT. R-5NHH8 concerns early delivery, whereas even a handler from the
displayed frame independently re-reads targets.

proposed_drop: none.
