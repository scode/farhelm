# Protocol mismatch sends users to reboot even when the same Linux service starts again

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A Linux computer set up by another Farhelm can refuse to open again after the advised reboot, even though rebooting ends
local session programs.

## Details

### Source from `desktop/l1`

Change under review: b6c41449827bbebfcef5c5439b407328545bb07d

Location: `crates/farhelm-desktop/src/lib.rs:1791`

In crates/farhelm-desktop/src/lib.rs:959-962,975-981 an answering supervisor without an app record is reused.
VersionSkew still refuses before the new OwnedElsewhere case (1881-1893). Lines 1788-1792 offer only stop a manual
supervisor or reboot. The third case is explicitly identified at 1725-1727. Trace the user service enabled at
crates/farhelm-helm/src/provisioning/backend.rs:3592 and CONTRACT/durability-and-upgrades.md:240-244 R-WYK2G. It starts
again at boot/login on the old protocol. Add conditional advice to update the provisioning installation or align builds
before considering reboot, and amend R-93MYF and the assertion at lib.rs:2804. R-7H7DZ requires actionable advice.

Suggested bucket: high, repeated startup lockout with disruptive recovery, reboot's consequences are expressly warned.
Confidence: confirmed by source.

Possible cover: R-93MYF covers lost records, R-HNJRC covers hand setups, neither accepts this for provisioned services.

Proposed drop: none
