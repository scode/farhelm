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

## Further evidence through 6551db14

A user can agree to stop a working Claude session on the assurance it will resume, then get a new conversation instead.

Review messages-11/l3 at 1c9087c01be153b529475270904a21e925556401

Static inspection at crates/gui/farhelm-gui/src/session_list/restart.rs:442-443,457,497-512,530-548. The new
unconditional statement is shown on a working first turn with a resume offer and confirmations on. Trace a path-backed
capture without a recorded finished turn whose transcript is missing after stop through
crates/farhelm-supervisor/src/service/core.rs:14865-14889,14920-14933. The supervisor deliberately uses Start and clears
capture. The notification comes after consent. Bulk rows at restart.rs:465-482 also promise resumption, including for a
session interrupted before its first saved prompt. Qualify the promise for launches subject to fallback and check both
surfaces' wording. The separate Waiting with background work case is handled at 469-473.

Suggested bucket: other, inaccurate pre-action information. Stopping work is explicit and no additional loss of a saved
transcript is established. Confidence: confirmed by source.

Possible coverage: Discovery comparison excludes hosts-4 l6 as a duplicate. That concerns an approval for a command with
no resume template and a refusal before stop. This record concerns Working single and bulk pre-stop consent
specifically. CONTRACT/sessions-restart.md R-KFY26 accepts starting fresh with notification but does not accept a
confirmation promising resume.
