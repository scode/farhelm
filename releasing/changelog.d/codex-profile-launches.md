---
kind: breaking
---

Codex sessions now get Farhelm's settings for a launch (its conversation hooks, the reasoning effort and workspace trust
you chose, and the API endpoint a recipe or host selects) from a temporary profile file Farhelm writes into Codex's
configuration folder, `$CODEX_HOME` (normally `~/.codex`), instead of command-line overrides Codex has deprecated. Your
own `config.toml` there is left untouched, and Farhelm removes the profile file when the session is restarted or
deleted.

Caveats: a Codex session that needs the profile (hooks are on by default) now fails to start when Codex's configuration
folder cannot be written. When Codex cannot be asked where that folder is, it also fails when the login shell's
`CODEX_HOME` is not UTF-8, or when `HOME` is unset and no `CODEX_HOME` is set. A session whose
Custom permission flags pass its own `-p` or `--profile` fails at its next start, because Codex refuses a second
`--profile`.

Context for curation: to find the right folder, Farhelm briefly asks Codex itself where its configuration folder is just
before the session starts, running the session's own `codex` (and any agent wrapper in front of it) once more, so a
wrapper or a `codex` wrapper script that points `CODEX_HOME` elsewhere still gets the profile. A custom command launch is
asked as plain `codex`, so a command that sets `CODEX_HOME` inline or runs a differently named program is not followed.
When Codex cannot be asked, Farhelm writes the profile to the login shell's folder and notes that in the session's
hook log, not its terminal; if the session's command points Codex elsewhere, that session runs without the profile's settings. A trusted
project's own `.codex/config.toml` can override what the profile carries. A crash can leave a profile file behind (named
`farhelm-<session>-<generation>.config.toml`); nothing sweeps them. Codex 0.172.0 is the oldest version checked to read
the profile. Later PRs in the same plan move reasoning effort, workspace trust and Guarded mode off the deprecated flag
on the command line entirely; this fragment will be updated with them.
