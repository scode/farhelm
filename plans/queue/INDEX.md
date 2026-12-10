# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 237f28] `ssh-host-credentials.md` — Extend Settings → Credentials to ordinary SSH hosts over the supervisor protocol (after `remove-oauth-credential-shipping.md`)
- [in-flight 59d0c8] `directly-integrated-harnesses-acp.md` — Add experimental directly integrated harnesses via ACP starting with Antigravity (ACP) and `agent-host`
- [in-flight 38b9de] `drift-subagent-report-rejection.md` — Wire Claude shelled-out check into drift runner and add live native/nested subagent report-rejection coverage across all six foreground-ownership harnesses
- [landing 242006] `drift-status-dialog-detection.md` — Add live drift coverage for anchored Running/Idle status, untrusted workspace-trust prompts, and Waiting/Unknown dialogs
- [in-flight 888ec6] `drift-bracketed-paste-delivery.md` — Add live drift coverage for Claude and Codex bracketed-paste prompt delivery (mode 2004, idle multiline+tab submit, and busy queuing)
