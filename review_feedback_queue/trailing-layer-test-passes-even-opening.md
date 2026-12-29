# New-layer test passes even if opening a dialog leaves the half-second guard armed

Reviewed commit: 2b379b798c4bb63b18d10fba221fcd8ec303e71d

## TLDR

The regression test could miss Enter being blocked after a dialog opens and disappears without another key or click.

## Details

Review lifecycle-6/l4 at 2b379b798c4bb63b18d10fba221fcd8ec303e71d

Source inspection settles l4. In crates/gui/farhelm-gui/src/focus_tests.rs:1893-1908 even if focus.rs:2567-2574 left
AutoClosed unchanged, the held Escape would still be caught by focus.rs:310-322. actions.rs:706-712 excludes a
focus-taking layer from session input, so the first fresh Escape clears the old guard in focus.rs:508-522 and closing
installs the ordinary Escape guard at :355-367. The final Enter therefore passes either way. Keep the held case and
separately let a layer open and close programmatically without intervening input after a pointer-opened menu auto-closes
with no last key. Confirm Enter passes immediately. This distinguishes opening from retirement by a new key.

Suggested bucket: other, a coverage gap for R-B6QNX. Confidence: confirmed by source analysis, no runtime observation.

Possible coverage: none
