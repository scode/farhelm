# Update still advises changing a sandbox or container destination after an identity mismatch

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Update can tell users to fix a destination their host has no setting for.

## Details

### Source from `hosts/l7`

Change under review: ceb78c6a09e619c44b5359c1a5ca59537163625a (wording predates #6416, unverified variant
237ac795335024ba9954f02bd114c6d3d9061159)

Location: `crates/farhelm-helm/src/provisioning/service.rs:627-643`

Pre-existing gap in the identity advice revised by #6416. Compare
crates/gui/farhelm-gui/src/hosts/offers.rs:84-88,605-614, crates/farhelm-helm/src/store.rs:1475-1479 and
provisioning/service.rs:2049-54,2112,4168-70. Both environment kinds admit Update, and mismatch reaches the
unconditional SSH advice. Same assumption at 537-545,2163-71,3790. Carry host kind for these reasons as for Duplicate,
and assert the suggested actions on an environment update refusal.

Suggested bucket: other, misleading guidance only

Confidence: confirmed (source only)

Possible cover: R-NEN0F CONTRACT/hosts-connection.md:463-465 specifies row and card and does not accept wrong advice
elsewhere.

Proposed drop: none
