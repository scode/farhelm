# Checkout-only rule changes miss the launch templates docs page in routing

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A checkout numbering change can miss the page that explains how templates choose a folder.

## Details

### Source from `templates/l7`

Change under review: 10497694c7d7eda9fea35f578902477d552a620f edited R-M7QSN. The routing omission itself predates the
range.

Location: `website/CONTRACT.md:129`

CONTRACT/checkouts.md:124,642-651 governs the first free number and a changed base.
website/src/content/docs/docs/using/launch-templates.mdx:72-74,101-102 describes numbering. website/CONTRACT.md:128-129
lacks checkouts at both base and head. Compare that parts list with R-M7QSN and add checkouts for direct routing. This
is a manifest check under .agents/spec-compliance-review.md “Manifest honesty”, independent of stale docs prose.

Suggested bucket: other, maintenance routing only. Confidence: confirmed from source.

Possible cover: CONTRACT/templates.md:181-185 duplicates numbering and templates is mapped. A checkouts-only edit can
still miss this mapping.

Proposed drop: none
