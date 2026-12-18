---
kind: fixed
---

A custom command declared as a Codex session launches again when it runs Codex by full path or through a runner such as
`npx` (for example `/opt/codex/bin/codex {farhelm_args}`) and there is no plain `codex` on the login shell's `PATH`.
Since v0.47.0 such a launch failed because Farhelm asked plain `codex` where Codex's configuration folder is. Custom
commands are no longer asked: their per-session profile goes into the login shell's `CODEX_HOME` (or `~/.codex` when it
is unset), and a missing program in the command line now ends the session as an ordinary exit rather than an error. If
your command, a `codex` wrapper script on your `PATH`, or the runner it uses points Codex at a different folder, the
session runs without Farhelm's conversation hooks and custom API endpoint. Farhelm cannot tell at launch; the first sign
may be the notice that the session's conversation hook has not reported. An agent wrapper on a
structured Codex launch is still followed.

The regression shipped in v0.47.0 with the per-session profile change (#5402). Structured Codex launches are unchanged:
they still ask the session's own program and fail visibly when it does not answer. The plan's own release note section
says no release note is needed. (Plan `codex-profile-custom-commands`.)
