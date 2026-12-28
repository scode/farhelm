# Recipe Delete can offer a list of snapshots too large for its own consent request

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A recipe with many inaccessible old snapshots can ask the user to forget them and then reject the answer every time,
even with the API key cleared.

## Details

### Source from `key-storage/l8`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/lib.rs:945-950`

Under crates/farhelm-helm/src/, tensorlake/build.rs:910-914,949-963,1616-1645 retains old snapshots on refusal while
allowing further rebuilds. With no key, lines 1719-1758 and tensorlake/records.rs:263-274 list every snapshot and
require all to be covered. UI channel limits at ui_channel.rs:96-101 admit a 100 KiB list both ways.
crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:299-307,363-371 sends all entries back. Each snapshot
repeats kind, recipe and ID (crates/farhelm-proto/src/tensorlake.rs:111-123,177-179). Even 1,000 entries averaging 80
bytes exceed the 64 KiB recipe edit limit also applied to DELETE by lib.rs:945-950 and environment/recipes.rs:570. The
Bytes extractor at environment/recipes.rs:1361 rejects the answer before cleanup. Compare
CONTRACT/environments-recipes.md:740-746. Separate DELETE's limit from PUT, align with the command budget and handle
larger lists with a bounded consent representation tied to the entries shown.

Suggested bucket: other, requires unusually large retained state. Confidence: confirmed source mismatch conditional on
the accumulated size, no runtime observations.

Possible cover: none

Proposed drop: none
