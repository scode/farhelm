# The dismissal regression test can pass if the next double-click loses its second press

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression that swallows the second press of a fresh double-click after dismissing an upload error could go unnoticed.

## Details

Review report selection-2/l10 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

In crates/gui/farhelm-gui/src/direct_agent/tests.rs:27531-27535 the test promises a fresh double-click works. The first
press alone satisfies the navigation assertion at 27612-27613. At 27614-27625 the checks for no copy and no highlight
also pass if the dismissal guard eats the next press entirely. view.rs:14901-14911 returns early for absorbed presses.
The old selection assertion would now be wrong since view.rs:9230-9241 suppresses multi-click selection on links. Check
the link press separately via pending_gestures().0 at view.rs:4207-4211 or use a fresh double-click on plain text with a
positive word-copy assertion. tests.rs:27632-27654 checks the different case of a fresh first click while hidden.

Suggested bucket: other, reduced test discrimination only

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
