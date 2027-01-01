# New listing contract and manual promise Restart keeps choices even when the agent no longer offers them

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

An agent advising the user how to preserve a model or effort can promise too much about Restart.

## Details

CONTRACT/agent-cli-core.md:761 says plain Restart keeps the last confirmed choices.
crates/farhelm/src/agent_instructions.rs:297-301 teaches that for Codex and Antigravity.
CONTRACT/direct-agents.md:1570-1575 explicitly specifies an unavailable setting on restart. Farhelm warns, uses the
agent's setting and updates the persisted choice. R-CMP9H at
crates/farhelm-supervisor/src/service/core/CONTRACT.md:90-93 covers retention of stored overrides, not the agent
accepting them. Compare
crates/farhelm/tests/e2e/direct_agents.rs::restart_and_clear_forget_an_unavailable_effort_after_warning_once. Qualify
both new statements with continued availability. Source and contract only. Source confirmation for Antigravity at
crates/farhelm-supervisor/src/direct_agent/acp.rs:2897-2925,2950-2952. The existing test at
crates/farhelm/tests/e2e/direct_agents.rs:1001-1048 checks an unavailable high effort is forgotten. No test executed.

Suggested bucket: other, inaccurate guidance for a changed set of options. Confidence: confirmed contract mismatch.

Possible cover: CONTRACT/direct-agents.md:1570-1575

Introduced in d9da24b0e6adc0b02062411c5762473ac3782e46.

Trailing review listing/l8.
