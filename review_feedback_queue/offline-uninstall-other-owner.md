# Offline Uninstall can proceed while the host entry still names another Farhelm as manager

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After a restart, Farhelm can offer and finish removing a host’s software even though it remembers another Farhelm
manages it and the user never took over.

## Details

### Source from `host-connection/l4`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `crates/farhelm-helm/src/provisioning/service.rs:2775`

This commit added durable owner evidence and narrowed the exceptions in CONTRACT/hosts-connection.md:116-119,611-617 to
Setup and Update. The prior offline Uninstall path does not use that evidence. A listed SSH host previously refused by
its owner can still have that owner after the service file is gone and the supervisor stops. On restarting the non-owner
helm its row remembers Other but the connection is now Connecting or Unreachable.
crates/gui/farhelm-gui/src/hosts/offers.rs:573,627 checks only the current refusal. Under crates/farhelm-helm/src,
provisioning/service.rs:2471-2495,2735-2781 accepts absence, :2884-2911 checks unit state, :3005-3029 supplies unchecked
sessions and :3897-3924 repeats the same plan. No check for an earlier removal attempt by this helm.
provisioning.rs:10377-10449 demonstrates the path with no previous failed run and no owner set. Compare the same path
with a persisted Other at planning or confirmation. Refuse when the disconnected host has a remembered other manager, or
explicitly settle this exception alongside R-C8FF5. Preserve the recovery case for this helm's own installation.

Further check: provisioning/plan.rs:961-989 accepts the ordinary private lib layout. R-7AFVB and R-P5MAK at
provisioning/CONTRACT.md:1029-1046 do not grant an owner exception. spec-lore/HISTORY.md:325-331 confirms the explicit
warning. Revised priority after checking those limits. The service is already offline and the user confirms removal. The
established defect is the missing contract refusal, not a demonstrated additional outage or unannounced loss.

Suggested bucket: other, narrow offline ownership mismatch. Confirmation explicitly warns of session termination. No
established loss beyond the named actions.

Confidence: confirmed by source, limited to an absent supervisor with missing unit file and inactive service.

Possible cover: CONTRACT/hosts-provisioning.md:562-571 R-C8FF5 permits offline retry with a warning because otherwise
removal may be impossible. It does not address ownership or grant another helm the retry. R-QPEP8 does not extend its
silent-host exception to Uninstall.

Proposed drop: none.
