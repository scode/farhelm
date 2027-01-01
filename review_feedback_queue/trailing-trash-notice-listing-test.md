# Notice exclusion cases can pass with no usable Trash listing

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test could claim the bell correctly withholds a path even if it never received any paths to choose from.

## Details

Review report trash-1/f4 on 04cf5d8dd04aa2e077d0c872eba17c6b3eecf9e8

crates/gui/farhelm-gui/src/rail_notices/tests.rs:103-130 answers whatever reads were issued without requiring a host 2
read. At :1398-1414 each case only checks that a notice exists and path and copy controls are absent. Missing or failed
reads hide both through rail_notices.rs:696-708, so absence does not distinguish filtering. Establish that host 2's
current listing contains c1 in each fixture before evaluating exclusion, or include an eligible control in the same
panel.

Suggested bucket: other, negative test premise. Confidence: confirmed by source.

Possible cover: separate positive test at :1287 uses its own fixture.

Proposed drop: none
