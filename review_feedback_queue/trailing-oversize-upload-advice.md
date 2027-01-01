# The oversize prompt warning advises cutting text for a file upload even when the draft has no free slot

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A user with 32 attachments who follows the prompt warning cuts their text only to have the recommended paste refused.

## Details

Review report chat-2/l6 on a9a4c271506cd6038813be1ab54e15086a1fa88b

In crates/gui/farhelm-gui/src/direct_agent/view.rs:5791-5818 exactly 32 attachments pass the count check. An oversized
send always recommends Cut and paste as a file at 1476-1483. That shortcut offers one additional text attachment at
8959-8978. With 32 chips, free_attachment_slots at 8395-8414 returns zero and offer at 8653-8666 refuses before upload
(R-1S9PD). The same applies with pending uploads filling the budget. Compare tests.rs:19882-19952 with 19960-19967,
which exercise each bound separately. Use shortening or freeing a slot as the remedy when the budget is full, and check
the combined boundary. R-0GZCQ requires an actionable error.

Suggested bucket: other, an avoidable failed paste. Cutting is the user's own edit and no permanent loss is established.
Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
