# Hosts says 'Tunnels up' while the service behind an outbound tunnel cannot be reached

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You set up a tunnel so that agents on an SSH host or in a sandbox can use a model server on your Mac. You mistype its
port, or the server is not running. The agent reports a dropped connection. You follow the advice to check Hosts, which
says "Tunnels up" and lists the mapping. So you look for the fault on the remote machine or in the agent. Farhelm knows
on every attempt that the target could not be reached, and why, and shows it nowhere.

## Details

`run_relays` in `crates/farhelm-helm/src/tensorlake/tunnels.rs` publishes `TunnelState::Up` as soon as the host has
opened the ports (line 293). For each connection from the host it then dials the target, with a limit of 10 seconds. A
failure builds a clear sentence, "outbound tunnel destination 127.0.0.1:8081 could not be reached: ..." or "... timed
out after 10 seconds" (lines 341-346), which goes only to `tracing::debug!` (line 357). Release builds of the desktop
app log from info upward by default (`crates/farhelm-desktop/src/lib.rs:499-507`), so the log does not have it either.

No code on that path changes the published state. `tunnel_lines`
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:369`) prints "Tunnels up", and `tunnel_warning` (line 187) warns of
nothing. After a save, Host settings says "Tunnels saved. Check Hosts for tunnel status."
(`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs:373`). The same worker serves SSH hosts, sandboxes and
containers.

A fix: keep the last failed dial for each mapping in the tunnel view, show it on that mapping's line, and clear it when
a later connection succeeds. One example is "127.0.0.1:8080 → localhost:8081, last connection failed: connection
refused". Do not publish a fleet update for every failed connection, since a program on the host can retry in a tight
loop. Whether such a failure should also turn the host amber is a separate choice: a server that is stopped on purpose
is not a fault of the host. The least fix is to word the state as listening on the host, and to log the first failure at
a level that is written by default.

Confidence: confirmed from source. Suggested bucket: `high`. A wrong or stopped target is the most likely mistake with
this feature, and the status the user is told to check points to the wrong side. `other` is defensible, since nothing is
lost and the setting is easy to correct once suspected.

Possible cover: R-V21RX (`crates/farhelm-helm/src/environment/INTERNALS.md`: "An unreachable tunnel destination fails
only that accepted connection") keeps the tunnel up and says nothing about telling the user. R-35CEX and R-D2FPQ say
that host details show the reason on failure, which this case misses. R-ES0QW accepts silence only for the Mac app's
localhost tunnels past their connection limit.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
