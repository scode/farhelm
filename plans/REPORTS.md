# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`prompt-edit-position`](reports/prompt-edit-position.report.md) landed 2026-12-28 in #7172, #7173: Keep your place in a prompt.
- [`explain-stop-permissions`](reports/explain-stop-permissions.report.md) landed 2026-12-28 in #7174: Explain Stop and session permissions.
- [`modal-restart-save`](reports/modal-restart-save.report.md) landed 2026-12-28 in #7176: Keep the launcher still during Restart setup.
- [`session-jump-visibility`](reports/session-jump-visibility.report.md) landed 2026-12-28 in #7179: Check scrolling and explain how to reach the next session.
- [`safe-session-focus`](reports/safe-session-focus.report.md) landed 2026-12-28 in #7181: Return safely to unfinished answers.
- [`reuse-chat-formatting`](reports/reuse-chat-formatting.report.md) landed 2026-12-28 in #7180: Measure long chats while a reply is growing.
- [`copy-unavailable-drafts`](reports/copy-unavailable-drafts.report.md) landed 2026-12-28 in #7178: Copy unfinished messages while a host is offline.
- [`claude-host-proof`](reports/claude-host-proof.report.md) landed 2026-12-28 in #7184, #7192, #7193, #7194, #7195, #7196, #7197: Test direct Claude launch and recovery without a real account.
- [`folder-choice-feedback`](reports/folder-choice-feedback.report.md) landed 2026-12-28 in #7187, #7188: Ignore clicks on replaced Folder choices and explain folders skipped by Browse.
- [`import-waits-for-recipe-delete`](reports/import-waits-for-recipe-delete.report.md) landed 2026-12-29 in #7217: Make a configuration import wait until a recipe Delete has been answered.
- [`ignore-stray-clicks`](reports/ignore-stray-clicks.report.md) landed 2026-12-29 in #7224, #7227, #7229: Ignore clicks that land on a control that just changed, close two tabs with two clicks, and choose nothing in a marked-sessions menu that is closing.
- [`protect-dictated-speech`](reports/protect-dictated-speech.report.md) landed 2026-12-29 in #7218, #7219, #7220, #7221, #7222: Keep the last words of a recording, keep the shown recording under Discard, and warn when one can't be saved.
- [`credential-copy-cleanup`](reports/credential-copy-cleanup.report.md) landed 2026-12-29 in #7215, #7225, #7228: Don't leave copies of sign-ins and tokens behind after an interrupted upload, a failed export or a removal.
- [`chat-sessions-after-failures`](reports/chat-sessions-after-failures.report.md) landed 2026-12-29 in #7214, #7223: Don't lose a chat with unread output in a bulk Replace, or start a second agent when a create is repeated after a restore.
- [`keep-replace-warnings-visible`](reports/keep-replace-warnings-visible.report.md) landed 2026-12-29 in #7212, #7213, #7226, #7230: Keep what a Replace would lose in view while its question is answered, and name the session a Replace is about.
- [`prompt-setting-help`](reports/prompt-setting-help.report.md) landed 2026-12-29 in #7177, #7231, #7232, #7233: Choose Model, Effort and Permissions in the prompt strip and by command.
- [`highest-triage-spec-clarifications`](reports/highest-triage-spec-clarifications.report.md) landed 2026-12-29 in #7243, #7244, #7245, #7246, #7247, #7248, #7249, #7250, #7251, #7252: Record ten accepted triage edge cases and rationales in the specification.
- [`uninstall-manual-advice`](reports/uninstall-manual-advice.report.md) landed 2026-12-29 in #7239, #7242, #7255: Qualify Linux and Mac manual uninstall deletion advice and verify Antigravity's hook path is a real directory before naming it.
- [`save-template-recreated-original`](reports/save-template-recreated-original.report.md) landed 2026-12-29 in #7254: Detach an open template draft as a new template once its original disappears from the catalog.
- [`launcher-yolo-visible-before-enter`](reports/launcher-yolo-visible-before-enter.report.md) landed 2026-12-29 in #7240, #7259: Keep higher permission modes visible in the launcher's fixed footer and wait for presentation after any agent pick before Enter launches.
- [`stop-card-pinned-tab-summary`](reports/stop-card-pinned-tab-summary.report.md) landed 2026-12-29 in #7256: Pin a compact live tab-closing summary directly above the answer bar on agent Stop approval cards.
- [`held-click-consent-changes`](reports/held-click-consent-changes.report.md) landed 2026-12-29 in #7260, #7261, #7262, #7263: Ignore held mouse clicks across state changes on launcher Restart/Replace, session lifecycle controls, and Settings Custom agents Save again.
- [`resize-scrollback-surplus`](reports/resize-scrollback-surplus.report.md) landed 2026-12-29 in #7264, #7269: Stop blank-screen clears from evicting resize scrollback surplus and cap live resize surplus at 1,000,000 cells.
- [`ctrl-c-cancel-turn-commands`](reports/ctrl-c-cancel-turn-commands.report.md) landed 2026-12-29 in #7270: Keep Ctrl+C from cancelling a chat turn while a minimized blocking question still shows on screen.
- [`replace-readonly-prompt-box`](reports/replace-readonly-prompt-box.report.md) landed 2026-12-29 in #7253, #7258: Keep a chat session's prompt box read-only while Replace is in flight, timed out, or waiting on its inline YOLO confirmation.
- [`quit-tunnel-warning-timer`](reports/quit-tunnel-warning-timer.report.md) landed 2026-12-29 in #7265, #7266, #7267: Keep safe focus return when a card tunnel warning expires behind Quit, expires before its first paint, or uncovers a newly destructive control.
- [`rename-preserves-status-loss`](reports/rename-preserves-status-loss.report.md) landed 2026-12-29 in #7274: Preserve the permanent status-loss mark across late rename replies.
- [`trash-delete-all-snapshot`](reports/trash-delete-all-snapshot.report.md) landed 2026-12-29 in #7271: Bind Trash Delete all controls to their presented checkout batches.
- [`cross-project-sandbox-name`](reports/cross-project-sandbox-name.report.md) landed 2026-12-29 in #7277: Lengthen generated Tensorlake sandbox name suffixes from 4 to 12 hex characters.
- [`reboot-during-chat-catch-up`](reports/reboot-during-chat-catch-up.report.md) landed 2026-12-29 in #7272: Save queued chat messages for reboot recovery as soon as a reconnecting session receives them.
- [`idle-chat-stop-reject-message`](reports/idle-chat-stop-reject-message.report.md) landed 2026-12-29 in #7273: Reject incoming chat messages once Stop passes its idle check.
- [`voice-upload-in-prompt-history`](reports/voice-upload-in-prompt-history.report.md) landed 2026-12-29 in #7279: Keep a voice recording on the saved-recording bar when its owning draft moved into prompt history before upload finished.
- [`ime-cancel-upload-returned-clear`](reports/ime-cancel-upload-returned-clear.report.md) landed 2026-12-29 in #7280: Keep returned /clear messages literal when an upload finishes during IME composition.
- [`host-takeover-mid-clear-hold`](reports/host-takeover-mid-clear-hold.report.md) landed 2026-12-29 in #7283: Return /clear-held chat prompts as unsent drafts when another Farhelm installation takes over a host.
- [`mac-second-display-restore`](reports/mac-second-display-restore.report.md) landed 2026-12-29 in #7294, #7304: Restore the macOS window on the display where it was last left when connected, and keep a usable saved window size when only the display or position is unusable.
- [`session-list-nav-switcher`](reports/session-list-nav-switcher.report.md) landed 2026-12-29 in #7298, #7302, #7307: Reset session list scroll on filter or order changes, reveal launched sessions hidden by filters, support multi-word quick switcher search without hidden home-prefix matches, show menu group changes right away by ending the pointer hold, and label queued bulk Restart/Replace rows.
