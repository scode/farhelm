# Through a localhost tunnel, a server's early error response can be lost while the request uploads

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A page or tool uses a dev server through a Farhelm tunnel, and the server rejects a large upload early (too large, not
signed in) and closes the connection. The client may then get a connection reset instead of the server's error response.
How often this happens in practice is not known.

## Details

Bucket: `other`. A misleading connection error on a request the server already rejected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-connection-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The filter for harm whose route is not established may apply: how often the end overtakes
the response is unknown, and a direct TCP connection can lose the response in the same way. The source does show that
bytes still in the inbox are dropped once the failure arrives, so I did not treat it as filtered.

In bridge(), the two directions run under tokio::try_join!, so a failed write towards the service (broken pipe or reset
once it closed) ends the whole relay as an error, even though the service's response may already have been read and
queued. The supervisor then queues TcpRelayEnded with a reason behind those response bytes in the bulk FIFO. On the helm
side the error is applied out of order with the data: TcpRelayEnded calls state.finish(Err)
(crates/farhelm-helm/src/client.rs:2310-2317), TcpRelayState::next returns a failure before looking at its inbox
(crates/farhelm-proto/src/tcp_relay.rs, next(): 'a failure is immediate'), and bridge_tcp_stream also selects on
state.failed() (crates/farhelm-helm/src/client/tcp_relays.rs:445-452). Response bytes not yet written to the local
socket are discarded and the socket is dropped. If the data and the end arrive together, the pump may not have run in
between. The same applies when the read of the service's socket ends in a reset after its response was read. Accepted
outbound tunnels share the supervisor bridge.

R-X1Z12 (supervisor service contract) defines draining only for an orderly TcpRelayEof and is silent on a failure behind
already received bytes. The tests cover both orderly half-close orders, not a service that closes with request bytes
unread.

What the reviewer read: both bridges, the shared state, the helm's demux and the relay tests. Missing premise: how often
the end overtakes the response in practice, and what a client connected directly would get. A direct connection can also
lose the response to a reset, so the relay may only make a known TCP hazard more likely. What would settle it: a test
with a service that reads part of a large body, writes a short response and closes, compared with a direct connection.

Fix: on a write failure, let the opposite direction finish reading what the service sent, and have the receiver drain
bytes that preceded the failure before reporting it.

Confidence: likely for the dropped bytes in source; the user-visible effect is unverified.

Possible cover: none found. R-X1Z12 is the nearest rule.
