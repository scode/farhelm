# Agent commands hang for up to about 39.5 minutes on a dead leftover connection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After a network change or a Mac's sleep, a remote host can keep a dead leftover connection to Farhelm. If Farhelm is
then quit, an agent on that host that runs a `farhelm agent` command is not told that Farhelm is not connected. The
command hangs, for up to about 39.5 minutes for a create or clone, and then reports an unknown outcome for a change
nobody received. Deleting that session from the reopened app waits meanwhile, and up to ten minutes longer.

## Details

Bucket: `other`. A long hang and an unknown outcome instead of an immediate refusal. It needs a silent network drop,
then a clean end of the newer connection, then an agent request before the old TCP session dies. Nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-connection-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: crates/SHARED/agent-relay.md R-96PYD says that a reconnect may leave the old link
half-open 'while the new link can handle requests'. It does not cover the state after the new link is gone.

- crates/farhelm-supervisor/src/service/agent_relay.rs:608-612 (admit_helm) retires older links only when the owner
  changes. A reconnect of the same helm leaves the older link registered.
- agent_relay.rs:683-685 (owning_helm_link) returns the last registered link. When the newest link unregisters
  (agent_relay.rs:655-662), routing falls back to an older one with no check that it is alive.
- agent_relay.rs:721-727 then grants that link the full answer budget (30 s, plus 9 min APPROVAL_WAIT, plus 30 min
  ENVIRONMENT_LAUNCH_WAIT). agent_relay.rs:362-383 holds the asker's delete fence for up to another 10 min
  (AGENT_FENCE_RETAIN_TIMEOUT). A UI Delete claims the same fence without a bound (handlers.rs:1371).
- Nothing on the supervisor side times out a silent connection: the reader only awaits a frame (connection.rs:359-382).
  The remote stdio proxy exits on silence only when given --stdin-idle-limit-secs, which ordinary SSH hosts without
  outbound tunnels do not get (R-6E396, R-D7275). The helm's ServerAlive options (crates/farhelm-helm/src/ssh.rs:131)
  end only the local ssh. The remote sshd keeps the session until its own TCP gives up.
- Why it is wrong: R-5910C (CONTRACT/agent-cli-core.md) says that without a connected helm these verbs "fail at once
  with 'no helm is connected to this host' and a remedy". R-PHYNF says the same request for spawn is refused, and
  R-4VYWH says they fail whenever the app is closed. R-8K281 says such a request is Unavailable, so a retry is free.
  Here a request is handed to a connection a newer one from the same helm already superseded.

Consequence by command: about 30 seconds for a listing, about 9.5 minutes for an action that needs approval, about 39.5
minutes for a create or clone.

How to verify: register two links, unregister the newer, and call relay_agent_request with nothing reading the older. It
waits out the budget instead of refusing. the_newest_registered_link_is_the_one_asked asserts the fallback itself but
only with links it treats as live.

a_request_with_no_helm_link_is_refused_as_no_helm_connected (agent_relay.rs:865), the test those rules cite, covers only
an empty link list, so it cannot see this case.

Fix direction: give ordinary SSH supervisor connections the same heartbeat and stdin deadline tunnel hosts have, which
also bounds the case where the newest link is the dead one. Simply retiring older links on admission is not safe: a
duplicate host entry's connection is admitted and dropped right after its hello, and would take the live connection with
it.

Confidence: likely. The routing and budgets are confirmed from source. The unverified premise is that the remote sshd
still holds the old session at that moment; that depends on the network and the host's TCP settings.

Possible cover: R-96PYD ('A reconnect may leave the old link half-open, while the new link can handle requests') covers
the overlap, not the state after the new link is gone. R-D7275's summary calls the missing deadline a known gap for
older helms. R-B8EK1 and R-4VYWH accept that commands fail while the app is closed, not that they hang.
