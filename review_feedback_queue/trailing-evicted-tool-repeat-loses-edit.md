# A sparse repeat of an evicted running step allows a later request to omit its original edit

Reviewed commit: 86970f9212de0c5101504c4c2c65b3b3e1d0772e

## TLDR

When more than 256 steps overlap, a repeated start can make a permission request appear complete even though the
original edit is missing.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l15` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:4812`.

Incomplete fix. Source only. crates/farhelm-supervisor/src/direct_agent/acp.rs:4751-4762 evicts the oldest running call
without ending it. A repeat before any finish now misses running_call at 4721-4729,4808-4816 and gets a new ID and known
empty base. A title-only repeat thus produces a kept action with no body or paths at 4915-4923,6470-6496. A following
request omitting them passes the loss check at 4117-4132 because the call is now tracked, then inherits that empty body
at 4185-4200. Compare the forgotten-call case in acp/tests.rs:13069 with a sparse repeat before the request. Preserve
enough bounded evidence of eviction to require the complete action for a possible repeat, or conservatively keep it
unknown while ambiguous.

Suggested bucket: high for a misleading decision about a running action.

Confidence: confirmed by source for this sequence. No evidence a shipped agent repeats an evicted step this way or
performs a destructive operation, which would change the priority.

Possible cover: R-2G0T3 CONTRACT.md:1152-1156,1189-1193 distinguishes eviction from completion and requires a whole
report to recover the action. Lines 1121-1123 cover fresh starts after a gap. No gap or finish here. work-3/l13 concerns
timing, not request contents.

Proposed drop: none
