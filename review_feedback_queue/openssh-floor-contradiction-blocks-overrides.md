# The spec gives two OpenSSH minimum versions, and the older one leaves some SSH settings able to block a host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a user's ssh config sets `SessionType none`, `StdinNull yes` or `ForkAfterAuthentication yes` for a host (usual for a
tunnel-only alias), Farhelm can never connect to or set up that host. The code leaves this broken only to keep very old
ssh clients working, which the product spec no longer supports.

## Details

Bucket: `other`. Needs an unusual SSH config and fails closed. An alias with `SessionType none` does not run a command
with plain `ssh` either, so the user's own ssh is equally affected; hence not high.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-07TAA names the omission and its reason ('left alone rather than break older ssh'), but
R-8VFFN, a product rule, no longer supports those clients. (crates/farhelm-helm/src/client/CONTRACT.md R-07TAA)

Location: `crates/farhelm-helm/src/ssh.rs:113`.

`CONNECTION_OVERRIDES` overrides RemoteCommand, RequestTTY and the like but deliberately not those three, because 'an
unknown -o keyword is fatal, so overriding them would break every helm on an older ssh'
(`crates/farhelm-helm/src/ssh.rs:113-119`). R-07TAA repeats it with 'an OpenSSH 7.6 floor on the helm machine'; R-VBQB6
(`tensorlake/INTERNALS.md`) also calls 7.6 'the supported' floor. The keywords exist since 8.7, so every client R-8VFFN
supports has them, and the Tailscale options already require 8.5 (`KnownHostsCommand=none`,
`crates/farhelm-helm/src/ssh/tailscale.rs:162`). R-8VFFN (`CONTRACT/hosts-connection.md`) says Farhelm supports 'an
OpenSSH client at least as new as the one Ubuntu 24.04 LTS or the previous major macOS version ships'; Ubuntu 24.04
ships 9.6p1. By R-STXSN (`INTERNALS.md`) the product part governs. R-R70J7 promises that Farhelm's connections 'override
the settings that would replace or wrap Farhelm's own remote command', which SessionType none does.

How to verify: `ssh -G -o SessionType=default host` on 9.6.

Fix: reconcile R-07TAA and R-VBQB6 with R-8VFFN, then add SessionType=default, StdinNull=no and
ForkAfterAuthentication=no.

Confidence: confirmed for the contradiction and the missing overrides; the runtime effect of those keywords is the code
comment's own statement, not executed.

Possible cover: R-07TAA names the omission, but its reason ('rather than break older ssh') is what R-8VFFN invalidates.
