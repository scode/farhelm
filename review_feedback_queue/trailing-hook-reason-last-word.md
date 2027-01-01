# A complete last word can disappear from a blocked prompt’s reason at the 300-character boundary

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

Farhelm can hide most of the explanation even when it fits before the cutoff.

## Details

Source only. CONTRACT/direct-agents.md:378–380 and crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:3555–58
specify cutting after 300 characters. In crates/farhelm-supervisor/src/direct_agent/claude/blocked.rs:64–73 the 301st
character is discarded before checking word boundaries. When that character is a space, the final complete word in the
first 300 is stripped, potentially a long path or identifier. The test at 151–174 checks an exact fit and a word
continuing past 300, missing this boundary. Inspect the character returned by nth and retain the whole prefix when it is
a space. Add coverage for a word ending at 300 followed by another word.

Suggested bucket: other, uncommon display loss. Confidence: confirmed by source.

Possible cover: spec-lore/HISTORY.md:5109–11 accepts losing text after 300.

Introduced in f0acfd7bd74f65c141370fef691a5c2c45a4d585.

Trailing review claude/l2.
