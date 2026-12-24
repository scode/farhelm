# Turning on Tailscale for a host makes Match host blocks in the SSH config stop applying

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user whose ssh config sets the login, key or port for a machine in a `Match host` block can connect with ssh and with
Farhelm's ordinary mode. With the Tailscale host option on, that block no longer applies and the connection uses the
wrong login, key or port, with nothing saying why.

## Details

Bucket: `other`. `Host` blocks are far more common, and it fails closed or logs in under another name on the same
verified machine.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-4/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: These rules promise the opposite; none accepts the loss of `Match host` settings.
(crates/farhelm-helm/src/client/CONTRACT.md R-4B4CD; CONTRACT/hosts-connection.md R-FQ3VN; CONTRACT/security.md R-R70J7)

Location: `crates/farhelm-helm/src/ssh/tailscale.rs:153`.

`TailscaleSshAccess::options` passes `-o HostName=` with the Tailscale IP
(`crates/farhelm-helm/src/ssh/tailscale.rs:153`). The `ssh_config` manual (OpenSSH 9.6p1) says 'The criteria for the
host keyword are matched against the target hostname, after any substitution by the Hostname or CanonicalizeHostname
options', and command-line options are read before the config file, so `Match host dev` is compared with the IP and
fails. `Host dev` and `Match originalhost dev` still work. %h also becomes the IP, for example in an IdentityFile path.
R-4B4CD promises 'OpenSSH still reads its config for credentials and ports', R-FQ3VN that 'The user's SSH credentials
and interactive sign-in still apply', and R-R70J7 names Match blocks as part of what the config governs. No test covers
a config file with these options.

How to verify: `ssh -G -o HostName=100.64.0.1 dev` against a config with a `Match host dev` block.

Fix: resolve the user's config first with `ssh -G <destination>` and pass its user, port and identity settings on; or
state the limit in R-4B4CD and the docs.

Confidence: likely; the precedence comes from the manual, not from running ssh.

Possible cover: none that accepts it.
