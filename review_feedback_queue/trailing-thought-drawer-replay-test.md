# Replay fixture compares tool drawers but misses thought drawer state

Reviewed commit: 80abe960abeddf81b8df3347fa2b46675052bf6e

## TLDR

The replay test can pass if thoughts open unexpectedly on reattachment.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-1/l9` at `crates/gui/farhelm-gui/src/direct_agent/tests/work.rs:470`.

crates/gui/farhelm-gui/src/direct_agent/tests/work.rs:457–476 promises identical open drawers after each event,
including in streams with thoughts (shape at 528). The helper at 414–421 filters to tools. Item equality checks only key
and text for thoughts (transcript.rs:355), while the actual fold comes from separate state at transcript.rs:1987–1996.
Compare t.open(item) for each paired item, including thoughts, for both replay paths. This would distinguish equal
thought contents with unequal disclosure state.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no execution.

Possible cover: none.

Proposed drop: none.
