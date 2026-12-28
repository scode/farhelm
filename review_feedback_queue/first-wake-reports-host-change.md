# A first successful connection during wake can be reported as a switch to a different machine

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If setup recorded where Farhelm is installed but the sandbox suspended before its first successful handshake, launching
can resume the same machine and then wrongly tell the user it changed.

## Details

### Source from `host-status/l8`

Change under review: f28fc5fa52c639d65f0e937f8268fcc930788157 (pre-existing refusal retained alongside #6424’s wake
guidance)

Location: `crates/gui/farhelm-gui/src/launcher/launch/wake.rs:318-321`

Confirmed the missing premise. crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1823-1861 records prepared paths
before attaching. tensorlake/hosts_tests.rs:1436-1454 confirms that admission leaves identity absent. A helm
interruption before attachment and subsequent provider suspension leaves a configured host (hosts.rs:325,347,362). In
crates/gui/farhelm-gui/src/launcher, request.rs:527-546 allows a fresh folder launch, view.rs:3687-3714 and
launch/wake.rs:123 capture None. On first successful hello manager.rs:6730-6743 records the identity. draft.rs:497-509
now differs and launch/wake.rs:318-321 reports a different machine before classifying its state. Trace the first
identity push with an unchanged host after an ordinary New press. Keep the conservative refusal but distinguish newly
learned identity from known replacement, and ask for re-selection without asserting a switch.

Suggested bucket: other, misleading diagnostic on a narrow first-contact path. Confidence: confirmed by source only.

Possible cover: CONTRACT/launcher-flow.md:408-413 R-DVF7R says absent identities carry no continuity evidence in either
direction. It does not establish replacement. Related hosts/l4 concerns settings, not launch.

Proposed drop: none
