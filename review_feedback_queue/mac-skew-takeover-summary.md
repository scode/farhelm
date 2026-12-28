# The Mac startup promise omits the incompatible-protocol exception to opening and Take over

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The spec promises a Mac user can open the app and take over even when the supervisor speaks another protocol and startup
refuses.

## Details

### Source from `desktop/f5`

Change under review: c7d70c732e72bda97da96cecf4284a4fa6d54319

Location: `CONTRACT/hosts-supported-setup.md:25-26`

R-X4HJ6 summary and detail at CONTRACT/hosts-supported-setup.md:25-26,127-130 conflict with
CONTRACT/hosts-connection.md:605-609 R-QPEP8. A Mac provisioned before app installation can still have another helm's
incompatible supervisor. Discovery counts skew as answering (crates/farhelm-helm/src/provisioning/backend.rs:201-206),
crates/farhelm-desktop/src/lib.rs:1767-1793,1881-1893 refuses before opening even with other_manager present. The test
at 2658-2670 uses no reported manager for skew and 2721-2745 tests only compatible ownership. Qualify both passages for
compatible ownership refusals and preserve startup identity and protocol checks.

Suggested bucket: other, contradictory product promise. Confidence: confirmed by source.

Possible cover: desktop/l1 concerns actual Linux recovery wording. host-connection/f2 concerns when owner information is
supplied, independent of this unconditional opening promise.

Proposed drop: none.
