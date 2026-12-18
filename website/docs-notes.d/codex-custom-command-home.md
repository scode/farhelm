Custom commands declared as Codex are no longer probed for Codex's configuration folder; their per-session profile
goes into the login shell's `$CODEX_HOME` (or `$HOME/.codex`). `website/src/content/docs/docs/agents/codex.md` still
implies, in the paragraph on the profile check near the top, that every launch's Codex is asked, and says in the "Custom
commands with `CODEX_HOME`" caveat that custom commands ask plain `codex` on the session's `PATH`. A `codex` wrapper script on `PATH` that moves `CODEX_HOME`
now leaves a custom command without its profile (hooks, custom endpoint) silently; structured launches still follow it.
See R-T7RS3 in `CONTRACT/harness-codex.md` and the 2026-12-17 entry in `spec-lore/HISTORY.md`.
