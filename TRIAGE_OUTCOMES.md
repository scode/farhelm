# Triage outcomes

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
