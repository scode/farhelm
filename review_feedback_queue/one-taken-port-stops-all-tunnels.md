# One tunnel port that is already in use takes down all of the host's outbound tunnels

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host has a working tunnel through which its agents reach a model server on your side. You add a second tunnel on a
port that some program on the host already uses. The form says "Tunnels saved", the host reconnects, and now both
tunnels are down, so running agents lose their model. The same happens later if a dev server on the host takes one of
the ports while the host is disconnected. Hosts names the port that is taken, but does not say that the other tunnels
are down because of it.

## Details

`TunnelClaims::claim` in `crates/farhelm-supervisor/src/service/tcp_relays.rs` binds every port of the list before it
uses any, and returns at the first one that fails (lines 97-114), which drops the ones already bound. The helm sends the
whole list in one request (`crates/farhelm-helm/src/tensorlake/tunnels.rs:254`) and retries the same list, with delays
growing to 30 seconds (lines 186-194).

The status is one value for the whole list. `tunnel_lines` in `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:364`
prints "Tunnels failed (retrying in 30s): cannot bind TCP tunnel port 5432: Address already in use" and then every
mapping, with no state of its own. The attention list and the sidebar show "Tunnels failed" for a connected host. The
texts in Host settings do not mention that the tunnels stand or fall together. Recipes for sandboxes and containers use
the same path.

A fix: bind the ports that can be bound, report a state for each mapping, and retry only the failed ones. That changes
the claim between helm and supervisor, which may be on different versions, and the rule that a connection claims once.
The least fix is to say "No tunnels are open: port 5432 is already in use on this host".

Confidence: confirmed from source, including the test
`claims_are_validated_all_or_nothing_and_retry_only_after_failure`.

Suggested bucket: `other`. The message names the port, and freeing it or removing its row brings the rest back. `high`
is arguable, because an ordinary slip in a new row cuts off running agents.

Possible cover: R-W6A8Z (`crates/farhelm-supervisor/src/service/CONTRACT.md`) says that the supervisor "binds every IPv4
loopback listener or none". R-59EJJ and R-S6T33 describe the whole claim and its retries. None gives a reason or accepts
the effect on the other tunnels.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
