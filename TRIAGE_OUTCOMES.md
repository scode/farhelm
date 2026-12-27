# Triage outcomes

## restart-to-update-drops-unsent-prompts.md

- Outcome: `fix spec+code`
- Assessment: Confirmed by code inspection. Quit, window close and updating can lose local drafts and partial answers.
  The update says sessions keep running, which does not preserve desktop input. No live reproduction.
- Decision: On 2026-12-26, “Should unfinished messages survive closing Farhelm or rebooting the host?” settled 4 items.
  The maintainer chose “Keep it until you quit — Let you copy drafts and failed messages, mark uncertain delivery, and
  warn before replacing a session or quitting with unfinished work. A crash can still lose text. Medium to large
  change.” Give users a chance to keep unfinished input before leaving Farhelm. Update R-YC4WY, R-F8PMQ, R-WP6AH.
- Completion criteria: Warn before Quit, closing the window or restarting for an update would discard drafts or partial
  answers. Identify affected sessions and allow cancellation. Keep this in memory only. No new persistent storage or
  automatic resend.
- Execution: planned in `plans/queue/quit-drafts.md`

## stop-ends-working-agent-without-question.md

- Outcome: `fix spec+code`
- Assessment: Code inspection confirms the reported behavior. Stop checks extra tabs but can kill busy work without
  asking. Stop and suspend also has exceptions for running sessions. The help already mentions processes. No live
  reproduction during triage.
- Decision: On 2026-12-26, “When should Farhelm ask before stopping, deleting or starting over?” settled 5 items. The
  maintainer chose “Ask about work at risk — Explain conversation loss in Replace with. Ask once for any batch
  replacements, interrupted deletions, or stopping busy agents and live shells, including Stop and suspend. Medium
  change.” Ask before stopping busy agents or live shells. Update R-94YRK, R-N0VYH, R-ZHVGQ, R-0CP42, R-BTHWQ.
- Completion criteria: Include Stop and Stop and suspend, even without extra tabs. Explain running work can end. Ask
  once per batch and respect Skip session confirmations. Keep existing protections.
- Execution: planned in `plans/queue/confirm-stop-work.md`
