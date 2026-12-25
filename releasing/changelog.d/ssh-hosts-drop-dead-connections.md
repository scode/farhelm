---
kind: fixed
---

When a computer running Farhelm lost its connection to a remote SSH host and Farhelm was closed later, a `farhelm agent`
command on that host could hang for up to about 40 minutes, and deleting its session could wait as long. The host now
ends such a leftover connection after about two minutes, and the command with it.

SSH hosts with outbound tunnels already had this limit. The limit also applies when the computer running Farhelm sleeps
for longer than two minutes: an agent's request that was still waiting for an approval ends then, and one that would
have changed something says that its outcome is unknown. A host running a Farhelm older than 0.36.0 does not know the
limit and still shows that it needs an update.
