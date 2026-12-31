# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [landing bdd721] `claude-conversation.md` — Use Claude Code in the Farhelm agent pane.
- [pending] `launcher-validation-errors.md` — Trim pasted model IDs (including custom-agent hand-off), validate model syntax and OpenCode providers early, show exact Restart with command errors, and validate relative, empty, and ~user folders locally with plain wording. (after `launcher-recents-and-waits.md`)
- [pending] `antigravity-restart-history.md` — Recover earlier Antigravity messages on Restart when Farhelm has no conversation to carry.
- [pending] `launcher-search-and-lists-polish.md` — Reopen focused Folder and Repository lists on click (and Repository on Up/Down), preserve launcher search and dropdown state across app switches, improve search empty reasons, recent-setup/agent/host matching, sandbox recipe hover sizes, and Host picker wrapping, and fix the managed-checkout guide's repository suggestions description. (after `launcher-validation-errors.md`)
- [pending] `launcher-form-and-confirm-copy.md` — Hold Restart with controls steady across model-settle clicks, keep applied custom model IDs editable in place, name and mark unsupported saved choices, explain locked custom-command YOLO and dim disabled radios, tailor Restart with conversation guidance with a Replace fallback, disable template rows with a reason while Save as template is open, use neutral setup-changed cancel copy, and match YOLO answer verbs to Start, Restart, or Replace. (after `launcher-validation-errors.md`, `template-dialog-polish.md`, `launcher-search-and-lists-polish.md`)
- [pending] `transcript-text-selection.md` — Select and copy text precisely in direct-agent replies and Markdown tables. (after `claude-conversation.md`)
- [in-flight 24c6eb] `safe-return-to-chat-and-dictation.md` — Return safely from approvals and keep new dictation failures visible.
- [in-flight 674534] `clear-stale-recipe-messages.md` — Clear obsolete recipe messages after import.
- [in-flight 186478] `verify-app-after-reboot.md` — Check the Mac app after reboot before manual removal.
- [in-flight d90086] `show-setup-before-launch.md` — Show filled setups and tab changes before a separate launch.
- [in-flight 92ad00] `marked-session-clicks.md` — Require a fresh click when marked session actions change.
- [in-flight 909b89] `rename-keeps-session-warnings.md` — Keep lost status and permission warnings through Rename.
- [pending] `cancelled-composition-and-literal-prompts.md` — Keep returned and recalled messages literal after cancelling composition.
- [in-flight 4c93c1] `host-identity-and-retry-guidance.md` — Explain duplicate host IDs and pin the existing Retry schedule.
- [complete] `agent-prompt-path-and-retry.md` — Document local prompt files and retries after lost replies.
- [in-flight 1dccb0] `settings-save-and-warning-feedback.md` — Keep credential delivery warnings visible and clarify Settings feedback.
