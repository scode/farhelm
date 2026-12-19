# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight 65f73c] `redaction-audit.md` — Audit and relax overzealous redaction across Farhelm (after `host-connection-diagnostics.md`)
- [in-flight 0008f3] `new-terminal-button-placement.md` — Unpin New terminal (+) button when tabs fit and disarm new-tab hover close
- [landing 5ece56] `muse-waiting-status-detection.md` — Recognize Muse Code questions and approval dialogs as Waiting and update Muse test model
- [pending] `drift-credential-delivery.md` — Add zero-cost loopback drift tests for Claude and Codex endpoint credential delivery
- [in-flight 251aae] `drift-browser-opener.md` — Add zero-cost drift tests for remote BROWSER opener integration on Codex and Claude
- [in-flight f41f88] `wrapped-link-underline.md` — Unify multi-row terminal link extent, underline full wrapped links, and fix wrapped-link false warnings
