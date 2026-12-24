# No test sends input from a displaced client, so the check that blocks it could be removed unnoticed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that when another view takes a session over, the old one can no longer type into it. The tests that say
they pin the supervisor's enforcement would stay green if that enforcement were removed, so a regression that lets a
displaced client run keystrokes in a terminal another view now holds would ship unnoticed.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`. The check protects who
may type into a terminal, and it reads correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/session_lifecycle.rs:2045`.

At 4e37eb7df. Tests: `session_lifecycle.rs:389` (`an_attach_under_a_different_lease_takes_over_and_silences_the_loser`,
ghost sent at :417-419), :2045 (`kicked_client_cannot_still_send_input`, ghost at :2068; its doc says 'The supervisor
enforces this rather than trusting clients to stop, so deleting that check must fail a test'), :2089
(`input_from_a_kicked_connection_is_dropped`, ghost at :2115-2117; its doc says it pins the connection-identity half).
All type through `SupervisorClientAttachExt::send_keys` (`crates/farhelm/tests/e2e/harness.rs:344`), which calls
`SupervisorClient::send_grid_input`. That returns Err without sending a frame when the channel is not in the client's
`terminals` map (`crates/farhelm-helm/src/client.rs:4302-4306`), and `send_keys` then returns silently. The client
removes the channel from that map as it handles ControlMsg::Detached (`client.rs:2329-2342`). Order: the supervisor's
attach handler queues every takeover notice before the winner's Attached reply
(`crates/farhelm-supervisor/src/service/handlers.rs:2117-2119`, then :2145), so on one connection (:389, :2045) the
notice is always handled before the second attach returns, except when the writer queue is full. In :2089 the notice
travels on the losing connection, but the test first reads the winner's whole replay, so the loser's client has
practically always handled it. Even a frame that did get out would normally miss the check: the client answers Detached
with a Detach (`release_upstream`, `client.rs:2354`, 2573), which retires the supervisor's route for the channel
(`handlers.rs:3293-3294`), and the Data arm needs that route before it reaches its ownership check
(`crates/farhelm-supervisor/src/service/connection.rs:549`).

Other coverage, searched: the reviewer listed every construction of a data frame in crates/farhelm/tests and
crates/farhelm-supervisor/src (Frame::data, the e2e RawPeer::data, the supervisor suite's GridPeer and direct-agent
peers) and every TakenOver or Replaced in the direct-agent suites. The raw peers type only as the current holder;
`takeover_reason_wins_over_a_held_natural_detach` (`core/tests/host_terminals.rs:4837`) types before its takeover.
`a_pause_from_a_client_that_lost_a_takeover_cannot_silence_the_winner` (:4534) covers pauses only.
`a_takeover_writes_nothing_of_a_half_collected_paste` (`service/grid_stream/tests.rs:1254`) tests the attachment object,
not the connection's check. The same check for a directly integrated agent (`service/direct_stream.rs:306-318`, whose
comment says it stops a displaced viewer from answering the winner's permission request) has no displaced-viewer test
either.

How to verify: trace `send_keys` on a channel whose Detached was handled; no frame is sent.

Fix: in the supervisor suite, let a displaced GridPeer, which does not acknowledge Detached, send a data frame and then
make a round trip, once on the same connection with a stale channel and once on another connection with the same channel
id, and assert the host received nothing; do the same for `route_input`.

Reviewer's suggested bucket: other. A test gap only; the shipped checks read correct (`connection.rs:533-553`,
`direct_stream.rs:314-318`).

Confidence: confirmed by source.

Possible cover: none known.
