# A replacement hyperlink with the same address but a shorter preview can inherit incorrect resize advice

Reviewed commit: 35cb161c923091b0d0fe80f3b5e1b6c1c63bd726

## TLDR

When a terminal program changes the label under a stationary pointer, the app can still advise enlarging a window that
now fits the preview.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/l1` at `crates/gui/farhelm-gui/src/terminal/attached.rs:3633`.

Under crates/gui/farhelm-gui/src/terminal/, attached.rs:2687-2691,3124,3427,3633-3637 stores only the URI for a size
hold and suppresses the new panel. disclosure.rs:632-657 adds lines for a warning and its quoted text. When those lines
caused the overflow and the program replaces the label so the warning disappears, the new panel was never shown, but
tunnels.rs:347 still returns the resize message. Compare attached/tests.rs:6174-6180 (warning change) with :5852 (same
destination, unchanged size). Retain the size-relevant warning and hint alongside the URI and fall back to hover advice
when those change. This is a remaining case in the new classification, previously all absent panels got resize advice.

Suggested bucket: other, misleading recovery advice only.

Confidence: confirmed by source.

Possible cover: R-7RPY1 includes repeat clicks for the oversized preview, R-8CCXS addresses different destinations.
Neither explicitly accepts a changed warning. attached.rs:499 acknowledges the limitation.

Proposed drop: none
