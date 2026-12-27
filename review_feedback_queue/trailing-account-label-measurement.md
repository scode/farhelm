# Settings repeatedly measures the account scope label during layout on fleets with many warnings

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

Settings repeatedly measures the account scope label during layout on fleets with many warnings.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l6` at `crates/gui/farhelm-gui/src/settings/containers/lingering.rs:138`.

Confirmed repeated layout. crates/gui/farhelm-gui/src/settings/containers.rs:576-582 builds every row and :490 adds the
shared warning. Its scope label at settings/containers/lingering.rs:133-140 uses flex_1. R-44AXK in
crates/gui/farhelm-gui/INTERNALS.md:298-302 explicitly covers every repeated text item because each sizing probe shapes
the label. Use the row width less button and gap with flex_none in Settings. Check narrow wrapping and a list of many
warning hosts.

Suggested bucket: other, layout cost specified in the GUI contract. No timing measurement.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
