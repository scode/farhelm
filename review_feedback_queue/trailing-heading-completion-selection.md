# Completing a heading discards a selection even when its displayed prefix survives

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A selected hash sign can lose its highlight and stop copying when the agent finishes writing a heading beginning with
the same sign.

## Details

Review report selection-2/l4 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

In crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3960-3983,4043-4051 a lone hash is prose. An append of a space
followed by a hash and a title makes the first displayed character the same hash in a heading. In
view.rs:2997-3009,9637-9652 the block comparison rejects it even when the item, prefix, cell and both grapheme
boundaries are unchanged. R-85GG7 requires preserving that span. Check the two displayed spellings against the prefix
predicate and allow prose-to-heading style changes when no selection unit changes.

Suggested bucket: other, rare streaming Markdown transition

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
