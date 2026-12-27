# Sign-in summaries omit keeping the draft on failure and holding a successful save while Discard is open

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

Someone following only the spec summaries could discard a typed address after a rejected sign-in or save it while the
user is still deciding whether to discard it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l11` at `CONTRACT/hosts-connection.md:201–203`.

Source and contract only. CONTRACT/hosts-connection.md:201–203 covers question placement and expiry but omits the new
failure behavior at 847–848. This matters also because R-K0SBY at lines 185–186 and 784–792 says without qualification
that cancelling sign-in freezes the host until explicit retry, even across restart. Applying that to a check of an
unsaved address would stop retries to the stored address, contradicting 847–848. Scope that freeze to the host
connection in the summary and detail. Closing the field on a rejected answer preserves the registered address yet
violates the typed-address guarantee. crates/gui/farhelm-gui/src/hosts/INTERNALS.md:60–64 mentions Discard guards but
omits the obligation at 233–236 to defer replay itself. Immediately replaying Ready per provisioning/CONTRACT.md:265–267
and guarding Discard against the resulting busy save would satisfy those summary instructions yet defeat the pending
decision. Compare hosts/settings/new_address.rs:200–242 and the failure and close tests in
hosts/settings/tests/new_address.rs. Add both outcomes to the respective summaries or specifically point to the pending
sign-in cases. Distinguish cancelling the SSH question from abandoning the field.

Suggested bucket: other. Spec defect, current implementation handles these cases.

Confidence: confirmed.

Possible cover: R-17698, R-VJ0D4, R-X5NMP

Proposed drop: none
