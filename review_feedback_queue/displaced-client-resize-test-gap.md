# The tests that a displaced client's resize is ignored pass without the check they name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When another view takes a session over, a late window-size change from the old view must not reflow the terminal. The
two tests for this would stay green if the supervisor's ownership check were removed, so a regression that garbles the
new viewer's terminal would not be caught.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/session_lifecycle.rs:1643`.

At 4e37eb7df. `resize_from_a_kicked_connection_is_ignored` (`session_lifecycle.rs:1643`) says 'Delete the `same_channel`
half and this fails'; `resize_from_a_stale_channel_on_the_same_connection_is_ignored` (:1693) says 'Delete that
comparison and this fails'. Neither holds. When the loser's client handles the takeover's ControlMsg::Detached it
answers with ControlMsg::Detach (`crates/farhelm-helm/src/client.rs:2354` -> `release_upstream`, :2573-2580). The
supervisor handles that by removing the connection's route for the channel
(`crates/farhelm-supervisor/src/service/handlers.rs:3293-3294`, ctx.channels.detach). `handle_resize` returns at once
for a channel with no route, before the ownership comparison at `handlers.rs:2319-2321`. Both tests read the winner's
replay, resize to 100x30 and poll until that geometry is in force before they send the ghost resize, so the Detach has
long been processed. The ghost resize is dropped for want of a route and the check is never evaluated.

R-0BN45 ('The attached client owns input and size', `CONTRACT/session-view.md:383-386`) cites
`resize_from_a_kicked_connection_is_ignored`. Its other cited test, `attach_replay_uses_the_requested_geometry`, is
about the attaching client's own size, so the 'nobody else may resize' half has no working test. The input half has the
same kind of gap: a kicked client's input is never sent by the tests that claim to cover it.

Other coverage, searched: ControlMsg::Resize is constructed in only two other places under the supervisor and its tests.
One is the conformance table (`service/request_modes.rs:324`), whose user in `handlers.rs` sends it from the current
holder to test waiting, not ownership. The other is the production match arm. No raw peer sends a displaced client's
resize.

How to verify: follow Detached -> `release_upstream` -> `handle_detach` -> `handle_resize` as cited; with the `owns`
comparison replaced by `true`, no line of either test observes a difference.

Fix: use a peer that does not acknowledge Detached (GridPeer in `core/tests/host_terminals.rs`, as in the pause test at
:4534), so the route is still present when the stale resize arrives, which is the in-flight case the check exists for.

Reviewer's suggested bucket: other. A test gap; the shipped check reads correct.

Confidence: confirmed by source (the ordering rests on a spawned task, but the tests wait for a full resize round trip
after it).

Possible cover: none known; R-0BN45 states the promise but accepts no gap.
