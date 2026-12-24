# A host behind a ProxyJump never signs in when \~/.zshenv replaces PATH

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

For a host reached through a jump host in the user's SSH config, Farhelm keeps failing to connect if the user's zsh
startup file replaces PATH instead of extending it. Add host, Setup, Update and Uninstall fail too. The same `ssh host`
works in a terminal, and the error does not point at the startup file.

## Details

Bucket: `high`. A rare configuration, but the host can then never be connected or set up, and the error does not name
the cause.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-4/l1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/ssh_sign_in.rs:242`.

`SignIn::establish` runs the interactive ssh with argv[0] set to the slash-free name farhelm-ssh-jump
(`crates/farhelm-helm/src/ssh_sign_in.rs:242`) and makes that name resolvable only by prepending a private per-attempt
directory to PATH (`ssh_sign_in.rs:235-240, 250`). OpenSSH turns ProxyJump into a ProxyCommand using argv[0] and runs it
as `exec <argv0> ... -W ...` through `$SHELL -c` (the same fact is relied on at
`crates/farhelm-helm/src/ssh/tailscale.rs:838-839`). zsh reads \~/.zshenv even for a non-interactive `-c`, so
`export PATH=/opt/homebrew/bin:/usr/bin:/bin` there (no $PATH) drops the private directory and the jump command is not
found. ssh exits 255 before any question; that becomes BeforeQuestion (`ssh_sign_in.rs:775-792`), which the sessions
actor treats as an ordinary failed attempt and retries (`crates/farhelm-helm/src/manager.rs:5669-5698`). There is no
fallback to the batch dial: `deadlined_attempt` returns before self.attempt (`manager.rs:5658-5698`). Interactive
sign-in runs whenever no live master exists (`ssh_sign_in.rs:191-197`), also for hosts that need no question, so
key-only hosts break too. Setup uses the same relay (`crates/farhelm-helm/src/provisioning/setup_sign_in.rs:602-622`).
zsh is a supported login shell (R-3EAYV) and the macOS default. Without the argv[0] rename OpenSSH would run plain
`ssh`, which survives such a PATH.

How to verify: on a Mac with zsh, set PATH outright in \~/.zshenv, use a ProxyJump host with no live master, and
connect.

Fix: do not depend on PATH; e.g. pass argv[0] as an absolute path when it is shell-safe (OpenSSH accepts an argv[0] with
a slash that is executable), or place the helper at a short safe absolute path; or detect the failure and fall back to
argv[0] `ssh`.

The error text is at best 'command not found: farhelm-ssh-jump'. Recent OpenSSH discards a proxy command's stderr when
ControlPersist is set, which would leave only a generic 'connection closed'; that was not verified.

No test in crates/ covers the jump path (argv[0], the PATH entry or `run_askpass_jump`); the ssh stand-ins in
`crates/farhelm-helm/src/ssh_sign_in/tests.rs` and `crates/farhelm-helm/src/provisioning.rs` only use the askpass
socket.

Confidence: likely; the unverified premises are OpenSSH's exact handling of argv[0] and `$SHELL -c` for ProxyJump and
zsh's .zshenv behavior (known, and the first two are asserted by the code's own comments), not executed here.

Possible cover: none found; no rule or doc mentions .zshenv for the helm's own ssh.
