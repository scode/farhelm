# Repeated notice test passes when only the GUI name changes and the screen reader gets the same node

Reviewed commit: 817276b203f99528e04949385f285ad807cee35f

## TLDR

The test can miss a regression that leaves a screen reader silent when the same failure happens again.

## Details

Review navigation-2/l1 at 817276b203f99528e04949385f285ad807cee35f

crates/gui/farhelm-gui/src/main_view_tests.rs:104-112 collects (element_id, accesskit_id). At 586-590 only the old pair
must be absent. main_view.rs:829 uses the new post sequence in the first component, so this passes even if the second
component is unchanged. vendor/gpui/src/window/a11y/debug.rs:201 exports the actual node ID separately. Compare the
second components independently and verify the repeated words still have the expected live setting. This is a test gap
only. GPUI currently derives IDs from global element identity.

Suggested bucket: other, regression coverage. Confidence: confirmed by source, no execution.

Possible coverage: R-AMCX3 requires a new announcement.
