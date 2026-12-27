# Duplicate host advice can still name a former owner

Reviewed commit: ceb78c6a09e619c44b5359c1a5ca59537163625a

## TLDR

After another host adopts a different identity, Update can still suggest removing that host to resolve a duplicate.

## Details

Later fix for the reserved local host, but twin_row still selects by row number without checking the old identity after
adoption. Duplicate-advice-omits-removing-this-entry is about an actual holder, not this former holder. See
`crates/farhelm-helm/src/provisioning/service.rs` (shared_identity), `crates/farhelm-helm/src/provisioning/service.rs`
(twin_row).

### Evidence at the reviewed revision

Later fix for the reserved local host, but twin_row still selects by row number without checking the old identity after
adoption. Duplicate-advice-omits-removing-this-entry is about an actual holder, not this former holder. See
`crates/farhelm-helm/src/provisioning/service.rs` (shared_identity), `crates/farhelm-helm/src/provisioning/service.rs`
(twin_row).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l2` at `crates/farhelm-helm/src/provisioning/service.rs:3880–3894`.

Source inspection. manager.rs:5306–5334 freezes a duplicate until nudged. The original holder can adopt another identity
(manager.rs:3590–3606) while the duplicate stays frozen. service.rs:3938–3943,3880–3894 looks up the current name only
by row number. Lines 559–569 claim it still holds that ID and recommend removal. The same advice is impossible for the
reserved local row (R-FMHRZ). GUI hosts/offers.rs:267–289,589–617 permits Update on duplicates. Check the current holder
by reported identity, offer Retry when free, and tailor the remedy to removable rows. Extend the removed-twin test to
adoption and the local case. R-JWFRY wants the entry that holds the machine named.

Suggested bucket: other, misleading recovery advice. Removal requires separate user action, no established automatic
loss.

Confidence: confirmed by source.

Possible cover: R-JWFRY gives generic removal advice for a holder, no exception for a former holder or immutable local
row.

Proposed drop: none.
