# The prompt strip can present the first offered model or effort as active without a report

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

Users can see a model or effort the agent offered but never said it was using.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/l3` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:6654`.

Commit `4ff332644007c5a6aae2bce3a8c7a25a91097394` (new R-QHC43 guarantee, pre-existing fallback).

CONTRACT/direct-agents.md:925-929 requires omitting settings the agent does not report. In
crates/farhelm-supervisor/src/direct_agent/acp.rs:2708-2719,6641-6670 an opening list with choices but no currentValue
becomes the first choice. This is independent of any acknowledged switch.
crates/gui/farhelm-gui/src/direct_agent/view.rs:9156-9170 returns that name unconditionally and
view/prompt_strip.rs:647-655 labels it. Verify by tracing the opening metadata before any setting request and the input
fixtures in tests/strip.rs:51. Preserve unknown current separately from the choices and suppress its label until
reported or confirmed. Check checkpoint compatibility. Additional source validation: acp.rs:2301-2309 publishes this
metadata. If the requested launch choice is first, find_choice at 7023-7042 treats it as already active and
launch_selectors at 2376-2385 sends no change. Plain Restart similarly skips the request at 6981. This can leave the
requested model unapplied without warning. The strip test at tests/strip.rs:332 starts with decoded metadata and cannot
see the guess.

Suggested bucket: other, misleading setting for incomplete reports.

Confidence: confirmed by source, no runtime observations.

Possible cover: R-A6JEC for accepted switches, distinct from an opening list.

Proposed drop: none
