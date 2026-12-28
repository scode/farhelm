# The changed Update rules omit the other-manager warning from their summaries

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Someone implementing the short Update rules can leave out the warning that updating a shared host may disconnect another
Farhelm.

## Details

### Source from `host-connection/f1`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `CONTRACT/hosts-ui.md:93`

CONTRACT/hosts-ui.md:93-94 R-B6TC1 specifies the button and exceptions to immediate update.
CONTRACT/hosts-connection.md:116-119 R-QPEP8 names the exceptions to blocking Update. A red one-click button with the
ordinary version hover on a lower-protocol host known to belong to another helm meets both summaries but violates
hosts-ui.md:494-495 and hosts-connection.md:608-609. The warning is a new obligation, not an exception to offering
Update. Include the warning and protocol condition in R-B6TC1's summary and reference the warning and remembered
ownership in R-QPEP8's summary. Current hover code includes the warning.

Suggested bucket: other, spec routing and maintenance only. Confidence: confirmed by source.

Possible cover: none. Proposed drop: none.
