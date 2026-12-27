# Update may suggest an unavailable Adopt action

Reviewed commit: ceb78c6a09e619c44b5359c1a5ca59537163625a

## TLDR

If Update detects a different machine and the follow-up connection cannot confirm it, the message can still suggest
Adopt when the menu lacks that action.

## Details

Later fix initiates connection refresh after probe mismatch, not a guarantee of Adopt. The unqualified instruction
remains even when the connection cannot confirm. Mismatch-advice-omits-retry starts with an already frozen mismatch. See
`crates/farhelm-helm/src/provisioning/service.rs` (update_identity_refusal),
`crates/farhelm-helm/src/provisioning/service.rs` (changed_identity_refusal).

### Evidence at the reviewed revision

Later fix initiates connection refresh after probe mismatch, not a guarantee of Adopt. The unqualified instruction
remains even when the connection cannot confirm. Mismatch-advice-omits-retry starts with an already frozen mismatch. See
`crates/farhelm-helm/src/provisioning/service.rs` (update_identity_refusal),
`crates/farhelm-helm/src/provisioning/service.rs` (changed_identity_refusal).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l13` at `crates/farhelm-helm/src/provisioning/service.rs:576–582,2097–2103,3589–3595`.

Source only. The independent probe at service.rs:2060–2064 can see the new identity while the existing sessions
connection is still on the old machine. Both probe mismatch returns use the frozen-state wording without changing the
connection state. GUI hosts/offers.rs:364–380 offers Adopt exclusively for IdentityMismatch. The confirmation can even
be comparing an identity seen only in planning (service.rs:2104), with none recorded yet. Explain Retry to refresh the
connection first and offer Adopt conditionally. Compare provisioning.rs:14484–14529, which pins that advice without
requiring a mismatched connection, against the actual menu.

Suggested bucket: other, misleading remedy, update remains refused.

Confidence: confirmed by source.

Possible cover: R-NEN0F covers an observed connection mismatch, not menu availability on probe-only detection.

Proposed drop: none.
