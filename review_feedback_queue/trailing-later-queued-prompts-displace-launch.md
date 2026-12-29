# Later queued prompts can displace the launch prompt when a resumed goal starts early

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

A follow-up can run without the original instructions. Farhelm marks those instructions undelivered even though it
accepted them first.

## Details

Review codex-11/l10 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Named CodexDirect allows an initial message (crates/farhelm-proto/src/launch.rs:385-402). Under
crates/farhelm-supervisor/src/direct_agent/, runtime.rs:824-825 records it separately. Connected input during setup at
runtime.rs:4926-5004,2190-2227 and codex/input.rs:369-393 can fill the queue up to prompts.rs:765-772 without reserving
a slot or bytes. With an automatic turn at resume, codex/input.rs:449-470 builds a temporary queue including the launch
prompt. On overflow it rejects the launch prompt and retains all later messages for release. runtime.rs:2588-2605
accounts for it as undelivered. CONTRACT.md:1797-1800,2930-2943 require deferral and oldest eligible first. Trace
automatic_goal_before_resume_holds_the_launch_prompt with the pending queue at its count or combined byte limit. Reserve
space during named startup or keep the launch prompt separately until dispatch.

Suggested bucket: other, exceptional queue pressure, original text recoverable. Confidence: confirmed by source, closing
l10.

Possible coverage: R-ACCKR specifies refusing the prompt past capacity. Here the earliest accepted prompt is the one
refused.
