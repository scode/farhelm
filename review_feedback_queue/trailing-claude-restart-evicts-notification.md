# A failed Claude restart evicts an earlier notification even after restoring the capture

Reviewed commit: 634fcc26cd00fb35c90e1a6eab9be74d6d7d3aee

## TLDR

With ten warnings already present, a failed Restart can erase the oldest one, including an earlier conversation ID, even
when it puts the session back.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `resume-1/l1` at `crates/farhelm-supervisor/src/store.rs:7371-7375`.

Confirmed SQL and corrected head lines. crates/farhelm-supervisor/src/service/core.rs:14443 posts before spawn.
crates/farhelm-supervisor/src/store.rs:6504,7371-7375 trims immediately. core.rs:14523-14527,14680-14681 restores and
withdraws, but store.rs:6614-6630 only deletes the provisional row, leaving nine. R-2S0ZX requires ten most recent,
R-NEB0H says a restored failure posts nothing. Check service/core/tests/claude_restart.rs pre-spawn failure with a full
history instead of empty. Preserve the oldest pending outcome and restore it atomically on abort or defer trimming.

Suggested bucket: other, lost warning history without established loss of user work.

Confidence: confirmed from source, not executed.

Possible cover: none

Proposed drop: none
