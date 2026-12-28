# The export fixture seeds a manager value that the scrub checks never look for

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Tests can miss an export carrying this installation’s host management history into a settings bundle.

## Details

### Source from `host-connection/f5`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `crates/farhelm-helm/src/store/config_bundle.rs:3806`

crates/farhelm-helm/src/store/config_bundle.rs:3729,3802-3806 adds the value this-farhelm without the SENTINEL marker
that :4557,4604 look for. The export check at :4358-4374 reads kind, identity and UUID only. The older import test
:5913,5959-5972 removes the column and checks the destination, whose insert independently omits managed_by at
:3292-3299. Thus changing the export policy at :410 to preserve this column could pass those checks. Query managed_by on
the exported SSH row and assert NULL for both export options, with a non-null source. Current scrub implementation
clears it.

Suggested bucket: other, test coverage. Confidence: confirmed by source.

Possible cover: R-YDKKK and R-F3K7T require omission. Proposed drop: none.
