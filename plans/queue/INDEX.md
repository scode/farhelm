# Plans queue

One line per plan that has not landed, in queue order, oldest first. `plans/AGENTS.md` describes the states; only `scripts/plans-queue.py` changes them, and planning PRs add new `[pending]` (or, when the maintainer asks, `[held]`) lines, at the end unless the maintainer places them elsewhere. A landed plan moves to `plans/REPORTS.md` until the maintainer has reviewed its report. This file is excluded from dprint so a line is never rewrapped.

- [in-flight f29d89] `remove-oauth-credential-shipping.md` — Remove OAuth / subscription credential shipping, add schema 107 migration, and record TOS human-in-the-loop spec rule
- [in-flight 4918ea] `fix-antigravity-effort-flag.md` — Update Antigravity Gemini model catalog, drift profile, and bare `--effort` caveat
- [in-flight 64e08d] `drift-codex-no-daemon-isolation.md` — Isolate Codex `--no-daemon` in `base/codex` drift check against a private shared daemon
