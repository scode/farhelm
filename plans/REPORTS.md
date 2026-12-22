# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`skip-confirmations-help-single`](reports/skip-confirmations-help-single.report.md) landed 2026-12-22 in #5943: Restore the word 'single' in skip_session_confirmations_help so Settings accurately states that deleting a single session with open terminal tabs still asks.
- [`terminal-non-left-outside-press-cancel`](reports/terminal-non-left-outside-press-cancel.report.md) landed 2026-12-22 in #5966: Add window-level non-left MouseUp and capture outside MouseDown cancellation inside AttachedTerminal's canvas listener and document the single-undisturbed-gesture rule.
- [`osc8-file-disclosure-presentation-wait`](reports/osc8-file-disclosure-presentation-wait.report.md) landed 2026-12-22 in #5965: Remove the tunnel_hint-only opt-out from disclosure::witnessed so OSC 8 hyperlink and file disclosures also wait for a presented frame, and update R-7RPY1, R-M5XPE, R-PZMVY, and R-E8249.
- [`ask-bar-covered-guard`](reports/ask-bar-covered-guard.report.md) landed 2026-12-22 in #5961: Prevent RenderedAsk's 400 ms guard and per-option visibility presentation from arming while non-live, inert, behind a focus-taking layer, in an inactive window, or hidden/parked, and update R-N40W8 and R-K1HWE.
- [`slash-pick-mouse-down-preserve`](reports/slash-pick-mouse-down-preserve.report.md) landed 2026-12-22 in #5957: Expose Layer::on_dismiss on Popover in layers.rs so only explicit Escape dismisses a slash pick, preserving picks across outside mouse-down switches, and update R-51AQN, R-P8XKC, and R-F8PMQ.
