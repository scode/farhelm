# An agent is told it can freely retry a link that has already opened

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent asks to open a link, the user allows it, and the link opens. If the connection to that host is lost before the
answer gets back, the agent gets the answer that means a retry costs nothing. A retry opens the link again, or asks the
user again.

## Details

Bucket: `other`. A link opens twice, or the user is asked twice; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-3/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: These rules describe the current answer and classify open-url as non-mutating, but none
accepts a repeated link. (crates/SHARED/agent-relay.md R-8K281, R-66SF7; CONTRACT/agent-cli-approvals.md R-RNE2D)

Location: `crates/farhelm-supervisor/src/service/agent_relay.rs:528`.

`AgentVerb::OpenUrl` is not mutating (`crates/farhelm-proto/src/lib.rs:2804`). `connection_lost_after_queueing`
(`agent_relay.rs:528-540`) answers every non-mutating verb with Unavailable; its comment says nothing durable was at
stake. `spawn_agent_answer` in `crates/farhelm-helm/src/client.rs` also replaces a successful non-mutating answer with
'the host connection was replaced; retry' when the origin is no longer live, and `panic_fallback` gives such verbs the
retry-safe text. `browser::open_url` (`crates/farhelm-helm/src/browser.rs:162-169`) returns only after the opener ran.
The `spawn_agent_answer` docs say only Hosts and Sessions get the second check, so links look unconsidered.

Spec: R-8K281 (`crates/SHARED/agent-relay.md`) is titled 'Unavailable means a retry is free' and lists a connection that
died during the request, with an exception only for mutating verbs. R-66SF7 justifies that for a listing, 'having
nothing to double-apply'. Neither covers a verb that acts but is classed as non-mutating, which R-RNE2D makes open-url.
R-QDESX explains why a repeated notify is harmless; no rule was found that says so for open-url.

Route: the open-url agent command, user presses Allow, connection lost between the opener running and the answer
arriving. The helm-side replacement is narrow, because the same withdrawal closes that connection; the supervisor path
is the ordinary one.

How to verify: read the branches above; a relay unit test with OpenUrl beside
`a_connection_lost_after_queueing_is_unknown_only_for_a_mutation` would show the kind. Not executed.

Fix: decide lost-answer wording by whether the verb acts, separately from whether it takes the change fence, and state
that in R-8K281; or state that a repeated link is accepted.

Confidence: confirmed from source.

Possible cover: R-8K281 and R-RNE2D together describe the current behavior but do not accept a repeated link.
