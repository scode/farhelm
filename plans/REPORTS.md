# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`claude-conversation`](reports/claude-conversation.report.md) landed 2026-12-31 in #7241, #7257, #7268, #7275, #7281, #7282, #7284, #7285, #7286, #7287, #7288, #7289, #7291, #7292, #7295, #7313, #7316, #7319, #7323, #7327, #7332, #7335, #7341, #7345, #7348, #7353, #7355, #7356, #7357, #7359, #7360, #7361, #7362, #7366, #7368, #7370, #7378, #7382, #7384, #7386, #7389, #7392, #7394, #7400, #7402, #7405, #7408, #7412, #7414, #7417, #7419, #7420, #7423, #7426, #7429, #7436, #7439, #7441, #7442, #7444, #7445, #7446, #7449, #7451, #7454, #7482, #7483, #7484: Use Claude Code in the Farhelm agent pane.
- [`safe-return-to-chat-and-dictation`](reports/safe-return-to-chat-and-dictation.report.md) landed 2026-12-31 in #7496, #7500: Return safely from approvals and keep new dictation failures visible.
- [`clear-stale-recipe-messages`](reports/clear-stale-recipe-messages.report.md) landed 2026-12-31 in #7497: Clear obsolete recipe messages after import.
- [`verify-app-after-reboot`](reports/verify-app-after-reboot.report.md) landed 2026-12-31 in #7494: Check the Mac app after reboot before manual removal.
- [`show-setup-before-launch`](reports/show-setup-before-launch.report.md) landed 2026-12-31 in #7499: Show filled setups and tab changes before a separate launch.
- [`marked-session-clicks`](reports/marked-session-clicks.report.md) landed 2026-12-31 in #7498: Require a fresh click when marked session actions change.
- [`agent-prompt-path-and-retry`](reports/agent-prompt-path-and-retry.report.md) landed 2026-12-31 in #7495: Document local prompt files and retries after lost replies.
- [`settings-save-and-warning-feedback`](reports/settings-save-and-warning-feedback.report.md) landed 2026-12-31 in #7502: Keep credential delivery warnings visible and clarify Settings feedback.
- [`host-identity-and-retry-guidance`](reports/host-identity-and-retry-guidance.report.md) landed 2026-12-31 in #7501, #7504: Explain duplicate host IDs and pin the existing Retry schedule.
- [`launcher-validation-errors`](reports/launcher-validation-errors.report.md) landed 2026-12-31 in #7506, #7509, #7511: Trim pasted model IDs (including custom-agent hand-off), validate model syntax and OpenCode providers early, show exact Restart with command errors, and validate relative, empty, and ~user folders locally with plain wording.
- [`antigravity-restart-history`](reports/antigravity-restart-history.report.md) landed 2026-12-31 in #7514: Recover earlier Antigravity messages on Restart when Farhelm has no conversation to carry.
- [`transcript-text-selection`](reports/transcript-text-selection.report.md) landed 2026-12-31 in #7512: Select and copy text precisely in direct-agent replies and Markdown tables.
- [`rename-keeps-session-warnings`](reports/rename-keeps-session-warnings.report.md) landed 2026-12-31 in #7503: Keep lost status and permission warnings through Rename.
- [`cancelled-composition-and-literal-prompts`](reports/cancelled-composition-and-literal-prompts.report.md) landed 2026-12-31 in #7513: Keep returned and recalled messages literal after cancelling composition.
