# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 31e78e] `spec-manifest-routing.md` — Fix spec-for manifest routing and checker gaps
- [pending] `spec-text-accuracy.md` — Fix product and module specification inaccuracies
- [pending] `docs-and-comment-cleanup.md` — Fix user-facing docs, CLI help text, and stale spec citations (after `spec-text-accuracy.md`)
- [in-flight e84bed] `agent-run-cleanup.md` — Find and stop the right agent processes
- [in-flight 2aa1d7] `permission-request-integrity.md` — Keep permission requests complete and answers deliberate
- [pending] `clear-and-restart.md` — Keep the right conversation through clear and Restart (after `agent-run-cleanup.md`)
- [in-flight 7c1e4d] `queued-prompt-delivery.md` — Deliver waiting prompts to the intended run (after `safe-session-replacement.md`)
- [pending] `slash-command-selection.md` — Run only the command the user chose (after `permission-request-integrity.md`)
- [pending] `prompt-history-drafts.md` — Restore commands, drafts and uploads correctly (after `slash-command-selection.md`)
- [landing 7b07c8] `acp-viewer-step-order.md` — Keep ACP prompt echo and turn-start adjacent on the viewer stream
- [pending] `reply-file-path-links.md` — Fix unclickable file paths and explain over-100 MB files on hover
- [pending] `codex-profile-launches.md` — Move Codex launches off the deprecated `-c` flag
- [pending] `acp-supervisor-prompt-queue.md` — Move ACP prompt queueing into a single supervisor queue (after `acp-viewer-step-order.md`, `queued-prompt-delivery.md`, `clear-and-restart.md`)
- [pending] `acp-failed-session-uninstall.md` — Let stopped failed Antigravity (ACP) sessions clear Uninstall and declare hosts-provisioning on farhelm-proto
- [pending] `discard-triaged-review-items.md` — Remove 23 discarded review feedback items from the queue
- [pending] `records-tool-fixes.md` — Harden the agent records tool (Git floor, askpass, redaction, symlinks)
- [pending] `maintainer-harness-tooling.md` — Fix maintainer drift, brick-test, boat, and screenshot harnesses
- [pending] `host-provisioning-and-creds-ui.md` — Fix host provisioning cap, sign-in freezes, and SSH credential UI
- [pending] `notifications-and-activity-status.md` — Fix blocked-agent notifications, unread activity hold, and attention rules
- [pending] `settings-dialogs-and-focus.md` — Fix Settings closing, dialogs, Wayland paste spec, and focus-return loose ends
- [pending] `launcher-and-template-fixes.md` — Fix launcher recent setups, YOLO confirmations, and template editor
- [pending] `experimental-agent-labels.md` — Fix experimental agent labels, tooltips, and model dropdown UX
- [pending] `retired-cursor-polish.md` — Fix retired Cursor template launch, copy, and retirement spec rules
- [pending] `terminal-tabs-menus-and-streams.md` — Fix terminal tab close state, session menus, file copy notices, and stream decode errors
- [pending] `tunnels-and-transcript-links.md` — Fix direct-agent link parity and tunnel error, overlay, hover, and consent handling (after `reply-file-path-links.md`)
- [pending] `direct-agent-runtime-stability.md` — Fix direct-agent ACP protocol parsing, stream sizing, link loss, and startup failures
- [pending] `direct-agent-supervisor-lifecycle.md` — Fix direct-agent Stop, Restart, Delete, reclaim, and pipe-inheritance lifecycle bugs (after `agent-run-cleanup.md`, `acp-failed-session-uninstall.md`)
- [pending] `direct-agent-clear-recovery.md` — Fix direct-agent /clear recovery, checkpoints, and setting carry-over (after `acp-supervisor-prompt-queue.md`, `direct-agent-runtime-stability.md`, `slash-command-selection.md`)
- [pending] `direct-agent-startup-and-replay.md` — Fix direct-agent Restart transcript carry, startup ordering, and replay notices (after `clear-and-restart.md`)
- [pending] `direct-agent-slash-menu-origin.md` — Add ACP slash-menu origin labels, built-in precedence, and slash-menu polish (after `slash-command-selection.md`, `acp-supervisor-prompt-queue.md`)
- [pending] `direct-agent-surface-and-composer.md` — Fix direct-agent inert veil, async paste, IME, and composer notices (after `acp-supervisor-prompt-queue.md`, `prompt-history-drafts.md`)
- [pending] `core-regression-tests.md` — Close helm, supervisor, and desktop Settings/UI regression test gaps
- [pending] `direct-agent-test-gaps.md` — Close direct-agent, agent-host, and /clear test and fixture gaps (after `direct-agent-supervisor-lifecycle.md`)
