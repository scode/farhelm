# The prompt menu test misses a fresh Enter reaching chat after automatic dismissal

Reviewed commit: 4b02c4be41330d8b0a7826b3688bebac1d284fa6

## TLDR

The prompt menu test misses a fresh Enter reaching chat after automatic dismissal

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review model/l2 at `crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:2050–2073`.

crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs:2050–2073 The R-REG31 enforcement test
(CONTRACT/keyboard-focus.md:755) opens over an empty draft, then passes true to keyboard
(direct_agent/tests.rs:7815–7833 sets is_held). Even without the guard in direct_agent/view/settings_menu.rs:313–316 a
repeat on a new focus or Enter on the blank editor sends nothing. Check a fresh Escape over the running turn, with a
positive control after expiry, or a fresh Enter over a nonempty sendable draft. This is a coverage gap, not an observed
failure of the guard. Revision: The held-key branch in crates/gui/farhelm-gui/src/focus.rs:497–506 returns before the
fresh automatic guard at 507–517. Even if layers.rs:1955–1972 mapped this closure to Normal, the test would still miss
the defect. The menu-specific test needs a fresh press after pointer opening to exercise this integration.

Reviewer priority — other, test coverage only Confidence: confirmed (source inspection only).
