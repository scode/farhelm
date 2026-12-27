# Cancelling an oversized choice list leaves outdated tool details available for the next request

Reviewed commit: ed908433f0a02a124a9b9952ee3cda8ca84b2023

## TLDR

A later permission prompt can show an earlier edit instead of the latest one the agent described if Farhelm cancelled
the intervening request because its answers were too long or numerous.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l5` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:4103`.

Source only. crates/farhelm-supervisor/src/direct_agent/acp.rs:4082-4105 returns before matching the running call at
4117-4118 or recording its new paths and body at 4325-4334. Cancellation does not end that call. A subsequent request
about the same running call that omits those fields inherits the stale copy at 4185-4200,6483-6494. R-2G0T3
(CONTRACT.md:1173-1194) says a request's paths and body replace the call's. Synthesis checked #6270 as well. A repeated
start omitting those fields also republishes the old action at acp.rs:4809-4840 and preserves it via note_report at
4915-4923. The option test checks only the cancelled request and the repeated-start tests supply no rejected intervening
request. Trace a running call through an option-only refusal with changed details and a later sparse request before any
finish. Merge the supplied details for an identified running call independently of option admission or mark its action
unknown. Leave already pending requests fixed.

Suggested bucket: high for showing the wrong action when deciding. No evidence of a shipped agent retrying this way or
acting destructively, which would warrant reassessing highest.

Confidence: confirmed in source for the described sequence.

Possible cover: R-2G0T3, R-N40W8. acp.rs:4288 explicitly limits updates to held requests but the contract gives no such
exception for paths and body.

Proposed drop: none

### Related checks

streams-2/c2 (crates/farhelm-supervisor/src/direct_agent/acp.rs:5834-5847). Set aside as duplicate of streams-1 l5.
acp.rs:4103 returns before 4325-4334 replaces the action. A v9 checkpoint retains it and 4185-4200 can use it again.
Formats 3–8 strip that action and a sparse request is cancelled instead. Fixing admission as in streams-1 l5 addresses
the cause. No separate highest impact established.
