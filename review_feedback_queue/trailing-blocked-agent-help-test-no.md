# Blocked-agent help test no longer detects missing terminal Codex

Reviewed commit: ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

## TLDR

The Settings test can pass if only the experimental Codex is named.

## Details

Review codex-13/l4 at ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

At ntfy.rs:410-420 the list is generated from supported built-ins. Lines 1660-1673 use substring checks for both names,
so Codex (Farhelm) alone satisfies both. R-WZ1M0 requires both. Compare complete list entries or strip the direct name
before checking terminal Codex, as the negative check already does for Antigravity.

Suggested bucket: other, regression coverage only. Both are currently listed. Confidence: confirmed by source only.

Possible coverage: none
