# The adoption test accepts an outgoing summary command for the wrong adapter version

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

A supervisor that sends the wrong version of a command after an update can pass the test meant to keep older Claude
sessions working.

## Details

crates/farhelm-supervisor/src/direct_agent/runtime/tests/claude.rs:318–380 runs the v2 and v3 golden adoption cases. The
fake peer reads a line, extracts its ID, and answers using the fixture's version regardless of the outgoing tag. The
test checks the recorded command's op and id only. An outgoing summary hardcoded to the latest version would pass here
while a live v2 adapter rejects the mismatch in claude-v2.mjs:109. The same check is in claude-v3.mjs:109. Assert
read["v"] equals version alongside the op check. The separate tests for constructing versioned commands do not verify
which version the restored driver actually selected.

Suggested bucket: other, coverage gap only. Confidence: confirmed by source.

Possible cover: none

Introduced in f0acfd7bd74f65c141370fef691a5c2c45a4d585.

Trailing review claude/f4.
