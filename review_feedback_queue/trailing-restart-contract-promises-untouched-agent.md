# Restart contract promises an untouched agent even when the required second goal check refuses after stop

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

A user can be left with a stopped agent and no replacement after a goal changes, despite the general promise that a late
consent refusal leaves it running.

## Details

Review codex-12/l8 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

CONTRACT/destructive-consent.md:37-40,132-133,147-148,258-263 includes goal consent but still says a late refusal leaves
the current agent untouched, citing R-BB0YW. That cited rule at
crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:562-565 explicitly requires the opposite for the
second goal check. service/core/direct_agents.rs:4453-4469,4498-4507 stops the agent before calling
service/core/resume_goal.rs:234-242 again, where a changed goal refuses. Clarify the product rule to distinguish refusal
of stop permission from refusal of resume permission after an authorized stop. Preserve the second check. Source only.

Suggested bucket: other, conflicting specification with an explicit runtime error. Confidence: confirmed.

Possible coverage: R-765KA allows a general statement to omit a narrow exception, but here the detail says the final
check is before stopping and cites a rule which explicitly puts one after stopping.

Synthesis: distinct from codex-10 l4 at crates/farhelm-helm/src/sessions.rs:3968, which times out before dispatch. For a
live, idle, resumable captured agent in the same folder with no competitor,
service/core/direct_agents.rs:4148-4189,4363,4392 admits Restart without stopping working tasks. Let both the helm
inspection and first mutation probe find inactive. After sweep, the second probe can still verify metadata yet time out
on the goal alone (direct_agent/codex/probe.rs:89-95,107-120, assuming successful cleanup). Unknown differs from
approved Inactive at service/core/resume_goal.rs:55-69,240. That is a consent mismatch after actual stop, not just an
inability to reach the host. The code satisfies R-BB0YW. The contradiction remains confined to the specification.
