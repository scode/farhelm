# The test that ties a tunnel approval to its host connection passes without that check

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that a tunnel approved for one host connection cannot be opened after that host reconnects or is
replaced. The code does check this, but the test named as its guard would stay green if the check were removed, so a
regression would go unnoticed.

## Details

Bucket: `other`. A test gap; the shipped code checks the connection.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-hosts-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-GR4N4 states the behavior and names this test; it does not cover the gap.
(crates/farhelm-helm/src/sessions/CONTRACT.md R-GR4N4)

Location: `crates/farhelm-helm/src/tunnels.rs:2032`.

`open_from` (`tunnels.rs:380-388`) refuses with Conflict when the AgentOrigin's host or connection id differs from the
freshly routed owner/client. R-GR4N4 (`crates/farhelm-helm/src/sessions/CONTRACT.md`) names only
`tunnels.rs::agent_origin_cannot_follow_session_reassignment_while_waiting_for_admission` as enforcement, for 'adoption
or reconnect'. That test (`tunnels.rs:2032-2139`) builds the key from the origin's own host (`open_agent_url`,
`tunnels.rs:348-356`), then removes the session from that host while its connection stays alive. `route_active_session`
(`tunnels.rs:379`) therefore returns NotFound before the origin comparison is reached, and the test asserts exactly
`ErrorKind::NotFound`. Deleting the comparison leaves the test passing. The host half can no longer fail, since the key
is derived from origin.host. The connection half, which is the reconnect case, is never exercised here: the test itself
asserts the old connection is still live. A search for the refusal text and for `open_agent_url` finds no other test of
this branch; `approvals.rs` only exercises the earlier `browser::tunnel_origin_matches` lookup, which R-GR4N4 says is
not sufficient.

Verify: read the control flow, or remove the check and run the test.

Fix: add a case that captures the origin, parks `open_agent_url` on the mutation gate, reconnects the same host with the
same session through a new peer, releases the gate, and expects Conflict with no listener and no opener call.

Confidence: confirmed from source; not executed.

Possible cover: none.
