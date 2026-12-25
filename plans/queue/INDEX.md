# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [held] `direct-agent-codex.md` — Add experimental Codex (Farhelm) using the host's existing sign-in, with steering, explicit Queue, supported decisions, pinned subagents, recovery, atomic `/clear`, and Restart, exposed after launch and recovery checks pass. (after `direct-agent-viewport-rendering.md`, `keep-typed-messages.md`, `slash-menu-keeps-the-pick.md`)
- [held] `keep-typed-messages.md` — Give every message in the Farhelm interface one recorded fate on its host, and bring back under Up each one the agent never got. (after `stop-first-then-clear.md`, `failed-restart-keeps-conversation.md`, `keep-dictated-speech.md`)
- [held] `accept-six-edge-cases.md` — Record four accepted edge cases in the rules, with no change in behavior.
- [complete] `launcher-lists-stay-steady.md` — Keep clicks, Enter and highlights in the launcher's side column and the switcher on the row you chose, and explain refused rows. (after `launch-answers-tell-the-truth.md`)
- [in-flight 5c9681] `tests-supervisor-stops.md` — Make the tests of uploads, Delete, cleanup and conversation reports on a host catch the mistakes they are named after. (after `restored-backup-keeps-newer-work.md`, `tests-supervisor-sessions.md`)
- [complete] `tests-helm-connections.md` — Make twelve tests of the app's and hosts' connections catch the faults they were written for. (after `config-transfer-is-safe.md`, `ssh-sign-in-completes.md`, `containers-leave-nothing-behind.md`)
- [landing 6ef00e] `voice-stops-and-sends.md` — Make dictation do what the screen says when a key joins, the agent ends, you clear a chat, or the mic won't close. (after `keep-dictated-speech.md`)
- [complete] `keyboards-type-their-letters.md` — Make accent keys, Compose, Alt and Ctrl shortcuts, dictation keys and input methods work on every keyboard layout.
- [complete] `terminal-scrolls-and-draws.md` — Make terminal scrolling, redrawing and deleting correct, and let wrapped Hebrew and Arabic text read from top to bottom.
- [complete] `tests-real-agents.md` — Make the opt-in checks against real agents report what happened, and stop them typing into vendor questions.
- [complete] `tests-installer-and-app.md` — Repair nine tests of app updates, the installer, uninstall and What's new, with no change to the app.
- [complete] `tests-host-setup.md` — Recheck a Linux host before a confirmed setup or Update, and repair tests of host setup, Update and Uninstall.
- [complete] `tests-gui-hosts-and-settings.md` — Close Trash's Delete all question once everything it names is gone, and make ten tests of hosts and settings check what they claim.
- [complete] `tests-launcher-and-templates.md` — Keep a quick launch's suggested name selected when the session is renamed, and repair launcher and template tests.
- [complete] `tests-helm-store.md` — Repair twelve tests for saved hosts, settings import, containers and sandboxes that miss the faults they are meant to catch.
- [complete] `settings-pages-keep-edits.md` — Clear stale messages in Settings, make Discard final, and leave you where you are when a page's save is refused.
- [complete] `host-setup-questions-hold.md` — Make host questions, menus and Retry do what they showed, and report refused host work in a notice when Hosts is closed. (after `menus-act-on-what-you-chose.md`)
- [complete] `terminal-links-open-whole.md` — Open printed web addresses and file paths whole, and make a click in the terminal do only one thing.
- [in-flight 544df8] `launcher-environments-explain.md` — Make the launcher explain failed saves and unavailable recipes, ignore outdated presses, and find sessions by "local".
- [in-flight 477ea4] `recipes-and-containers-settings.md` — Show the current state of recipe builds, leftover containers and failed deletions, and guard paid build buttons. (after `host-commands-do-not-wait.md`, `containers-leave-nothing-behind.md`)
- [in-flight aa9039] `session-pane-cards-offer-help.md` — Show the action that helps on session cards and questions, and make small sidebar controls do what they say.
- [complete] `menus-and-help-stay-clear.md` — Keep hover help off open menus, open links near the window's edge at fractional scaling, and correct small texts.
- [pending] `tests-gui-sessions.md` — Repair or add seven checks of the session list, the unreachable-host card, dictation, focus and file links. (after `keep-dictated-speech.md`, `host-settings-keep-edits.md`, `session-pane-cards-offer-help.md`)
- [complete] `tests-direct-agent.md` — Refuse a late permission request whose command Farhelm no longer knows, count cut bytes correctly, and repair six tests. (after `direct-approvals-show-the-action.md`)
- [in-flight b51e1e] `screen-readers-hear-changes.md` — Announce warnings, failures and progress to screen readers, make questions readable, and say why Sign in has to wait.
- [complete] `rules-terminal-and-agents.md` — Correct thirty wrong or contradicting rule texts about terminals, uploads, Settings and agents; the app doesn't change.
- [in-flight 4c3357] `screen-readers-reach-controls.md` — Make long messages, notification lists, menus and unavailable controls work by keyboard and screen reader.
- [complete] `rules-hosts-and-app.md` — Make the rules for hosts, sandboxes, the Mac app and dictation say what Farhelm really does, with no change in the app. (after `hosts-reconnect-with-reasons.md`, `ssh-sign-in-completes.md`)
- [complete] `rules-sessions-and-launching.md` — Correct the rules for launching, restarting, deleting and listing sessions to match the app, and accept five gaps. (after `folders-stay-with-their-machine.md`)
- [in-flight a32038] `launcher-finds-agents-and-models.md` — Make launcher search find the agent, model or folder you typed, keep typed model text, and never drop a launch without a word. (after `launch-answers-tell-the-truth.md`)
- [in-flight c64494] `trash-counts-and-warnings.md` — Keep Trash usable while a host frees space, and make its count, help and warnings say what is really going on.
- [pending] `rules-reach-their-code.md` — Show everyone who changes Farhelm all the written rules for the code they touch, with no change to the app.
- [pending] `stop-first-then-clear.md` — Let Escape always stop an agent in the Farhelm interface, and make `/clear` refuse on a busy one instead of discarding messages. (after `chat-answers-match-the-screen.md`)
- [pending] `slash-menu-keeps-the-pick.md` — Rebuild the slash menu of the Farhelm interface so that Enter runs the command that was picked. (after `keep-typed-messages.md`, `menus-act-on-what-you-chose.md`, `approvals-show-hidden-text.md`)
- [pending] `replies-match-session-changes.md` — Make automatic selection, Replace, New group, Stop and tunnels follow what happened to a session in the meantime.
- [pending] `agent-commands-answer-cleanly.md` — Make agents' `farhelm` commands return their answer, name the real reason for a refusal and show hidden characters in JSON.
