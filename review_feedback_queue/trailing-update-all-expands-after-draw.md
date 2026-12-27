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
