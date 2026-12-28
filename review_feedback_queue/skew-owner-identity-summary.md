# The product rule promises an owner report on skew even when the helm expects another installation

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The connection spec promises to identify another Farhelm in a case where Hosts deliberately gets no owner information.

## Details

### Source from `host-connection/f2`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `CONTRACT/hosts-connection.md:112`

R-FS03P at CONTRACT/hosts-connection.md:112-113 says the supervisor reports ownership on skew. Its detail at :586-587
mentions readability and old versions only. A readable current helm with a different expected identity is a concrete
counterexample. crates/farhelm-supervisor/src/service/CONTRACT.md:200-202 R-TNCXY explicitly omits the report, and
connection.rs:2596-2600 tests that case. Qualify the summary and detail together with the exceptions in R-TNCXY,
including an unreadable record, so consumers cannot rely on a report.

Suggested bucket: other, inconsistent product contract. Confidence: confirmed by source.

Possible cover: R-TNCXY describes the intended exceptions but R-FS03P does not refer to them. Proposed drop: none.
