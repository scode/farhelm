# After a network change a host's tunnels stay down for a minute or more, blamed on a port 'already in use'

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Agents on an SSH host reach a model server on your side through a tunnel. You switch from Wi-Fi to a hotspot, or a VPN
comes up. After about a minute Farhelm reconnects and your terminals return, but the agents still cannot reach their
server. The host turns amber and its details say "cannot bind TCP tunnel port 8000: Address already in use". You look on
the host for a program that uses the port. There is none: Farhelm's own old connection still holds it, and it clears by
itself a minute or so later. Nothing says so.

## Details

The tunnel ports belong to one connection between Farhelm and the host, and close when that connection ends (R-BWV30).
After a silent network drop, the user's side gives up first: SSH checks every 15 seconds and stops after three missed
answers (`crates/farhelm-helm/src/ssh.rs:131-132`). On the host, the helper process ends the old connection only when
its input closes or after 120 seconds without input (`STDIN_IDLE_LIMIT_SECS`, `crates/farhelm-helm/src/access.rs:56`).

When Farhelm connects again, the supervisor admits the new connection beside the old one. Only a connection from a
different owner retires older ones (`crates/farhelm-supervisor/src/service/agent_relay.rs:607-616`). The new connection
asks for the same ports, and the bind fails because the old listeners are still open
(`crates/farhelm-supervisor/src/service/tcp_relays.rs:97-114`). The helm retries after 1, 2, 4, 8, 16 and then 30
seconds (`crates/farhelm-helm/src/tensorlake/tunnels.rs:186-194`), so the tunnels can return up to half a minute after
the ports are free. From these constants the extra outage is roughly one to two minutes.

A fix has to be careful. Retiring older connections whenever the same helm connects was rejected in the plan
`hosts-reconnect-with-reasons.md`, because a duplicate host entry's connection is admitted and dropped right after its
hello and would take the live connection with it. Handing over only the tunnel ports, at the moment the newer connection
claims them, may avoid that, but changes R-BWV30. The least fix is a true message: the supervisor knows whether one of
its own connections holds the port and can say "still held by an earlier Farhelm connection to this host; retrying".

Confidence: likely. Each step is confirmed from source. The premise that was not verified is that the host's SSH server
or the sandbox provider's gateway does not see the old connection close sooner, which is usual when the user's address
changes.

Suggested bucket: `other`. It heals by itself, but network changes are ordinary and the stated cause sends the user the
wrong way.

Possible cover: R-BWV30 (no release or takeover) and R-RXATZ (listeners close within about two minutes if the helm's
machine goes silent) state the lifetimes. Neither mentions the reconnecting Farhelm or accepts the outage.
`agent-command-hangs-on-dead-link.md` has the same lingering connection with a different consequence, and its planned
fix leaves this one in place.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
