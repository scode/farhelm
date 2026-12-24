# A tunnel's local port stays open when its session disappears without a confirmed Delete

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A tunnel is meant to last until its session is deleted. If the session is deleted but the host's answer never reaches
the app, or comes too late, the session vanishes from the list while the Mac port of its tunnel stays open. Its Close
button is gone too, so the port closes only when tunnel consent is turned off, the host is removed, a configuration is
imported, or the app quits.

## Details

Bucket: `other`. Each occurrence leaves one idle loopback port that reaches nothing.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-hosts-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-05VEM's 'failed deletion keeps them' may be read as covering a lost reply (route 1); it
does not cover a late reply that succeeded or an adoption. R-C5RDQ says a tunnel lives until the session is deleted.
(crates/farhelm-helm/src/sessions/CONTRACT.md R-05VEM; CONTRACT/open-url-and-tunnels.md R-C5RDQ)

Location: `crates/farhelm-helm/src/sessions.rs:4396`.

Listeners are closed only by `forget_deleted_session` (`crates/farhelm-helm/src/sessions.rs:4416-4423`), host removal
(`hosts.rs:1795-1796`), consent off (`preferences.rs:338`), config import (`config_routes.rs:447`), shutdown
(`lib.rs:1704`) and the user's own close (`tunnels.rs:573`). No refresh or adoption path in `manager.rs` closes any.
Routes that skip them:

1. ordinary Delete whose connection dies after the request was sent: `.await?` at `sessions.rs:4398` returns before
   `forget_deleted_session` at 4407; Replace has the same shape, and `finish_replacement` itself says the original's
   fate is unknown there.

2. environment Delete that outlives `ENVIRONMENT_DELETE_REPLY_DEADLINE` while another session remains:
   `sessions/sandbox.rs:259-268` returns, and `observe_expired_delete_notice` (306-324) only records a notice when the
   late Deleted arrives. A second Delete would repair it through NotFound (280-287), but the refreshed list no longer
   offers the session.

3. the user adopts a new installation at a host entry: adoption purges the old sessions (`manager.rs:3641`) and leaves
   their listeners. The entry's accept loop (`tunnels.rs:266-317`) keeps running; accepted sockets are dropped because
   routing answers NotFound (`sessions.rs:872-878`), so no traffic reaches a wrong target. Contradicts R-C5RDQ (a tunnel
   lives until the session is deleted).

Verify: open a tunnel, have the scripted supervisor drop the connection after reading DeleteSession, reconnect with an
empty list, and inspect the tunnel manager.

Fix: when a complete refresh or an adoption commits a list without a session, close its tunnels under the mutation gate.

Confidence: confirmed from source; not executed.

Possible cover: R-05VEM words the closing as following a successful deletion and says a failed deletion keeps tunnels,
which may be read as covering a lost reply; it does not cover adoption.
