# Recent setup application owns install binding but omits its host-connection rule from routing

Reviewed commit: 69b47a855328c6878b538a48227f92de213848d4

## TLDR

A future review of changes to recent setups can miss the requirement to keep them on the original machine.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/f3` at `crates/gui/farhelm-gui/src/launcher/recents/CONTRACT.md:6`.

Commit `69b47a855328c6878b538a48227f92de213848d4` (omission pre-existing in edited module)

CONTRACT/hosts-connection.md:97,502 R-505C2 covers recent setups.
crates/gui/farhelm-gui/src/launcher/recents/CONTRACT.md:5-6,29-31,42-46 owns view/recents.rs and specifies installation
checks. view/recents.rs:84,120 decides to apply and bind a history folder. The parent added R-505C2 but this module
lacks it. Add the same implements_rules pin to recents and verify routing for changes to view/recents.rs.

Suggested bucket: other, review coverage only.

Confidence: confirmed from manifest.

Possible cover: R-EJQPF overlaps but does not declare R-505C2.

Proposed drop: none
