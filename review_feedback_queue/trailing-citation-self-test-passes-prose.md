# Citation self-test still passes when prose takes priority over a unique label

Reviewed commit: 140f7ffe097b285eb16b03df3a2d4bdb4ed08a5b

## TLDR

The checker’s test does not catch a change that would bring back spurious warnings for an unambiguous section label.

## Details

Review release-1/f2 at 140f7ffe097b285eb16b03df3a2d4bdb4ed08a5b

scripts/check-agents-md.py:412-414 supplies a single bold label and exactly one matching paragraph. Both branches at
lines 137-145 independently succeed. A checker that used the prose count whenever any prose matched would pass this case
and the two-paragraph case without a label at lines 415-417. The observable distinction is zero warnings for one label
with two matching paragraph openings, versus a warning for the same two paragraphs without the label. Use the same
repeated paragraphs in both cases. Lines 472-473 already enforce zero unexpected warnings.

Suggested bucket: other, checker regression coverage only. Confidence: confirmed by source.

Possible coverage: none
