# An identical replacement can inherit the previous chat label’s click suppression

Reviewed commit: dbdbb4828acdc21740a8394d151285b196eade9f

## TLDR

After an early click reveals an address, a corrected reply that puts the same label back in the same spot can ignore
hover and clicks until the pointer moves.

## Details

Review chat-9/f1 at dbdbb4828acdc21740a8394d151285b196eade9f

Synthesis extends this to a distinct reply. With the reader at the top of a long transcript, withdrawing the first
one-line answer can put the next identical answer at the same row index and coordinates. This is different output under
INTERNALS.md:1513-1517,1530-1544 even if the destination matches. The later menu path also checks the held point at
links.rs:1356-1359. The replacement test at tests.rs:18136-18154 changes the destination before restoring it and checks
compact text, so misses a hold surviving a direct swap. In crates/gui/farhelm-gui/src/direct_agent/, view.rs:8876-8887
uses the fold hold after revealing a URL. For a short single-line reply the first label can stay in place.
links.rs:1585-1595 stores its Hover. A replacement gets a new occurrence (transcript.rs:1155-1156), dropping the reveal
(view.rs:7865-7874). But links.rs:836-870 retires other state and never the landed fold hold. Hover::same_link at
517-519 compares row index, link number and target only. An identical replacement therefore still matches, preventing
fresh hover and suppressing presses at 1718-1722 and 1356-1359. R-NFHM0 distinguishes a rebuild of the same occurrence
from a different link brought there by output. Verify by following a same-text correction after the reveal frame with no
pointer movement. Store RowIdentity with the landed hold and drop it when its occurrence goes away, preserving it across
redraws of that same occurrence.

Suggested bucket: other — Moving the pointer restores the link. Confidence: confirmed by source.

Possible coverage: none
