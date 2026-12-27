# A failed build-status refresh can leave the launcher saying Ready without warning that the recipe changed

Reviewed commit: 03db2e1dffc47e280bd84b372b99d63ab0fd5181

## TLDR

After saving a package edit, the launcher can show the old Ready line with no indication that this launch still uses the
previous software. Reverting an edit can likewise leave unnecessary Rebuild advice.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l20` at `crates/gui/farhelm-gui/src/launcher/view/placement.rs:273-306`.

Trace an available recipe catalog after Save and an unsuccessful recipe-places read.
crates/farhelm-helm/src/ui_channel.rs:327-337 reads them separately. hosts.rs:6656-6706 can fail the places read on
provider enumeration or a store read. ui_channel.rs:681-693,497-503 marks only that collection unavailable and retains
entries. crates/farhelm-helm-client/src/collections.rs:366-368 returns those entries by key regardless of availability.
Under crates/gui/farhelm-gui/src/launcher/, request.rs:138-152 checks the catalog but view/placement.rs:273-306 uses the
retained change flag without checking places availability. R-1Q83D requires the warning for an available idle host. Show
the read failure and qualify any retained note until a successful refresh, as Settings handles unavailable data in
settings/recipes/places.rs:82-90,226-229. Check with a current catalog and unavailable places retaining an unchanged
ready row.

Suggested bucket: other, misleading preparation advice until a successful read.

Confidence: confirmed by source conditional on an independent read failure. No execution.

Possible cover: R-1Q83D, R-2D97P. No exception for a stale place collection found.

Proposed drop: none
