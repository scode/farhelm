# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [complete] `drop-settled-findings.md` — Remove the 197 review findings the maintainer dropped, in one PR, with no change to the app.
- [held] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`)
- [in-flight e1fd78] `menus-act-on-what-you-chose.md` — Close a sidebar menu when its items change, act only on sessions still marked, and keep a waiting Replace with… form for its own session.
- [pending] `card-presses-hit-their-target.md` — Pause approval answers whenever they move, keep focus off Delete after an answer, and stop a screen reader's press from hitting whatever covers a button. (after `approvals-show-hidden-text.md`)
- [in-flight 3fa998] `chat-answers-match-the-screen.md` — Count permission answers and `/clear` in the Farhelm interface only for what was on screen, across reconnects and older saved sessions. (after `direct-agent-viewport-rendering.md`)
- [landing c8cdfe] `approvals-show-hidden-text.md` — Make approvals say how much text is out of view, name a first message, and show invisible characters and right-to-left text.
- [complete] `warnings-name-the-loss.md` — Name the full consequence in the questions for sandbox deletion, settings import, environment deletion and offline uninstall.
- [in-flight 81fa65] `warn-sessions-end-at-logout.md` — Say when a Linux host may end sessions at logout, and offer to turn that off on a container host.
- [pending] `always-ask-before-hidden-loss.md` — Ask before Replace, closing a tab or deleting a credential destroys something, also with confirmations skipped. (after `menus-act-on-what-you-chose.md`)
- [in-flight e5111c] `keep-dictated-speech.md` — Keep a voice recording on the computer until it is delivered or discarded, through a lost microphone, an ended agent, a failed upload, a switch or a quit. (after `direct-agent-viewport-rendering.md`)
- [held] `keep-typed-messages.md` — Bring back under Up every message an agent in the Farhelm interface never read, and keep a set-aside draft across session switches. (after `chat-answers-match-the-screen.md`, `failed-restart-keeps-conversation.md`)
- [in-flight 994aba] `failed-restart-keeps-conversation.md` — Keep the conversation in the Farhelm interface when a Restart fails, and refuse a bulk Replace that would lose an unsaved one.
- [complete] `removed-credentials-stay-removed.md` — Make sure that withdrawn credentials leave their hosts, also after interrupted deliveries and take-overs, and clean up copies already left behind.
- [in-flight 318939] `trust-stays-with-its-machine.md` — Keep trust, remembered commands and host names with the machine they were given to.
- [in-flight 3ec710] `deletes-spare-what-you-use.md` — Keep nested archives, nested checkouts and recipe base snapshots when something around them is deleted.
- [in-flight fae338] `restored-backup-keeps-newer-work.md` — After an older supervisor database is restored, keep newer attachments and recognize agents that still run from a later Restart.
- [held] `accept-six-edge-cases.md` — Record six accepted edge cases in the rules, with no change in behavior.
- [pending] `direct-approvals-show-the-action.md` — Show an agent's whole request or cancel it, and refuse wrong conversations and unconfirmed settings in the Farhelm interface. (after `chat-answers-match-the-screen.md`)
- [pending] `direct-history-survives-restart.md` — Keep conversations, warnings and messages in the Farhelm interface through restarts, updates, lost connections and slow links. (after `failed-restart-keeps-conversation.md`)
- [pending] `restart-finds-the-conversation.md` — Bring back the right conversation on Restart, and say so when a new Claude conversation has to start.
- [pending] `approval-cards-tell-everything.md` — Make approval cards name the checkout, the fresh start and any refusal, and keep the keyboard on a request you open. (after `approvals-show-hidden-text.md`, `card-presses-hit-their-target.md`)
- [pending] `bulk-actions-cover-what-you-see.md` — Make actions on several sessions cover every session you confirmed, and say so when one is skipped or refused. (after `always-ask-before-hidden-loss.md`)
- [pending] `deletes-finish-or-say-why.md` — Let a confirmed Delete finish past hung tabs and sandbox launches, and report late failures and everything left behind.
- [pending] `sandbox-setup-recovers.md` — Let an interrupted Tensorlake sandbox setup be run again after a restart, with messages and questions that are true.
- [pending] `replaced-key-keeps-sandboxes.md` — Keep track of every cloud sandbox through API key changes and failed checks, and correct advice that can't work. (after `deletes-spare-what-you-use.md`, `sandbox-setup-recovers.md`)
- [pending] `containers-leave-nothing-behind.md` — Let users forget a container host that is gone or give it a new address, and fix wrong or missing container and image messages.
- [pending] `host-updates-land-safely.md` — Keep host updates from downgrading a stopped host, undoing a failed uninstall or reporting a success that didn't happen.
- [pending] `launch-answers-tell-the-truth.md` — Make a launch use the model and template chosen last, and say truthfully when it fails, is dropped or may still start. (after `menus-act-on-what-you-chose.md`)
- [pending] `folders-stay-with-their-machine.md` — Keep a launcher folder tied to the machine it came from, restore it after a new environment, and refuse unusable templates.
- [pending] `tab-closes-ask-and-report.md` — Keep terminal tabs usable beside the recovery card, ask once before closing one, and always show why a close failed. (after `always-ask-before-hidden-loss.md`)
- [pending] `files-arrive-whole.md` — Finish downloads after a session switch, and make every failed or withheld upload say truthfully what happened to the file.
