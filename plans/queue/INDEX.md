# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [pending] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`, `keep-typed-messages.md`, `slash-menu-keeps-the-pick.md`)
- [pending] `keep-typed-messages.md` — Give every message in the Farhelm interface one recorded fate on its host, and bring back under Up each one the agent never got. (after `stop-first-then-clear.md`, `failed-restart-keeps-conversation.md`, `keep-dictated-speech.md`)
- [landing 5dbb0f] `accept-six-edge-cases.md` — Record four accepted edge cases in the rules, with no change in behavior.
- [complete] `tests-gui-sessions.md` — Repair or add seven checks of the session list, the unreachable-host card, dictation, focus and file links. (after `keep-dictated-speech.md`, `host-settings-keep-edits.md`, `session-pane-cards-offer-help.md`)
- [complete] `stop-first-then-clear.md` — Let Escape always stop an agent in the Farhelm interface, and make `/clear` refuse on a busy one instead of discarding messages. (after `chat-answers-match-the-screen.md`)
- [pending] `slash-menu-keeps-the-pick.md` — Rebuild the slash menu of the Farhelm interface so that Enter runs the command that was picked. (after `keep-typed-messages.md`, `menus-act-on-what-you-chose.md`, `approvals-show-hidden-text.md`)
- [complete] `direct-agent-reply-spacing.md` — Keep each reply’s bullet and age beside its first line in the Farhelm interface.
- [complete] `direct-agent-usage.md` — Show reported context usage beside the prompt in Antigravity (Farhelm).
- [complete] `form-multiline-defaults.md` — Allow ordinary line breaks in multi-line suggested defaults for Antigravity question forms while keeping unsafe characters and formatted-field line breaks rejected.
- [complete] `provisioning-tests-need-binary.md` — Move the three real host install, update and uninstall tests to the `farhelm` crate so Cargo always builds a fresh binary and they never silently skip.
- [complete] `dim-blocked-question-actions.md` — Dim blocked Antigravity question-form action buttons, brighten them after the safety pause, explain open approval dialogs, and share the guard with permission requests.
- [complete] `file-link-refusal-advice.md` — Give closed-preview file-link click refusals accurate hover-again advice and preserve repeat-click explanations in terminals and conversations.
- [pending] `returned-prompt-missing-file-row.md` — Put returned-prompt missing-file reminders on their own unclamped row above the editor and hide the Up recall hint while a question form is open. (after `keep-typed-messages.md`)
- [complete] `failed-agent-delete-replace-words.md` — Stop claiming a failed Antigravity (Farhelm) agent "has ended" in Delete and Replace confirmation prompts.
- [in-flight bd59bc] `launcher-focus-and-custom-id.md` — Return launcher focus to a safe non-billing control when a Settings button disappears, and carry the required custom agent ID into Add custom agent for Restart with….
- [in-flight d7d60a] `claude-settings-flag-clash.md` — Skip Farhelm's `--settings` injection at spawn (with a notification) when a declared-Claude command or pre-reservation stored Claude launch passes `--settings`, add UI hints and silent-hook advice, and record the verified Claude 2.1.358 probe.
- [in-flight f66cd1] `question-box-scroll-cursor.md` — Keep the active typing line in view smoothly as growing text boxes wrap inside focus scroll regions, and reveal single-line fields on edit too.
- [in-flight e505fc] `bulk-delete-fixed-warnings.md` — Pin a fixed warning band above the scrolling list in bulk Delete and bulk Stop for permanent environment loss, running sessions, and open tabs, and start bulk Delete on Cancel whenever any sandbox or container session is included.
