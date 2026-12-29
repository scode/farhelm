# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 44bc83] `claude-conversation.md` — Use Claude Code in the Farhelm agent pane.
- [in-flight bcb333] `replace-readonly-prompt-box.md` — Keep a chat session's prompt box read-only while Replace is in flight, timed out, or waiting on its inline YOLO confirmation.
- [in-flight 75d89e] `launcher-yolo-visible-before-enter.md` — Keep higher permission modes visible in the launcher's fixed footer and wait for presentation after any agent pick before Enter launches.
- [in-flight 31080c] `stop-card-pinned-tab-summary.md` — Pin a compact live tab-closing summary directly above the answer bar on agent Stop approval cards.
- [landing c9802a] `highest-triage-spec-clarifications.md` — Record ten accepted triage edge cases and rationales in the specification.
- [complete] `uninstall-manual-advice.md` — Qualify Linux and Mac manual uninstall deletion advice and verify Antigravity's hook path is a real directory before naming it.
- [complete] `save-template-recreated-original.md` — Detach an open template draft as a new template once its original disappears from the catalog.
- [in-flight c51c46] `held-click-consent-changes.md` — Ignore held mouse clicks across state changes on launcher Restart/Replace, session lifecycle controls, and Settings Custom agents Save again.
- [in-flight 9b31a7] `quit-tunnel-warning-timer.md` — Keep safe focus return when a card tunnel warning expires behind Quit, expires before its first paint, or uncovers a newly destructive control.
- [in-flight 6def02] `resize-scrollback-surplus.md` — Stop blank-screen clears from evicting resize scrollback surplus and cap live resize surplus at 1,000,000 cells.
- [in-flight 1fdb1e] `ctrl-c-cancel-turn-commands.md` — Keep Ctrl+C from cancelling a chat turn while a minimized blocking question still shows on screen.
- [pending] `idle-chat-stop-reject-message.md` — Reject incoming chat messages once Stop passes its idle check.
- [pending] `rename-preserves-status-loss.md` — Preserve the permanent status-loss mark across late rename replies.
- [pending] `trash-delete-all-snapshot.md` — Bind Trash Delete all controls to their presented checkout batches.
- [pending] `cross-project-sandbox-name.md` — Lengthen generated Tensorlake sandbox name suffixes from 4 to 12 hex characters.
- [pending] `reboot-during-chat-catch-up.md` — Save queued chat messages for reboot recovery as soon as a reconnecting session receives them.
- [pending] `voice-upload-in-prompt-history.md` — Keep a voice recording on the saved-recording bar when its owning draft moved into prompt history before upload finished.
- [pending] `ime-cancel-upload-returned-clear.md` — Keep returned /clear messages literal when an upload finishes during IME composition.
- [pending] `host-takeover-mid-clear-hold.md` — Return /clear-held chat prompts as unsent drafts when another Farhelm installation takes over a host.
