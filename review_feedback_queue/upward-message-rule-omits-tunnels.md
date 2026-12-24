# The rule on what a host may send unprompted leaves out tunnel notices

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One spec rule says a host may start only two kinds of message to Farhelm on its own. Another rule, and the shipped code,
have a third: a notice that a program on the host connected to a tunnel. Nothing misbehaves for the user, but a reviewer
who applies the first rule would call the tunnel feature a violation, or miss that this path needs its own limits.

## Details

Bucket: `other`. Contradiction between rules with no wrong behavior behind it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-core-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/SHARED/agent-relay.md:145`

R-V4HZN (crates/SHARED/agent-relay.md:22 and 145-150) says the 'no supervisor-edge push channel' statement 'holds for
everything except agent requests and the change hint (`SessionsChanged`, protocol 33)'. R-37Z8X, R-8GDN4 and R-NY8B8
(crates/farhelm-helm/src/client/CONTRACT.md, about 617-650) specify TcpTunnelAccepted, which the supervisor sends when a
socket is accepted on a claimed port (crates/farhelm-supervisor/src/service/tcp_relays.rs:184) and the helm dispatches
as an event, not a reply (crates/farhelm-helm/src/client.rs:2297). The protocol doc has the opposite gap:
crates/farhelm-proto/src/lib.rs:291-295 names AgentRequest and TcpTunnelAccepted as the only exceptions and leaves out
SessionsChanged. Verify by reading the three places. Fix: name all three in R-V4HZN and in the protocol doc.

Confidence: confirmed from source.
