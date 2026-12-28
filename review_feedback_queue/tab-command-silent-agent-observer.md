# The new tab-input check can pass after the agent stream stops reporting

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The test can miss a copy of a shell command sent to the agent.

## Details

### Source from `terminal-tests/l4`

Change under review: 1957e24d12f6e8a8707654ac33adff7478fcf90d

Location: `crates/farhelm/tests/e2e/terminal_tabs.rs:1458-1466`

The last positive agent observation at terminal_tabs.rs:1443 precedes the tab command at 1444-53. The only later read
discards drain_for’s result. crates/farhelm/tests/e2e/harness.rs:2264-79 returns on timeout, detach or close, so even a
detached observer or an agent echo delayed beyond one second satisfies the new absence assertion. Check by following
those return paths. Send a fresh distinct agent line after the tab command completes and require its echo before
checking the transcript, so earlier copied input would be visible. This weakness concerns the new oracle, not evidence
of actual duplication.

Suggested bucket: other, test coverage only. Confidence: confirmed. Source analysis only.

Possible cover: none

Proposed drop: none
