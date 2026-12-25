# Starting an agent that is not installed shows a raw system error instead of saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a host, or opens Farhelm for the first time, picks an agent such as Claude Code and presses Launch. The
agent is not installed there, or is not on the PATH the login shell sets. The session appears and turns to an error
reading "exec_failed argv0=claude errno=2: No such file or directory (os error 2)". Nothing says that Claude was not
found on that host, or that installing it or fixing PATH is the remedy. The only thing the user named was a folder, so
"No such file or directory" sends them to check the folder.

## Details

Confidence: confirmed from source. Suggested bucket: `high`, because this is one of the most ordinary failures on a new
machine and its message misdirects.

`crates/farhelm-supervisor/src/launch.rs:1685-1689` formats `exec_failed argv0={} errno={}: {err}` after the agent's
program could not be started and stores it as the launch failure. The supervisor passes it on as the session's error
detail, and `ended_words` (`crates/gui/farhelm-gui/src/session_list/status.rs:444-448`) puts only the word Error in
front of it. That function is the single source of the wording for the row, the quick switcher, the menu header and the
details bar. No code in the app or the helm rewords it. A program without execute permission gives the same line with
errno 13.

Two rarer writers use the same style and should change with it: the systemd scope wrapper (`launch.rs:1439-1446`) and
the Mac step that starts the login shell (`crates/farhelm-supervisor/src/session_hold.rs:179-185`). The second leaves
out even the operating system's explanation, so a user whose Homebrew zsh was removed after `chsh` sees only the program
path and `errno=2`.

Not affected: agents behind a wrapper and command launches, which run through Bash and end as Exited with code 127 and
Bash's own message; Codex launches with a per-session profile and Grok, which have their own wrong wording
(`missing-codex-blamed-on-config-folder.md`, `grok-launch-refusal-hides-missing-program.md`).

Fix: for ENOENT on a bare program name, write a sentence such as "claude was not found on this host. Install it there,
or make sure your login shell puts it on PATH." Give EACCES its own sentence, and keep the system error at the end or in
the log. Classification depends on the status file existing, not on its words. An alias or shell function of that name
is a likely cause worth naming (`shell-aliases-ignored-without-saying.md`). Tests that pin the raw text include
`launch.rs:4332`, `4343`, `4499`, `4503` and `4706`, `crates/farhelm/tests/e2e/structured_launches.rs:2299`,
`launch_sentinel_error_status.rs:122` and `session_lifecycle.rs:2000`. A layout fixture in
`crates/gui/farhelm-gui/src/session_list/row_tests.rs:687` already uses a readable sentence that no shipped code
produces.

Rules that might seem to cover it: R-0WZW2 (the error names the program) and R-HWJTJ (the status file holds the errno
detail) specify what is recorded and do not accept this text as the explanation. R-0GZCQ asks that every failed
operation surface a concrete, actionable error.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
