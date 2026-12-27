# Mixed Restart/Replace promises conversation resume even when Claude can start fresh

Reviewed commit: 4270f75cf0b99193a0d559a0186ac66bf901386e

## TLDR

A user confirming a batch can be told their conversation will resume when Farhelm may instead clear its saved ID and
start over.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/l9` at `crates/gui/farhelm-gui/src/session_list/restart.rs:410`.

crates/gui/farhelm-gui/src/session_list/bulk.rs:418-423 uses restart.rs:409-425 for every Restart.
bulk_start_tests.rs:825 locks in “Restarting resumes the conversation:” for the ended case. Include an ended resumable
Claude session without a recorded completed turn alongside a tab-bearing Replace.
crates/farhelm-supervisor/src/service/core.rs:13876-13894,14116-14124 can decide after stop to run a fresh command when
the transcript is missing. Say Restart tries to resume or qualify the consequence for this case.

Suggested bucket: other, misleading confirmation wording. The restart behavior itself is intentional and notified.

Confidence: confirmed by source only.

Possible cover: CONTRACT/sessions-restart.md:187-207 R-KFY26 accepts the fresh start, including interrupted work, but
not a guarantee of resume in advance. Distinct surface from warnings-2/f2.

Proposed drop: none
