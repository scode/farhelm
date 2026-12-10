# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight fecfa1] `ssh-host-credentials.md` — Extend Settings → Credentials to ordinary SSH hosts over the supervisor protocol (after `remove-oauth-credential-shipping.md`)
- [in-flight 5d0dc6] `directly-integrated-harnesses-acp.md` — Add experimental directly integrated harnesses via ACP starting with Antigravity (ACP) and `agent-host`
- [in-flight 5ec664] `claude-guarded-footer-spelling.md` — Update Claude Guarded permission-footer reader for new spelling and capture fresh fixtures
- [landing 5c6e4d] `oauth-credential-spec-wording.md` — Refine `R-RCF9H` and `R-VRQS8` product-spec wording, citations, and history
- [in-flight fe7ab0] `schema-107-combined-host-test.md` — Test schema 107 migration on the combined upgraded Claude-login host delivery record
