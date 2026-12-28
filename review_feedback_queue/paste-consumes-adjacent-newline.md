# A Wayland paste ending in a lone carriage return can consume an existing line break

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A Wayland paste ending in a lone carriage return can consume an existing line break

## Details

### Source from `messages/l3`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99

Location: `crates/gui/farhelm-gui/src/components/text_input.rs:1635`

Paths under crates/gui/farhelm-gui/src. Foreign clipboard changes reach the subscription after insertion
(components/text_input.rs:1149-54, components/tests/text_input.rs:965). Immediately before an existing LF, the pasted CR
and existing LF now form one pair. components/text_input.rs:1590-91,1633-36 collapse them to one LF, unlike conversion
before insertion at :1617. R-5W6NH promises a plain break for the pasted CR. Compare the two paths at that boundary and
normalize only the inserted span.

Suggested bucket: other, rare boundary alters form text

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
