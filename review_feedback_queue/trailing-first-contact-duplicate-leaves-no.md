# A first-contact duplicate leaves no import hold if Retry records identity then fails before Connected

Reviewed commit: 17c8a91027b21f8d7fe2ac8ef56bb39e814ba2ed

## TLDR

If the local host was first seen under an SSH entry, removing that entry and unsuccessfully retrying the local
connection can let an import through before the host reconnects.

## Details

Review hosts-8/l6 at 17c8a91027b21f8d7fe2ac8ef56bb39e814ba2ed

In crates/farhelm-helm/src/store.rs:10948–10976 a collision with no local identity returns no recorded value.
manager.rs:7123–7136 and :8034–8041 publish Duplicate but retain nothing when recorded is None. After removal of the SSH
twin the next local hello records the identity at :7096–7110 before browser configuration at :6331–6359 can fail or lose
the connection. The database blocker then disappears (store/config_bundle.rs:3304–3305), and manager.rs:2908–2915 has no
conflict. Compare config_routes_tests.rs:628–685 (already identified local row) with manager.rs:16730–16834 (failed
setup after first contact). Track duplicate evidence even before identity exists through actor replacement and clear on
Connected or adoption. R-YQD2C store/CONTRACT.md:363–370 and R-CC2S1 CONTRACT/durability-and-upgrades.md:506–511
explicitly include failed Retry.

Suggested bucket: other. The newly recorded identity is usable for matching, so the established issue is premature
availability, not evidence of incorrect matching. Confidence: likely by source. Depends on Connected being required
after a duplicate even when the subsequent hello was the first recorded identity.

Possible coverage: R-JPS6M first contact, separate from reconnect after a freeze.

Discovery validation: manager/INTERNALS.md:132–155 R-JPS6M and R-PHTF0 allow SSH to record first while Local starts
unidentified. manager.rs:5736–5766 publishes this duplicate with None. config_routes.rs:604–617 delegates exclusively to
that missing evidence once the database has an identity. crates/farhelm-proto/CONTRACT.md:865–880 R-B9GGV and R-M1XH1
distinguish identity acceptance from connection and specifically treat a failed acknowledgement as connection failure.
This is a settled failed Retry, independent of import ordering. If a newly recorded identity is intended to suffice
despite this failure, narrow the failed-Retry promise explicitly.
