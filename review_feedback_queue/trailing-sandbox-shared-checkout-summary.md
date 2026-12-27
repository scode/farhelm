# Sandbox Delete rule summary omits the shared-checkout exception and would warn of deletion when files stay

Reviewed commit: 3be6d6e1a44f8cce0b60fcd652eb12ceded623f2

## TLDR

A reader implementing the short rule would tell users that deleting one of two sessions sharing a checkout permanently
deletes that checkout.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/f1` at `CONTRACT/environments-sandbox-sessions.md:136`.

R-CGF1W at CONTRACT/environments-sandbox-sessions.md:136-137 states permanent deletion without the exception required at
:680-685. Compare crates/gui/farhelm-gui/src/environment_ui.rs:1328-1332, which correctly keeps the exception. Include
“unless another session uses it” in the summary. Source only.

Suggested bucket: other, contract discrepancy only.

Confidence: confirmed.

Possible cover: R-765KA covers general statements about ordinary operation, but this is the specific requirement on the
warning itself.

Proposed drop: none.
