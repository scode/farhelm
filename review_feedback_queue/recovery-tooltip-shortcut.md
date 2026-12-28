# New terminal’s tooltip is required both to name and to omit the shortcut beside the recovery card

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

New terminal’s tooltip is required both to name and to omit the shortcut beside the recovery card

## Details

### Source from `recovery/l4`

Change under review: 9ae7b6bd3e649070c589c71fe3ae22c6359b3c8b

Location: `CONTRACT/terminal-tabs.md:85`

R-C1C20 lines 85–86 unconditionally require the shortcut, but 445–446 explicitly replace it with the reason on recovery.
With one surviving shell, terminal/set.rs:2399–2407 and new_terminal_is_refused_beside_the_recovery_card in
terminal/set/tests.rs enforce the latter. Name this exception in the summary to prevent implementing the opposite
behavior.

Suggested bucket: other — contract inconsistency, no demonstrated runtime harm. Confidence: confirmed (source only).

Possible cover: none

Proposed drop: none
