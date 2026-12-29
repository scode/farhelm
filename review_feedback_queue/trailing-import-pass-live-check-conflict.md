# Import can pass its live check before a conflict freezes and begin replacement afterwards

Reviewed commit: 17c8a91027b21f8d7fe2ac8ef56bb39e814ba2ed

## TLDR

Unverified after investigation. If a host reports an identity conflict while an import is already in progress, the
configuration can still be replaced. The rules leave unclear which operation wins.

## Details

Review hosts-8/l2 at 17c8a91027b21f8d7fe2ac8ef56bb39e814ba2ed (contract extension, overlap predates it).

Static review at tip. crates/farhelm-helm/src/config_routes.rs:357,381–418 samples the local blocker, then awaits
provisioning/service.rs:3415–3429 before store/config_bundle.rs:842–896 starts its transaction with that list.
manager.rs:5646–5658,5736–5766,7981–8042 can publish a result already checked against the registry independently of
those locks. store/config_bundle.rs:3304–3305 sees an unchanged recorded identity. config_routes_tests.rs:523,628 begin
after publication. CONTRACT/durability-and-upgrades.md:498–516 R-CC2S1 and store/CONTRACT.md:363–375 R-YQD2C say once
found or frozen. Neither specifies a cutoff during an overlapping request. R-TV26A (helm CONTRACT.md:395–406) covers
responses, R-818J3 (settings-and-preferences.md:721–736) the GUI snapshot and R-DRTZS (helm INTERNALS.md:157–191) lock
order and other work admission. None specifies this boundary. Clarify if the live sample admits import. If transaction
admission must see the freeze, synchronize publication and the final blocker check there. This narrows the earlier
claim. Already frozen conflicts remain blocked across failed retries.

Suggested bucket: other. Only overlap with an authorized replacement established. Confidence: likely ordering by source,
unverified requirement for transaction-time refusal. A defined admission point would settle this.

Possible coverage: R-CC2S1 explicitly allows an outage after restart because memory is lost, a separate case.

Possible overlap with CONTRACT/durability-and-upgrades.md — R-CC2S1: Moving a configuration between machines. The
restart exception differs. The rule leaves open whether the live sample or transaction start decides admission during an
overlapping freeze.

### Related report from launch-2/l6

A conflict reported during import may arrive too late to stop replacement.

Review launch-2/l6 at 17c8a91027b21f8d7fe2ac8ef56bb39e814ba2ed (extended contract, existing overlap)

In crates/farhelm-helm/src, config_routes.rs:381-418,607-618 includes already frozen blockers. manager.rs:3315-3323
takes a cache mutex without setting the actor hold. A settled outcome at :5646-5658,5736-5766 may publish via :7981-8042
after the sample. store/config_bundle.rs:878-896 reuses the list. R-CC2S1 and R-YQD2C say once found or frozen. R-DRTZS
specifies lock order but does not say if the sample or transaction governs concurrent publication. Specify the admission
point and serialize publication with admission if refusal at transaction start is required.

Suggested bucket: other, only overlap during authorized replacement established. Confidence: likely ordering from
source, unverified transaction-time requirement.

Possible coverage: hosts-8 l2, same ambiguity.

Possible overlap with CONTRACT/durability-and-upgrades.md — R-CC2S1: Moving a configuration between machines. The
existing freeze rule leaves the admission point during a concurrent import unspecified. Restart memory loss is separate.
