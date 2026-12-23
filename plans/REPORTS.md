# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`non-strict-loopback-mac-refusal`](reports/non-strict-loopback-mac-refusal.report.md) landed 2026-12-23 in #6009: Key macOS loopback locality gating, remote-host disclosure, and Cmd-click refusal off the parsed host (covering >4096-byte, port-0, and non-strict OSC 8 loopback links), keeping non-strict OSC 8 links clickable with full protection (Option A).
- [`acp-overlong-tool-call-guard`](reports/acp-overlong-tool-call-guard.report.md) landed 2026-12-23 in #6022: Clear kept actions on running calls and engage tool_state_lost when a >4 MiB notification is dropped live in Phase::Ready (outside session/load replay), updating R-2G0T3.
- [`bulk-delete-open-tabs-confirm`](reports/bulk-delete-open-tabs-confirm.report.md) landed 2026-12-23 in #6027: Make bulk Delete ask about open terminal tabs even when Skip session confirmations is on, updating R-PAD9D, R-CR7XB, R-0CP42, and R-BTHWQ.
- [`rename-antigravity-farhelm`](reports/rename-antigravity-farhelm.report.md) landed 2026-12-23 in #6029: Rename Antigravity (ACP) to Antigravity (Farhelm) in UI, CLI output, and contracts.
- [`acp-max-open-tools-eviction-guard`](reports/acp-max-open-tools-eviction-guard.report.md) landed 2026-12-23 in #6030: Set tool_state_lost when remember_call evicts a still-running call past MAX_OPEN_TOOLS (leaving the other 255 tracked calls intact) and update R-2G0T3.
- [`acp-raw-input-meta-spec-rationale`](reports/acp-raw-input-meta-spec-rationale.report.md) landed 2026-12-23 in #6033: Update R-2G0T3 in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md to record why rawInput and _meta are ignored and document the accepted gap.
- [`direct-agent-prompt-ids`](reports/direct-agent-prompt-ids.report.md) landed 2026-12-23 in #6026, #6028: Give each prompt to a direct agent an ID that the supervisor's answers, queue and history name, and settle prompts in the app by it.
