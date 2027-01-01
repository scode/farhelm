# R-85GG7 summary allows multi-click selection after a target moves or a dismissal

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Following the summary alone can make a double-click copy a different word after new output shifts a short conversation.

## Details

Review report selection-2/l1 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

Compare CONTRACT/direct-agents.md:153-164 with 1106-1112. The summary disqualifies action on a control or link but does
not require the same text in the same place or exclude a dismissal. A first click on plain text followed by new output
lifting the row and a second press in the same place satisfies the summary and violates the detail. Include those
conditions or point explicitly to the click-series cases. This is a specification omission, not a claim that the
implementation accepts the second click.

Suggested bucket: other, contradictory guidance for implementers

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
