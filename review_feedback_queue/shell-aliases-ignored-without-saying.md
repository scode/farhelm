# An agent or tool known to the shell only as an alias or function is not found, and nothing says why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's `.zshrc` defines `claude` as an alias for a program that is not on PATH. Farhelm's launch says that the program
does not exist. The user opens a terminal tab on the same host, types `claude`, and it runs, so Farhelm looks broken. In
the same way, a post-clone command such as `nvm use && npm ci` fails in every new checkout although the same line works
in their terminal, because `nvm` is a shell function. Nothing in the app or the docs says that aliases and functions are
not used, or what to do instead.

## Details

Confidence: confirmed from source, with ordinary shell behavior for the rest. Suggested bucket: `other`. The setups are
common, but the failure is visible and has a workaround.

Farhelm starts the user's login shell, which reads the startup files and then replaces itself with Farhelm's launch step
(`window_command`, `crates/farhelm-supervisor/src/launch.rs:969-1017`). Only exported variables survive that. The agent
is then started directly by name. The post-clone command runs in a new `<shell> -c` that is neither a login nor an
interactive shell (`post_clone_command`, `launch.rs:3138-3145`), so it does not read `.bashrc` or `.zshrc` again.

The note under the post-clone field says only when the command runs
(`crates/gui/farhelm-gui/src/settings/checkout_field.rs:60-62`). The docs page for custom commands says that bare
commands like `claude` "work the same way they do in a terminal", which is not true for an alias.

Fix: mention aliases and functions in the message for a program that was not found
(`missing-agent-shows-raw-exec-error.md` rewrites that message), in the post-clone field's note and in the docs, each
with the remedy: put the program on PATH, or load the function in the command, for example by sourcing `nvm.sh` first.

Rules that might seem to cover it: R-C35HY (`CONTRACT/session-creation.md`) and R-6G6MQ (launch module) say that login
shell aliases and unexported functions are not inherited by command launches and wrappers. They state it without a
reason or an acceptance, and say nothing about agents picked in the launcher or about post-clone commands. R-06JRG says
that a session behaves as if the user had typed the command in their interactive shell, and R-T38X6 that a bare `claude`
in a command launch works exactly as from the user's own shell, which an alias would.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.

The post-clone command has the same limit. The comment in `launch.rs:3014-3026` calls it a "one-shot command in the
environment the session already has", so the behavior is deliberate, but the setting does not say so. A user whose Node
version comes from nvm needs `. ~/.nvm/nvm.sh && nvm use` in that command. The website mentions the command at
`settings.md:182`. R-YW714 is the rule to compare.

In the launcher, the help of the Command field (`crates/gui/farhelm-gui/src/launcher/view.rs:2370`) says that the
command runs "exactly as written", and `custom-commands.md:21-23` on the website agrees. A session whose command ends at
once with status 127 could add a hint that aliases and shell functions are not available. The end-to-end test
`a_missing_command_program_exits_127_without_an_exec_failure_sentinel` covers that exit.
