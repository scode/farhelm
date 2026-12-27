# Sandbox deletion help still promises snapshot removal even when all snapshots will stay

Reviewed commit: 76422b73b66ba35abe30742e1a1a8f5c0e2d27c6

## TLDR

The Delete button’s help and the progress message can contradict the dialog about whether snapshots will be deleted.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/f4` at `crates/gui/farhelm-gui/src/environment_ui.rs:709`.

Compare crates/gui/farhelm-gui/src/environment_ui.rs:709,822 and settings/tensorlake_sandboxes.rs:500,504 with
environment_ui.rs:724 and settings/tensorlake_sandboxes.rs:352. When the only snapshot is a recipe base,
crates/farhelm-helm/src/tensorlake/hosts.rs:801-815 excludes it and billing continues (R-ZSN74). State the exception or
omit the blanket snapshot claim. hosts/environment_tests.rs:362 and hosts/identity/phase/tests.rs:709 pin the old
wording. Additional evidence: crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:344-353 puts the unqualified
snapshot help directly on the confirmation answer next to the qualified exception, so the discrepancy exists within one
dialog.

Suggested bucket: other, misleading operation feedback, main confirmation does name the exception.

Confidence: confirmed source only.

Possible cover: spec-lore/HISTORY.md R-ZSN74 permits omitting the price and names, not contradictory help.

Proposed drop: none
