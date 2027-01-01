# Trust route summary omits the terminal-only limit on shared hints

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reader could show the terminal folder-trust reminder in a Claude (Farhelm) session even though the detailed rule
excludes it.

## Details

Review report launch-4/l8 on 8a609aff58a320743a42720e738552d83c95797a

crates/farhelm-helm/src/launches/CONTRACT.md:119-121 says both variants share the switch and dismissal. At :334-335 only
terminal variants show these hints. A client using an undismissed value from the shared route
(checkout_config.rs:254-259) to show the hint for both would satisfy the summary but violate the detail. Add
terminal-only eligibility to the summary. The existing terminal gate in crates/gui/farhelm-gui/src/session_pane.rs:1458
is consistent with the detail.

Suggested bucket: other, spec summary only.

Confidence: confirmed by source comparison.

Possible cover: none

Proposed drop: none
