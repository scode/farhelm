# Keyboard users cannot scroll through a highlighted slash command taller than the menu

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

In a short window, the menu can show only the start of the expanded command description. Reading the rest requires a
pointer or a larger window.

## Details

Review report drafts-1/f1 on 2125a4740900834f9995695fe040868a8f9494a9

Source only. In crates/gui/farhelm-gui/src/direct_agent/slash.rs the highlighted agent row at slash.rs:3047-3054 now
wraps to eight lines while the menu can leave only one row of space. Shown::filtered at 1855-1864 gives commands no
note. page_note at 1974-1989 rejects all such menus (view.rs:6777-6786,15403-15411). Arrows at view.rs:6864-6869 move
the highlight, collapsing the old row, or reveal the same row at its top (slash.rs:1874-1885). The top-edge activation
exception in R-51AQN permits Enter but does not make the remaining scrollable content keyboard reachable under
CONTRACT/keyboard-focus.md R-W4PPP. Check the oversized default case in tests/slash_menu.rs:1499-1534 with a single
matching command. Allow paging while preserving the highlight for oversized commands as for choice notes.

Suggested bucket: other, affects keyboard use in short windows.

Confidence: confirmed by source.

Possible cover: R-51AQN covers oversized activation only.

Proposed drop: none.

Revision: corrected range-end test lines and added key dispatch references.
