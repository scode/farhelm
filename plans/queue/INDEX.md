# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [complete] `acp-overlong-tool-call-guard.md` — Clear kept actions on running calls and engage tool_state_lost when a >4 MiB notification is dropped live in Phase::Ready (outside session/load replay), updating R-2G0T3. (after `acp-gap-stale-tool-actions.md`)
- [pending] `acp-max-open-tools-eviction-guard.md` — Set tool_state_lost when remember_call evicts a still-running call past MAX_OPEN_TOOLS (leaving the other 255 tracked calls intact) and update R-2G0T3. (after `acp-overlong-tool-call-guard.md`)
- [pending] `acp-raw-input-meta-spec-rationale.md` — Update R-2G0T3 in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md to record why rawInput and _meta are ignored and document the accepted gap. (after `acp-max-open-tools-eviction-guard.md`)
- [pending] `lost-tool-details.md` — Refuse a direct agent's permission request after a broken protocol line or a tool message without a readable call ID, reusing tool_state_lost, and update R-2G0T3 and R-GB1W8. (after `acp-diff-non-string-text-reject.md`, `acp-max-open-tools-eviction-guard.md`)
- [in-flight ae5311] `direct-agent-prompt-ids.md` — Give each prompt to a direct agent an ID that the supervisor's answers, queue and history name, and settle prompts in the app by it. (after `acp-gap-stale-tool-actions.md`, `direct-agent-host-loss.md`)
- [in-flight 0ca4a9] `rename-antigravity-farhelm.md` — Rename Antigravity (ACP) to Antigravity (Farhelm) in UI, CLI output, and contracts.
- [in-flight 3306f6] `bulk-delete-open-tabs-confirm.md` — Make bulk Delete ask about open terminal tabs even when Skip session confirmations is on, updating R-PAD9D, R-CR7XB, R-0CP42, and R-BTHWQ.
- [pending] `direct-agent-compact-work-groups.md` — Fold routine agent work into one expandable row in the Farhelm interface. (after `direct-agent-prompt-ids.md`)
