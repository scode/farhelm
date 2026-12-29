# The empty-menu test passes without proving that keyboard users can reach or read the explanation

Reviewed commit: 4b02c4be41330d8b0a7826b3688bebac1d284fa6

## TLDR

The empty-menu test passes without proving that keyboard users can reach or read the explanation

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review model/f1 at `crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:2317–2341`.

crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:2317–2341 R-A06TZ cites this test at
CONTRACT/keyboard-focus.md:1068–1071. It checks the menu shell and absence of row zero, then sends held Enter
(tests.rs:7815–7833), End and Escape. Neither the explanation text, the focus target and its name nor the effect of
scrolling is asserted. Removing the explanation from settings_menu.rs:900–914,1014–1038 leaves the checked conditions
unchanged. Assert the explanation and focused named region, use an overflowing body and check the offset or final text
bounds after End. Use fresh Enter to test fall-through.

Reviewer priority — other, test coverage only Confidence: confirmed by source inspection only.
