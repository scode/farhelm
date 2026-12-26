# When Farhelm's background service is down, agent commands show only a socket path and a system error

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If Farhelm's background service on a host has stopped, an agent or a person in a session tab gets a socket path and
"Connection refused" or "No such file or directory" from every farhelm command. Nothing says that Farhelm is not running
on this host, that the session itself is unaffected, or what brings the service back.

## Details

`crates/farhelm/src/agent_client.rs:236-239` adds only "connecting to supervisor socket {path}" to the connect error,
and the command prints the chain of causes as it is.

The neighbouring failure, where the service runs but the app is closed, does give a remedy: "no helm is connected to
this host" followed by "open Farhelm and check that this host is connected, then try again"
(`crates/farhelm-supervisor/src/service/agent_relay.rs:94`, `crates/farhelm-proto/src/lib.rs:3211`). The agent manual
covers only that neighbour.

Fix: for a missing or refused socket, say that Farhelm's service is not running on this host, that sessions keep
running, and that opening Farhelm and checking the host there brings it back. Keep the path as detail, and add a line to
the manual.

Suggested bucket: `other`, because it is uncommon and the command could not have worked anyway.

Confidence: confirmed from source.

Possible cover: R-B8EK1 (`CONTRACT/agent-cli-core.md`) accepts that these commands fail while the service is down. It
says nothing about a message without a remedy, and R-0GZCQ asks for an actionable error.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
