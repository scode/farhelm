# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`launcher-form-and-confirm-copy`](reports/launcher-form-and-confirm-copy.report.md) landed 2026-12-31 in #7518, #7519, #7520: Hold Restart with controls steady across model-settle clicks, keep applied custom model IDs editable in place, name and mark unsupported saved choices, explain locked custom-command YOLO and dim disabled radios, tailor Restart with conversation guidance with a Replace fallback, disable template rows with a reason while Save as template is open, use neutral setup-changed cancel copy, and match YOLO answer verbs to Start, Restart, or Replace.
- [`disable-starting-marked-restart`](reports/disable-starting-marked-restart.report.md) landed 2026-12-31 in #7529: Disable marked Restart/Replace while every eligible marked session is already starting
- [`sleeping-host-yolo-answers`](reports/sleeping-host-yolo-answers.report.md) landed 2026-12-31 in #7531: Stop unseen sleeping-host wakes in YOLO Restart with…/Replace with… and let waiting-template Guarded clicks switch cleanly
- [`credential-save-and-close-guards`](reports/credential-save-and-close-guards.report.md) landed 2026-12-31 in #7530, #7535: Disable blank credential replacements, keep and name delivery warnings, and guard editor Saves during Settings save loops
- [`duplicate-host-refusal-lookup`](reports/duplicate-host-refusal-lookup.report.md) landed 2026-12-31 in #7532, #7536: Look up current Farhelm ID holder and render visibly-escaped IDs on Uninstall, session/checkout-cache, and container refusals
- [`context-after-compact`](reports/context-after-compact.report.md) landed 2027-01-01 in #7537, #7538, #7541: Show fresh context after manual compaction in direct Claude Code and Codex sessions.
