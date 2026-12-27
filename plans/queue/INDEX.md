# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

Priority: direct-agent-codex expedited f9e85cb0b703d79c
- [in-flight 75fbd7] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`, `keep-typed-messages.md`, `slash-menu-keeps-the-pick.md`)
- [pending] `post-restore-recovery-follow-ups.md` — Post-restore unreadable past-launches recovery, verified chat reuse, Restart launch numbers, and OMP reporter wording. (after `keep-typed-messages.md`)
- [in-flight a5d77c] `restart-and-teardown-follow-ups.md` — Grok version isolation, Restart read-retry guard, macOS process CI tests, Linux sudo Delete order, Podman warnings, and agent ID labels.
- [pending] `enter-in-chat.md` — Keep Enter in chat from granting permission. (after `tab-to-answer.md`)
- [pending] `preserve-answer.md` — Keep focus on the answer being typed. (after `enter-in-chat.md`)
- [pending] `quit-drafts.md` — Ask before quitting with unfinished messages. (after `ended-drafts.md`, `failed-first-message.md`, `preserve-answer.md`)
- [pending] `confirm-stop-work.md` — Ask before stopping busy agents or live shells. (after `confirm-interrupted.md`)
- [pending] `permanent-refusals-and-missing-hosts.md` — Explain lasting terminal and chat refusals and point to Delete when a sandbox or container is gone. (after `terminal-lost-input-warnings.md`)
- [in-flight e7645e] `agent-command-guidance.md` — Clarify agent command help, restart guidance and checkout errors.
- [in-flight 2391d8] `container-sandbox-guidance.md` — Explain container and sandbox setup, deletion and Resume.
- [in-flight b95b97] `chat-and-file-guidance.md` — Clarify chat status, credential settings and file errors.
- [in-flight d8a091] `host-install-guidance.md` — Clarify host controls, installation and uninstall messages.
- [in-flight 1e7a3a] `launcher-labels.md` — Match launcher, template and accessibility labels to the controls.
- [in-flight 834228] `session-action-wording.md` — Explain notifications, prompt limits, approvals and session actions.
- [pending] `settings-terminal-guidance.md` — Clarify custom agent and file settings, terminal stalls and tunnel limits.
