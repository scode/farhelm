# A startup file that switches to another shell keeps the Mac app from opening, with advice that does not fit

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user keeps zsh as the login shell, as the docs require, but their `.zshrc` ends with `exec fish`, or starts tmux.
Every terminal they use works. Farhelm does not open. An alert says that the login shell did not return a usable PATH
and to check that the startup files set PATH and finish without errors. They do, and with fish the alert itself reports
exit status 0. No window opens, so sessions on remote hosts cannot be reached either.

## Details

Confidence: confirmed from source for the refusal and its text; likely for how fish and tmux behave when started without
a terminal, which was not run. Suggested bucket: `high`: the whole app is unusable and the advice does not lead to the
cause.

At startup the app runs `<shell> -l -i -c <command>` with no terminal and its input closed off, and the command writes
PATH to a file (`crates/farhelm-desktop/src/login_path.rs:23`, `160-180`). A startup file that replaces the shell means
that the command never runs. With `exec fish`, fish reads an empty input and exits successfully, so the file stays
empty. With tmux, starting without a terminal fails, and the alert then also quotes tmux's own error output, which is a
better clue. Both end as `Failure::NoPath` (`login_path.rs:131-150`), whose text is at `login_path.rs:61-65`.
`bootstrap_with_login_path` (`crates/farhelm-desktop/src/lib.rs:340-349`) then refuses before anything else starts.

For the same cause, a session's error already says it well: "a startup file such as .bashrc or .zshrc usually exits or
replaces the shell" (`crates/farhelm-supervisor/src/service/launch_artifacts.rs:236-240`).

Fix: say that in the alert too, with the usual remedy of switching shells only when the shell was started without a
command. A larger option is to open with the PATH the app was started with and show the problem as a notice, so that
remote hosts stay usable. That changes R-0Q0JE and needs a decision.

Rules that might seem to cover it: R-0Q0JE (`CONTRACT/session-creation.md`) says that the app refuses to start without a
usable PATH and explains what happened and what to do. The present text does not do that for this cause, and the rule
gives no reason that accepts it. R-3EAYV leaves other login shells unsupported, but the login shell here is zsh. The
session side of the same setup is `startup-shell-switch-hides-agent.md`.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
