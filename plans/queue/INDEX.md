# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

Priority: direct-agent-codex expedited 610eb5866f76528b
- [pending] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`, `keep-typed-messages.md`, `slash-menu-keeps-the-pick.md`)
- [pending] `chat-reconnect-and-reload-warnings.md` — Persistent reconnect-cutoff notes, preserved Restart reload warnings, and unavailable Reconnect now state. (after `keep-typed-messages.md`, `returned-prompt-missing-file-row.md`)
- [pending] `shell-tab-numbers-guard-and-wording.md` — Stable shell tab numbers, post-exit close prompt, and tab-close/recovery-card/tooltip wording.
- [pending] `durable-launch-records-and-force-delete.md` — Write launch and tab records durably per host boot and add a warned force-delete override for stuck sessions.
- [pending] `post-restore-recovery-follow-ups.md` — Post-restore unreadable past-launches recovery, verified chat reuse, Restart launch numbers, and OMP reporter wording. (after `keep-typed-messages.md`)
- [pending] `restart-and-teardown-follow-ups.md` — Grok version isolation, Restart read-retry guard, macOS process CI tests, Linux sudo Delete order, Podman warnings, and agent ID labels.
- [landing f9bf54] `template-mode-help.md` — Explain what leaving Approvals unchecked does. (after `fresh-template-base.md`)
- [complete] `shared-job-lifetime.md` — Explain when closing a session can end shared programs. (after `tab-job-lifetime.md`)
- [pending] `recover-waiting.md` — Recover waiting messages after a host reboot.
- [complete] `confirm-batch-replace.md` — Name sessions that Restart/Replace will replace. (after `restart-jobs.md`)
- [pending] `ended-drafts.md` — Keep drafts accessible after an agent exits. (after `confirm-batch-replace.md`, `replace-history.md`)
- [pending] `failed-first-message.md` — Recover the first message after a failed start. (after `recover-waiting.md`)
- [pending] `tab-to-answer.md` — Use Tab to move from chat to answers. (after `recover-waiting.md`)
- [pending] `enter-in-chat.md` — Keep Enter in chat from granting permission. (after `tab-to-answer.md`)
- [pending] `preserve-answer.md` — Keep focus on the answer being typed. (after `enter-in-chat.md`)
- [pending] `quit-drafts.md` — Ask before quitting with unfinished messages. (after `ended-drafts.md`, `failed-first-message.md`, `preserve-answer.md`)
- [complete] `visible-template-undo.md` — Keep Undo visible after template deletion. (after `confirm-old-template.md`)
- [complete] `uninstall-retained-keys.md` — Explain which keys stay on the host. (after `uninstall-local-loss.md`)
- [complete] `temporary-input.md` — Specify that prompt attachments are temporary. (after `voice-send.md`)
- [pending] `attachment-lifetime.md` — Specify when temporary attachments go away. (after `temporary-input.md`)
- [complete] `mac-tab-away.md` — Move away from Delete with Tab on Mac. (after `confirm-trash-row.md`)
- [pending] `mac-activation.md` — Use the first Mac click only to activate Farhelm. (after `mac-tab-away.md`)
- [complete] `busy-template-keys.md` — Keep shortcut typing out of chat during launch. (after `fresh-template-base.md`)
- [pending] `invalid-template-keys.md` — Keep template entry open after an unexpected key. (after `busy-template-keys.md`)
- [pending] `confirm-retry-replace.md` — Ask again when retrying would replace a session. (after `ended-drafts.md`)
- [pending] `confirm-interrupted.md` — Ask before deleting interrupted sessions. (after `delete-jobs.md`, `ended-drafts.md`)
- [pending] `confirm-stop-work.md` — Ask before stopping busy agents or live shells. (after `confirm-interrupted.md`)
- [pending] `sandbox-reconnect.md` — Recheck deletion after a sandbox reconnects. (after `confirm-interrupted.md`)
- [complete] `resize-history.md` — Keep terminal history when resizing.
- [pending] `preserve-final-screen.md` — Keep the last screen after an agent crashes. (after `resize-history.md`)
- [complete] `hold-yolo-to-checkout.md` — Check the original checkout folder before saving launch approval and again before launching.
- [complete] `invisible-chars-and-undo.md` — Keep edited wrapper prefixes editable and preserve Undo when pasting invisible characters.
- [complete] `ssh-signin-service-wait.md` — Give the host service 30 seconds to connect after prompted SSH sign-in finishes.
- [complete] `hooks-quiet-after-uninstall.md` — Keep Grok and Antigravity hooks quiet when Farhelm is gone.
- [pending] `terminal-lost-input-warnings.md` — Keep input-loss warnings after reconnect and refuse terminal pastes over 8 MiB before sending. (after `chat-reconnect-and-reload-warnings.md`)
- [pending] `permanent-refusals-and-missing-hosts.md` — Explain lasting terminal and chat refusals and point to Delete when a sandbox or container is gone. (after `terminal-lost-input-warnings.md`)
- [complete] `startup-duplicate-and-version-recovery.md` — Open the app for a duplicate local host and explain how to recover from incompatible versions without rebooting.
- [complete] `mac-moved-app-and-retry-schedule.md` — Warn when a moved Mac app cannot update and keep retrying busy installs every minute through clock changes.
- [complete] `mac-release-test-evidence.md` — Check Mac update and relaunch evidence, judge zoom consistently and show which component timed out.
- [complete] `recipe-delete-keeps-snapshots.md` — Keep usable Tensorlake snapshots on Cancel and restore survivors after failed recipe deletion.
- [complete] `slow-host-remove-and-forget.md` — Show neutral progress and the matching late result for SSH Remove and confirmed Forget in Hosts.
- [complete] `chat-restart-missing-folder-test.md` — Test that Restart refused for a missing or repointed folder keeps the original chat agent connected.
- [complete] `mac-dictation-activation-modifiers.md` — Ignore modifiers held on Mac activation until released and pressed again for dictation.
- [pending] `uncertain-launch-and-restart-notices.md` — Warn when Restart may have succeeded or an unconfirmed environment launch also fails cleanup. (after `late-action-bell-notifications.md`)
- [complete] `delete-empty-tensorlake-without-key.md` — Let Delete remove a failed Tensorlake entry without a key when no sandbox ID or creation request is recorded, and warn about possible leftovers.
