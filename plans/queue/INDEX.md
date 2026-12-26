# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [pending] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`, `keep-typed-messages.md`, `slash-menu-keeps-the-pick.md`)
- [landing ee6eea] `keep-typed-messages.md` — Give every message in the Farhelm interface one recorded fate on its host, and bring back under Up each one the agent never got. (after `stop-first-then-clear.md`, `failed-restart-keeps-conversation.md`, `keep-dictated-speech.md`)
- [pending] `slash-menu-keeps-the-pick.md` — Rebuild the slash menu of the Farhelm interface so that Enter runs the command that was picked. (after `keep-typed-messages.md`, `menus-act-on-what-you-chose.md`, `approvals-show-hidden-text.md`)
- [pending] `returned-prompt-missing-file-row.md` — Put returned-prompt missing-file reminders on their own unclamped row above the editor and hide the Up recall hint while a question form is open. (after `keep-typed-messages.md`)
- [pending] `recent-agent-views.md` — Keep the five most recently visited Farhelm conversations attached so switching back skips replay. (after `keep-typed-messages.md`)
- [in-flight a0afc8] `host-setup-update-and-uninstall-follow-ups.md` — Host setup, update, uninstall, and logout-warning follow-ups.
- [in-flight c50bda] `ignore-remote-shell-startup-banners.md` — Ignore ordinary remote shell startup banners and explain remaining startup noise cleanly.
- [complete] `credential-delivery-follow-ups.md` — Credential delivery isolation, cleanup retries, SSH sweep, and error wording.
- [in-flight 8bdbaf] `tensorlake-snapshot-and-setup-follow-ups.md` — Tensorlake snapshot deletion coordination, recipe read narrowing, and unfinished sandbox wording.
- [in-flight 8eceb4] `container-host-and-lifecycle-follow-ups.md` — Container host identity, template disabling, deletion guards, and build status follow-ups.
- [complete] `tailscale-short-name-scoping.md` — Scope short Tailscale host names to your own tailnet and guide unmatched-name fixes.
- [in-flight 0377b5] `config-transfer-follow-ups.md` — Config export/import quit cleanup, identity-conflict refusal persistence, and Settings card outcomes.
- [in-flight 3557c7] `file-transfer-errors-and-banners.md` — File download/upload errors, neutral completion banner, upload strip controls, and remote copy notices.
- [pending] `active-downloads-list.md` — Compact active-downloads list with progress, Cancel, and unseen finished results. (after `file-transfer-errors-and-banners.md`)
- [pending] `background-file-uploads.md` — Let ordinary file uploads finish across session switches.
- [in-flight bfbebd] `template-validation-and-stacking.md` — Unified template save-time validation, resume-only YOLO answers, and stacking safety.
- [in-flight 97c7cf] `atomic-template-rename.md` — Make template renames a single atomic operation on the helm.
- [pending] `launcher-and-template-form-polish.md` — Launcher name escaping, Save as template guards, permission-reset banner, and template form notices.
- [pending] `dictation-kept-recording-follow-ups.md` — Kept dictation recording mic-menu, double-click, missing-audio, Quit deletion, and Continue-cancel follow-ups.
- [pending] `delete-trash-and-bell-notices.md` — Persist Delete/Replace and sandbox notices in Notifications, Checkout Trash real errors, slow-delete notice, and bell Copy ID.
- [pending] `late-action-bell-notifications.md` — Report late failures and unconfirmed outcomes of Stop, Restart, Rename, and session creation in Notifications. (after `delete-trash-and-bell-notices.md`)
- [pending] `approval-card-focus-and-shortcut.md` — Approval-card focus continuity, safe return to dialogs, global focus shortcut, and heading/refusal cleanups.
- [pending] `sidebar-width-drag-and-read-state.md` — Narrow-window sidebar clamping, steady Shift-drag header, optimistic open-session read, and narrow click guards.
- [pending] `menu-escape-focus-and-waiting-forms.md` — Safe focus when Keep sessions running hides, post-menu Escape/Enter guard, and waiting launch form clarity.
- [pending] `bulk-action-prompts-and-marks.md` — Bulk confirmation wording, skipped-row marks, lost-status Replace prompts, and sandbox/container bulk Delete titles.
- [pending] `chat-reconnect-and-reload-warnings.md` — Persistent reconnect-cutoff notes, preserved Restart reload warnings, and unavailable Reconnect now state. (after `keep-typed-messages.md`, `returned-prompt-missing-file-row.md`)
- [pending] `chat-restart-and-helper-cleanup.md` — Chat Restart unsaved/unreadable conversation ID refusals, history-read wording, and launch-helper cleanup gaps. (after `keep-typed-messages.md`)
- [pending] `chat-malformed-requests-and-transcript.md` — Invalid chat permission choices, ID-after-body damaged requests, tilde code fences, and truthful overtaken turns.
- [pending] `chat-shortened-file-edits.md` — Improve shortened file edits in the chat view: room sharing, omitted-part counts, around-difference excerpts, and real pre-cut totals.
- [pending] `session-activity-and-status-follow-ups.md` — Post-resize activity input clear, Restart age/read/chime preservation, away-death and turn-start timestamps, and agent-host wording. (after `keep-typed-messages.md`)
- [pending] `close-and-delete-frozen-shell-tabs.md` — Let confirmed ended-session Delete and tab Close end verified frozen shell tabs directly.
- [pending] `shell-tab-numbers-guard-and-wording.md` — Stable shell tab numbers, post-exit close prompt, and tab-close/recovery-card/tooltip wording.
- [pending] `durable-launch-records-and-force-delete.md` — Write launch and tab records durably per host boot and add a warned force-delete override for stuck sessions.
- [pending] `post-restore-recovery-follow-ups.md` — Post-restore unreadable past-launches recovery, verified chat reuse, Restart launch numbers, and OMP reporter wording. (after `keep-typed-messages.md`)
- [pending] `restart-and-teardown-follow-ups.md` — Grok version isolation, Restart read-retry guard, macOS process CI tests, Linux sudo Delete order, Podman warnings, and agent ID labels.
- [pending] `ready-checkout-and-cache-follow-ups.md` — Background deletion of declined ready checkouts, daily cached-clone cleanup with Settings controls, and cache maintenance on failure.
