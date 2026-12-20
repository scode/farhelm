# Outer `START_LIMIT` timeout in `acp_base::attach` preempts inner timeouts and drops failure diagnostics

Reviewed commit: c41f52d3d85768177c9a1530311e001812707167

## TLDR

When an opt-in Antigravity (ACP) harness drift test stalls during startup, the outer 90-second timeout always fires
before the inner viewer wait's 90-second timeout. That drops the viewer's phase/state diagnostics and skips login or
usage refusal detection, reporting a bare timeout `FAILED` instead of `COULD NOT RUN` or a diagnostic explaining where
startup stalled.

## Details

Bucket: `other` (confined to opt-in maintainer harness drift tests). From the trailing review of
`0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Competing outer `tokio::time::timeout(START_LIMIT, ...)` always expires before inner `START_LIMIT` waits

Reviewer record `claude-tokenless-and-harness-drift/f1` (finding, log line 1); location:
`crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:346-371` (line 351 in `c41f52d3`).

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `c41f52d3d85768177c9a1530311e001812707167`,
  `#5780`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:339-371`, `attach` wraps its reconnect loop in
`tokio::time::timeout(START_LIMIT, async { ... })` started at `t0`. Inside the loop, after `DirectViewer::try_connect`
completes (at `t1 > t0`), it calls `viewer.try_attach_once_served(id, 1, START_LIMIT)` (deadline
`t1 + START_LIMIT > t0 + START_LIMIT`) and then `viewer.try_until("ACP startup", START_LIMIT, ...)` (deadline
`t2 + START_LIMIT > t0 + START_LIMIT`), attaching `.map_err(|e| failure(&viewer, turned, &e))` to the inner `try_until`.

Because both inner deadlines are strictly later than the outer `t0 + START_LIMIT` deadline, any startup hang cancels the
loop at the outer `tokio::time::timeout` and returns `anyhow!("ACP startup timed out before a ready attachment")`:

1. `failure(&viewer, turned, &e)` (line 358 at tip, 371 in `c41f52d3`) can never run on a timeout, so
   `ACP phase=..., finished=..., detached=...` is never printed and `refusal(&text, "", turned)` never inspects startup
   notices or stderr for auth or quota blocks to classify the stall as `CouldNotRun`.
2. `DirectViewer::try_attach`'s `{stage} timed out after ...` diagnostic
   (`crates/farhelm/tests/e2e/direct_viewer.rs:101-106`) is also preempted on any attach or replay timeout.

Fix: record `let deadline = tokio::time::Instant::now() + START_LIMIT;` at entry and pass
`deadline.saturating_duration_since(tokio::time::Instant::now())` to each inner call instead of wrapping the loop in a
competing outer `tokio::time::timeout(START_LIMIT, ...)`, so the inner wait expires at `deadline` and runs
`failure(&viewer, turned, &e)` (or surfaces `try_attach`'s stage) cleanly.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `claude-tokenless-and-harness-drift/f1` (finding), group `claude-tokenless-and-harness-drift`, findings log line 1
