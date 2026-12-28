# The Update all rule’s new ownership exception lacks a batch test that can detect dropping the host

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Update all could start skipping older hosts known to belong to another Farhelm while every test cited for that exception
passes.

## Details

### Source from `host-connection/l3`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `CONTRACT/hosts-provisioning.md:327`

Synthesis confirmed R-67TBP at CONTRACT/hosts-provisioning.md:329-341 adds the exception and cites
crates/farhelm-helm/src/provisioning.rs:5141-5207. That test goes straight to plan_update and start_update via
:4957-4992. The actual batch tests at crates/gui/farhelm-gui/src/hosts/update/tests.rs:587,617 never set another
manager. The only such GUI cases check hover at :564 and classification with an already supplied urgency in
session_list/attention/tests.rs:445-449. Filtering out VersionSkew with other_manager in hosts/offers.rs:605 or in batch
selection would escape all of them. Add the managed skew fixture to a batch click and assert its request alongside an
omitted same-protocol ownership refusal.

Suggested bucket: other, contract coverage only. Confidence: confirmed by source.

Possible cover: none. Proposed drop: none.
