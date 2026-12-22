# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`recipe-maintenance`](reports/recipe-maintenance.report.md) landed 2026-12-22 in #5917, #5920, #5921: Maintain saved recipes.
- [`plain-replace-yolo-presentation-wait`](reports/plain-replace-yolo-presentation-wait.report.md) landed 2026-12-22 in #5939: Require plain Replace's inline YOLO confirmation to wait for a presented frame before accepting non-Cancel answers.
- [`async-bulk-env-presentation-wait`](reports/async-bulk-env-presentation-wait.report.md) landed 2026-12-22 in #5937: Start async bulk Suspend / Stop and suspend prompts on Cancel and ignore Confirm until presented.
- [`async-stop-suspend-presentation-wait`](reports/async-stop-suspend-presentation-wait.report.md) landed 2026-12-22 in #5938: Start async single-session Stop/Suspend prompts on Cancel and require presentation before confirming on both session and host Suspend prompts.
- [`refused-fallible-prompt-presentation-wait`](reports/refused-fallible-prompt-presentation-wait.report.md) landed 2026-12-22 in #5941: Require a presented frame showing a fallible prompt's refusal before re-armed non-Cancel answers act, while keeping Cancel and Escape immediate.
- [`restart-with-presentation-guards`](reports/restart-with-presentation-guards.report.md) landed 2026-12-22 in #5942: Gate Restart With availability, template-application revisions, and hook-question withdrawal on presentation alongside Replace With.
- [`skip-confirmations-help-single`](reports/skip-confirmations-help-single.report.md) landed 2026-12-22 in #5943: Restore the word 'single' in skip_session_confirmations_help so Settings accurately states that deleting a single session with open terminal tabs still asks.
- [`settings-consent-switches-presentation`](reports/settings-consent-switches-presentation.report.md) landed 2026-12-22 in #5944: Add ActionFrame presentation guards across Tensorlake, Choices, Checkouts, and Terminal Settings switches via Configured::consent_switch and a settings-local helper.
- [`replace-with-failed-run-pin`](reports/replace-with-failed-run-pin.report.md) landed 2026-12-22 in #5945: Pin any captured non-ended direct-agent failed_run across live source refreshes once Replace With enters an inline YOLO or hook-setup confirmation.
- [`agent-trust-scope-disclosure`](reports/agent-trust-scope-disclosure.report.md) landed 2026-12-22 in #5946: Rewrite TRUST_LAUNCHES in Settings to accurately state folder-trust launch and host scope, pin those disclosure requirements in CONTRACT/launch-agent-options.md, and map settings.md in website/CONTRACT.md.
