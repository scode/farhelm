# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 98fc47] `direct-agent-viewport-rendering.md` — Limit Farhelm-interface transcript and table rendering to rows in reach while preserving offscreen accessibility, keyboard access, selection, copying, and scroll position. (after `direct-agent-adaptive-table-widths.md`, `direct-agent-compact-prompt.md`)
- [held] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`)
- [landing 0279f4] `held-keys-stay-put.md` — Stop the repeats of a held key, and a quick second Enter after Send, from typing into an agent or answering a request.
- [complete] `questions-need-a-fresh-click.md` — Make a question count only a separate click on words that were on screen, and a settings switch only a click on the value shown.
- [in-flight e1fd78] `menus-act-on-what-you-chose.md` — Close a sidebar menu when its items change, act only on sessions still marked, and keep a waiting Replace with… form for its own session.
- [pending] `card-presses-hit-their-target.md` — Pause approval answers whenever they move, keep focus off Delete after an answer, and stop a screen reader's press from hitting whatever covers a button. (after `approvals-show-hidden-text.md`)
- [pending] `chat-answers-match-the-screen.md` — Count permission answers and `/clear` in the Farhelm interface only for what was on screen, across reconnects and older saved sessions. (after `direct-agent-viewport-rendering.md`)
- [in-flight c46a1a] `approvals-show-hidden-text.md` — Make approvals say how much text is out of view, name a first message, and show invisible characters and right-to-left text.
- [in-flight b2e15f] `warnings-name-the-loss.md` — Name the full consequence in the questions for sandbox deletion, settings import, environment deletion and offline uninstall.
- [in-flight c17acf] `warn-sessions-end-at-logout.md` — Say when a Linux host may end sessions at logout, and offer to turn that off on a container host.
- [pending] `always-ask-before-hidden-loss.md` — Ask before Replace, closing a tab or deleting a credential destroys something, also with confirmations skipped. (after `menus-act-on-what-you-chose.md`)
- [pending] `keep-dictated-speech.md` — Keep a voice recording on the computer until it is delivered or discarded, through a lost microphone, an ended agent, a failed upload, a switch or a quit. (after `direct-agent-viewport-rendering.md`)
- [held] `keep-typed-messages.md` — Bring back under Up every message an agent in the Farhelm interface never read, and keep a set-aside draft across session switches. (after `chat-answers-match-the-screen.md`, `failed-restart-keeps-conversation.md`)
- [in-flight 994aba] `failed-restart-keeps-conversation.md` — Keep the conversation in the Farhelm interface when a Restart fails, and refuse a bulk Replace that would lose an unsaved one.
- [in-flight bc64de] `removed-credentials-stay-removed.md` — Make sure that withdrawn credentials leave their hosts, also after interrupted deliveries and take-overs, and clean up copies already left behind.
- [in-flight 640fa9] `trust-stays-with-its-machine.md` — Keep trust, remembered commands and host names with the machine they were given to.
- [pending] `paste-flags-and-proxy-secrets.md` — Strip a paste's hidden interrupt characters, refuse a Claude settings flag Farhelm would override, and mask every proxy password.
- [pending] `deletes-spare-what-you-use.md` — Keep nested archives, nested checkouts and recipe base snapshots when something around them is deleted.
- [pending] `restored-backup-keeps-newer-work.md` — After an older supervisor database is restored, keep newer attachments and recognize agents that still run from a later Restart.
- [held] `accept-six-edge-cases.md` — Record six accepted edge cases in the rules, with no change in behavior.
