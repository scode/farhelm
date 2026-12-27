# New preview geometry tests rely on GPUI’s fake text layout despite the real-font rule

Reviewed commit: 35cb161c923091b0d0fe80f3b5e1b6c1c63bd726

## TLDR

The tests validate resize advice with artificial wrapping and can miss failures with the app’s fonts.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/l6` at `crates/gui/farhelm-gui/src/direct_agent/tests.rs:16923`.

Under crates/gui/farhelm-gui/, src/direct_agent/tests.rs:16923-16932,16998-17009 rely on a wrapped address occupying
points behind a panel. src/terminal/attached/tests.rs:5836-5852 relies on the link panel overflowing a 520-by-300
window. Both use default gpui::test contexts via direct_agent/tests.rs:203-222 and terminal/attached/tests.rs:183-189.
INTERNALS.md:252-256 (R-VE9DD) explicitly requires real text for wrapping and grid layout. Use
src/launcher/view_tests.rs:4316-4322 with the same assertions on actual overlap and fit.

Suggested bucket: other, test fidelity only.

Confidence: confirmed from source, no tests run.

Possible cover: none

Proposed drop: none
