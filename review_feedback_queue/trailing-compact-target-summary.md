# R-HCKBW summary omits the locked Compact target check and setting exclusion

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The supervisor’s viewer-input summary would let an implementation compact the wrong run or accept a model change during
compaction.

## Details

Review report compact-2/l5 on ce7c5b574033db91dae78725839a75b042344618

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:829-841 (R-HCKBW) names attachment ownership, Compact
refusals and Stop targets but lacks the obligations at :3354-3358. A valid current attachment can submit an action
carrying an unknown or different run ID. Passing the attachment checks and dispatching against the current run would
follow that summary while violating the detail. See runtime.rs:2244-2248,2414-2422 and runtime/tests.rs:4981-4995.
Likewise the summary restricts settings during ACP forms but does not bar a valid model pick during Compact. State the
locked run, conversation, support and idle checks and input restrictions in the summary, referencing R-KYVNC. This
revises the initial spec assessment because these are concrete omissions under
.agents/spec-compliance-review.md:302-307.

Suggested bucket: other. Specification coverage, current runtime has the guards.

Confidence: confirmed by source and contract.

Possible cover: CONTRACT/direct-agents.md R-KYVNC also governs, but each edited summary must stand on its own.

Proposed drop: none
